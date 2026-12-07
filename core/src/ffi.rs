//! C interface used by the C# app (see AGENTS.md → "Interface between Rust and C#").
//!
//! Rules: no callbacks, the caller owns every buffer, only blittable `#[repr(C)]`
//! types cross the boundary, and every function catches panics.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, UNIX_EPOCH};

use crate::model::DeviceStatus;
use crate::monitor::{Config, Monitor};

/// Bumped whenever `KcDevice` or a function signature changes.
/// C# checks it with `kc_abi_version()` before using anything else.
pub const KC_ABI_VERSION: u32 = 3;

pub const KC_BATTERY_UNKNOWN: u8 = 255;

/// One mouse or keyboard, as seen by C#. 16 bytes, no padding surprises:
/// mirror it in C# with `[StructLayout(LayoutKind.Sequential)]`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KcDevice {
    /// Product ID of the mouse or keyboard.
    pub product_id: u16,
    /// Product ID of the HID device it's reached through (receiver or the mouse itself).
    pub interface_product_id: u16,
    /// 1 = 8K, 2 = 1K (Keychron Link), 3 = 4K (all mice), 4 = keyboard.
    pub protocol: u8,
    /// 0–100, or `KC_BATTERY_UNKNOWN`.
    pub battery: u8,
    /// 0/1
    pub charging: u8,
    /// 0/1. When 0, `battery` is the last known value.
    pub online: u8,
    /// Unix time (seconds) of the last valid battery reading, 0 if none.
    pub last_seen_unix: i64,
}

impl From<&DeviceStatus> for KcDevice {
    fn from(s: &DeviceStatus) -> Self {
        Self {
            product_id: s.product_id,
            interface_product_id: s.interface_product_id,
            protocol: s.protocol as u8,
            battery: s.battery.unwrap_or(KC_BATTERY_UNKNOWN),
            charging: s.charging as u8,
            online: s.online as u8,
            last_seen_unix: s
                .last_seen
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64),
        }
    }
}

/// Opaque handle returned by `kc_start`.
pub struct KcMonitor(Monitor);

#[unsafe(no_mangle)]
pub extern "C" fn kc_abi_version() -> u32 {
    KC_ABI_VERSION
}

/// Starts monitoring. `poll_interval_secs` = 0 uses the default (60 s);
/// values below 5 s are raised to 5 s. Returns null on failure.
/// Free the handle with `kc_stop`.
#[unsafe(no_mangle)]
pub extern "C" fn kc_start(poll_interval_secs: u32) -> *mut KcMonitor {
    catch_unwind(|| {
        let mut config = Config::default();
        if poll_interval_secs > 0 {
            config.poll_interval = Duration::from_secs(poll_interval_secs.into());
        }
        Box::into_raw(Box::new(KcMonitor(Monitor::start(config))))
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Copies up to `capacity` devices into `out`.
/// Returns the total number of known devices (may be larger than `capacity`;
/// call again with a bigger buffer), or -1 on error.
///
/// # Safety
/// `monitor` must come from `kc_start` and not be stopped yet. `out` must point
/// to `capacity` writable `KcDevice`s (it may be null when `capacity` is 0).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kc_snapshot(
    monitor: *const KcMonitor,
    out: *mut KcDevice,
    capacity: usize,
) -> isize {
    if monitor.is_null() || (out.is_null() && capacity > 0) {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: checked non-null above; validity is the caller's contract.
        let monitor = unsafe { &*monitor };
        let list = monitor.0.snapshot();
        for (i, s) in list.iter().take(capacity).enumerate() {
            // SAFETY: i < capacity, and `out` points to `capacity` elements.
            unsafe { out.add(i).write(KcDevice::from(s)) };
        }
        list.len() as isize
    }))
    .unwrap_or(-1)
}

/// Returns how many interfaces are plugged in, including those whose device
/// hasn't answered yet, or -1 on error.
///
/// Together with `kc_snapshot` this tells "no receiver" apart from "waiting for the device".
///
/// # Safety
/// `monitor` must come from `kc_start` and not be stopped yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kc_interface_count(monitor: *const KcMonitor) -> isize {
    if monitor.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: checked non-null above; validity is the caller's contract.
        let monitor = unsafe { &*monitor };
        monitor.0.interface_count() as isize
    }))
    .unwrap_or(-1)
}

/// Stops monitoring and frees the handle. Blocks for up to about a second.
/// Passing null does nothing.
///
/// # Safety
/// `monitor` must come from `kc_start` and must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kc_stop(monitor: *mut KcMonitor) {
    if monitor.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the pointer came from Box::into_raw in kc_start.
        drop(unsafe { Box::from_raw(monitor) });
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Protocol;
    use std::time::SystemTime;

    // spec: FFI-002
    #[test]
    fn layout_is_stable() {
        assert_eq!(std::mem::size_of::<KcDevice>(), 16);
        assert_eq!(std::mem::align_of::<KcDevice>(), 8);
    }

    // spec: FFI-003, POLL-005
    #[test]
    fn converts_status() {
        let mut s = DeviceStatus::new(0xD030, Protocol::Bridge1k);
        let t = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        s.apply(
            &crate::model::Reading {
                product_id: Some(0xD044),
                battery: Some(31),
                ..Default::default()
            },
            t,
        );
        let d = KcDevice::from(&s);
        assert_eq!(
            d,
            KcDevice {
                product_id: 0xD044,
                interface_product_id: 0xD030,
                protocol: 2,
                battery: 31,
                charging: 0,
                online: 1,
                last_seen_unix: 1_700_000_000,
            }
        );
        let unknown = KcDevice::from(&DeviceStatus::new(1, Protocol::Mouse8k));
        assert_eq!(unknown.battery, KC_BATTERY_UNKNOWN);
        assert_eq!(unknown.last_seen_unix, 0);
        let _ = SystemTime::now();
    }

    // spec: FFI-003
    #[test]
    fn converts_keyboard() {
        let mut s = DeviceStatus::new(0xD030, Protocol::Keyboard);
        s.apply(
            &crate::model::Reading {
                product_id: Some(0x0A23),
                battery: Some(55),
                charging: Some(false),
                online: Some(true),
                ..Default::default()
            },
            UNIX_EPOCH,
        );
        let d = KcDevice::from(&s);
        assert_eq!((d.product_id, d.interface_product_id), (0x0A23, 0xD030));
        assert_eq!((d.protocol, d.battery, d.online), (4, 55, 1));
    }

    // spec: FFI-006
    #[test]
    fn null_handles_are_rejected() {
        assert_eq!(
            unsafe { kc_snapshot(std::ptr::null(), std::ptr::null_mut(), 0) },
            -1
        );
        assert_eq!(unsafe { kc_interface_count(std::ptr::null()) }, -1);
        unsafe { kc_stop(std::ptr::null_mut()) };
    }
}
