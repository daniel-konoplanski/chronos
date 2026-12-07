//! Data types shared by the protocol parsers, the monitor and the FFI layer.

use std::fmt;
use std::time::SystemTime;

/// Which Keychron protocol an interface speaks. Chosen by HID usage page,
/// the same way Keychron Launcher does (see docs/protocol.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Protocol {
    /// Usage page 0xFFC1: Ultra-Link 8K receiver, 8K mice on cable.
    Mouse8k = 1,
    /// Usage page 0x008C: Keychron Link (1K) receiver.
    Bridge1k = 2,
    /// Usage page 0xFF0A: 4K / 8K-Nordic receivers and mice.
    Mouse4k = 3,
    /// Usage page 0xFF60: keyboards, on a Keychron Link or on their cable.
    Keyboard = 4,
}

impl Protocol {
    /// Finds the protocol for a HID interface, or `None` if Chronos doesn't read it.
    pub fn from_usage(usage_page: u16, usage: u16) -> Option<Self> {
        match (usage_page, usage) {
            (crate::protocol::mouse8k::USAGE_PAGE, crate::protocol::mouse8k::USAGE) => {
                Some(Self::Mouse8k)
            }
            (crate::protocol::bridge1k::USAGE_PAGE, crate::protocol::bridge1k::USAGE) => {
                Some(Self::Bridge1k)
            }
            (crate::protocol::mouse4k::USAGE_PAGE, crate::protocol::mouse4k::USAGE) => {
                Some(Self::Mouse4k)
            }
            (crate::protocol::keyboard::USAGE_PAGE, crate::protocol::keyboard::USAGE) => {
                Some(Self::Keyboard)
            }
            _ => None,
        }
    }

    /// True for the keyboard interface, false for the mouse protocols.
    pub fn is_keyboard(self) -> bool {
        self == Self::Keyboard
    }
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Mouse8k => "8K",
            Self::Bridge1k => "1K (Keychron Link)",
            Self::Mouse4k => "4K",
            Self::Keyboard => "keyboard (raw HID)",
        })
    }
}

/// Firmware version as major.minor.patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FirmwareVersion {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
}

impl fmt::Display for FirmwareVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// What one parsed report tells us. Every field is optional because most
/// report types carry only part of the status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reading {
    /// Product ID of the device itself (not the receiver), when the report contains it.
    pub product_id: Option<u16>,
    /// Battery level 0–100. `None` if the report had no valid value.
    pub battery: Option<u8>,
    pub charging: Option<bool>,
    /// Whether the device is reachable (awake and connected).
    pub online: Option<bool>,
    pub firmware: Option<FirmwareVersion>,
}

impl Reading {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Latest known status of one device (mouse or keyboard), as seen through one HID interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceStatus {
    /// Product ID of the device. Falls back to the interface's product ID until
    /// the device reports its own.
    pub product_id: u16,
    /// Product ID of the HID device we talk to (receiver, or the device on cable).
    pub interface_product_id: u16,
    pub protocol: Protocol,
    /// Last valid battery level 0–100, kept while the device is offline.
    pub battery: Option<u8>,
    pub charging: bool,
    pub online: bool,
    pub firmware: Option<FirmwareVersion>,
    /// When the last valid battery reading arrived.
    pub last_seen: Option<SystemTime>,
}

impl DeviceStatus {
    pub fn new(interface_product_id: u16, protocol: Protocol) -> Self {
        Self {
            product_id: interface_product_id,
            interface_product_id,
            protocol,
            battery: None,
            charging: false,
            online: false,
            firmware: None,
            last_seen: None,
        }
    }

    /// Merges a reading into the status. Fields the reading doesn't carry are kept.
    pub fn apply(&mut self, r: &Reading, now: SystemTime) {
        if let Some(pid) = r.product_id.filter(|&p| p != 0) {
            self.product_id = pid;
        }
        if let Some(fw) = r.firmware {
            self.firmware = Some(fw);
        }
        if let Some(c) = r.charging {
            self.charging = c;
        }
        if let Some(b) = r.battery {
            self.battery = Some(b);
            self.last_seen = Some(now);
            // A fresh battery value means the device answered.
            self.online = true;
        }
        if let Some(o) = r.online {
            self.online = o;
        }
    }

    /// True once a device has been identified or has reported a battery level.
    /// Interfaces that never got an answer (e.g. a receiver with nothing paired,
    /// or a keyboard without the battery firmware patch) are hidden from snapshots.
    pub fn is_known(&self) -> bool {
        self.battery.is_some() || self.product_id != self.interface_product_id
    }
}

/// Converts a raw battery byte to a percentage. Values above 100 (e.g. 255)
/// mean "no valid reading".
pub(crate) fn battery_percent(raw: u8) -> Option<u8> {
    (raw <= 100).then_some(raw)
}

pub(crate) fn firmware(major: u8, minor_patch: u8) -> FirmwareVersion {
    FirmwareVersion {
        major,
        minor: minor_patch >> 4,
        patch: minor_patch & 0x0F,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: POLL-008
    #[test]
    fn battery_above_100_is_unknown() {
        assert_eq!(battery_percent(0), Some(0));
        assert_eq!(battery_percent(100), Some(100));
        assert_eq!(battery_percent(101), None);
        assert_eq!(battery_percent(255), None);
    }

    // spec: DISC-007, POLL-004, POLL-006
    #[test]
    fn apply_keeps_fields_the_reading_lacks() {
        let now = SystemTime::now();
        let mut s = DeviceStatus::new(0xD030, Protocol::Bridge1k);
        assert!(!s.is_known());
        s.apply(
            &Reading {
                product_id: Some(0xD044),
                battery: Some(31),
                charging: Some(false),
                ..Default::default()
            },
            now,
        );
        s.apply(
            &Reading {
                online: Some(false),
                ..Default::default()
            },
            now,
        );
        assert_eq!(s.product_id, 0xD044);
        assert_eq!(s.battery, Some(31));
        assert!(!s.online);
        assert!(s.is_known());
    }
}
