//! Background monitoring: finds Keychron mouse and keyboard interfaces, runs one
//! worker thread per interface and keeps the latest status of each device.
//!
//! Threads:
//! - supervisor: rescans HID devices every `scan_interval`, starts workers for
//!   new interfaces and forgets interfaces that disappeared;
//! - one worker per interface: polls every `poll_interval` and listens for
//!   reports in between. A worker ends on any HID error; the supervisor
//!   reopens the interface on its next scan. Nothing here ever panics on
//!   device errors.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use hidapi::{HidApi, HidDevice};
use log::{debug, info, warn};

use crate::model::{DeviceStatus, Protocol};
use crate::protocol::VENDOR_ID;
use crate::session::Session;

/// How often a worker checks the stop flag while waiting.
const TICK: Duration = Duration::from_millis(250);
/// Never poll faster than this, whatever the caller asks for.
const MIN_POLL_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy)]
pub struct Config {
    /// How often to ask each device for its battery level.
    pub poll_interval: Duration,
    /// How often to look for newly plugged-in receivers.
    pub scan_interval: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(60),
            scan_interval: Duration::from_secs(5),
        }
    }
}

/// One HID interface that speaks a protocol Chronos reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceInfo {
    pub path: String,
    pub product_id: u16,
    pub product_name: String,
    pub protocol: Protocol,
}

/// Lists all Keychron mouse and keyboard interfaces currently plugged in.
pub fn list_interfaces(api: &mut HidApi) -> hidapi::HidResult<Vec<InterfaceInfo>> {
    api.reset_devices()?;
    api.add_devices(VENDOR_ID, 0)?;
    Ok(api
        .device_list()
        .filter_map(|d| {
            let protocol = Protocol::from_usage(d.usage_page(), d.usage())?;
            Some(InterfaceInfo {
                path: d.path().to_string_lossy().into_owned(),
                product_id: d.product_id(),
                product_name: d.product_string().unwrap_or_default().trim().to_owned(),
                protocol,
            })
        })
        .collect())
}

type State = Arc<Mutex<HashMap<String, DeviceStatus>>>;

fn lock(state: &State) -> MutexGuard<'_, HashMap<String, DeviceStatus>> {
    // A poisoned lock only means a thread panicked mid-update; the map is still usable.
    state.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Monitor {
    stop: Arc<AtomicBool>,
    state: State,
    supervisor: Option<JoinHandle<()>>,
}

impl Monitor {
    pub fn start(config: Config) -> Self {
        let config = Config {
            poll_interval: config.poll_interval.max(MIN_POLL_INTERVAL),
            ..config
        };
        let stop = Arc::new(AtomicBool::new(false));
        let state: State = Arc::default();
        let supervisor = {
            let (stop, state) = (stop.clone(), state.clone());
            thread::Builder::new()
                .name("kc-supervisor".into())
                .spawn(move || supervise(config, stop, state))
                .expect("failed to spawn supervisor thread")
        };
        Self {
            stop,
            state,
            supervisor: Some(supervisor),
        }
    }

    /// Latest status of every known device, one entry per device.
    ///
    /// If the same device is visible through several interfaces (e.g. on cable
    /// and through its receiver), the online one with the newest reading wins.
    pub fn snapshot(&self) -> Vec<DeviceStatus> {
        let mut by_device: HashMap<u16, DeviceStatus> = HashMap::new();
        for s in lock(&self.state).values().filter(|s| s.is_known()) {
            match by_device.get(&s.product_id) {
                Some(cur) if (cur.online, cur.last_seen) >= (s.online, s.last_seen) => {}
                _ => {
                    by_device.insert(s.product_id, s.clone());
                }
            }
        }
        let mut list: Vec<_> = by_device.into_values().collect();
        list.sort_by_key(|s| s.product_id);
        list
    }

    /// Returns how many interfaces (receivers, or mice and keyboards on cable) are plugged in
    /// and open, including those whose device hasn't answered yet.
    pub fn interface_count(&self) -> usize {
        lock(&self.state).len()
    }

    /// Stops all threads and waits for them. Takes at most about one HID read timeout.
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.supervisor.take() {
            let _ = h.join();
        }
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn supervise(config: Config, stop: Arc<AtomicBool>, state: State) {
    let mut api: Option<HidApi> = None;
    let mut workers: HashMap<String, JoinHandle<()>> = HashMap::new();

    while !stop.load(Ordering::Relaxed) {
        // Forget workers that ended (device error or unplugged).
        workers.retain(|_, h| !h.is_finished());

        if api.is_none() {
            match HidApi::new() {
                Ok(a) => api = Some(a),
                Err(e) => warn!("hidapi init failed: {e}"),
            }
        }
        if let Some(api) = api.as_mut() {
            match list_interfaces(api) {
                Ok(found) => {
                    // Forget unplugged interfaces. A running worker means the device still
                    // works even if this scan missed it, so keep its entry.
                    lock(&state).retain(|path, _| {
                        workers.contains_key(path) || found.iter().any(|i| &i.path == path)
                    });

                    for iface in found {
                        if workers.contains_key(&iface.path) {
                            continue;
                        }
                        match open(api, &iface.path) {
                            Ok(dev) => {
                                info!(
                                    "opened {} interface of {:04x} {:?}",
                                    iface.protocol, iface.product_id, iface.product_name
                                );
                                let handle = spawn_worker(
                                    iface.clone(),
                                    dev,
                                    config,
                                    stop.clone(),
                                    state.clone(),
                                );
                                workers.insert(iface.path, handle);
                            }
                            Err(e) => debug!("cannot open {}: {e}", iface.path),
                        }
                    }
                }
                Err(e) => warn!("HID enumeration failed: {e}"),
            }
        }
        sleep_unless_stopped(config.scan_interval, &stop);
    }

    for (_, h) in workers {
        let _ = h.join();
    }
}

fn open(api: &HidApi, path: &str) -> hidapi::HidResult<HidDevice> {
    let c = std::ffi::CString::new(path).map_err(|_| hidapi::HidError::HidApiError {
        message: "path contains NUL".into(),
    })?;
    api.open_path(&c)
}

fn spawn_worker(
    iface: InterfaceInfo,
    dev: HidDevice,
    config: Config,
    stop: Arc<AtomicBool>,
    state: State,
) -> JoinHandle<()> {
    lock(&state)
        .entry(iface.path.clone())
        .or_insert_with(|| DeviceStatus::new(iface.product_id, iface.protocol));

    thread::Builder::new()
        .name(format!("kc-worker-{:04x}", iface.product_id))
        .spawn(move || {
            let mut session = Session::new(dev, iface.protocol);
            if let Err(e) = run_worker(&mut session, &iface.path, config, &stop, &state) {
                info!("{} interface {:04x} closed: {e}", iface.protocol, iface.product_id);
            }
            if let Some(s) = lock(&state).get_mut(&iface.path) {
                s.online = false;
            }
        })
        .expect("failed to spawn worker thread")
}

fn run_worker(
    session: &mut Session,
    path: &str,
    config: Config,
    stop: &AtomicBool,
    state: &State,
) -> hidapi::HidResult<()> {
    let apply = |readings: Vec<crate::model::Reading>| {
        if readings.is_empty() {
            return;
        }
        let now = SystemTime::now();
        if let Some(s) = lock(state).get_mut(path) {
            for r in &readings {
                s.apply(r, now);
            }
            debug!("{} {:04x}: {:?}", s.protocol, s.product_id, s);
        }
    };

    let mut next_poll = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        if Instant::now() >= next_poll {
            let readings = session.poll()?;
            if readings.is_empty() {
                debug!("{} interface: no answer to poll", session.protocol());
            }
            apply(readings);
            next_poll = Instant::now() + config.poll_interval;
        }
        let wait = next_poll
            .saturating_duration_since(Instant::now())
            .min(TICK);
        apply(session.listen(wait)?);
    }
    Ok(())
}

fn sleep_unless_stopped(total: Duration, stop: &AtomicBool) {
    let end = Instant::now() + total;
    while !stop.load(Ordering::Relaxed) {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        thread::sleep(left.min(TICK));
    }
}
