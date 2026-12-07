//! Command-line tool for testing the core without the C# app.
//!
//!   kc-probe --list              list Keychron mouse and keyboard interfaces
//!   kc-probe --once              query every interface once and print the result
//!   kc-probe [--interval N]      run the monitor and print changes (Ctrl+C to stop)
//!   add -v for debug logs, -vv for raw reports

use std::time::{Duration, SystemTime};

use hidapi::HidApi;
use keychron_core::session::Session;
use keychron_core::{Config, DeviceStatus, Monitor, list_interfaces};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let level = if has("-vv") {
        log::LevelFilter::Trace
    } else if has("-v") {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    log::set_logger(&LOGGER).ok();
    log::set_max_level(level);

    if has("-h") || has("--help") {
        println!("usage: kc-probe [--list | --once | --interval SECS] [-v | -vv]");
        return;
    }

    let result = if has("--list") {
        list()
    } else if has("--once") {
        once()
    } else {
        let interval = args
            .iter()
            .position(|a| a == "--interval")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(10);
        watch(Duration::from_secs(interval))
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn list() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = HidApi::new()?;
    let found = list_interfaces(&mut api)?;
    if found.is_empty() {
        println!("No Keychron mouse or keyboard interfaces found.");
    }
    for i in found {
        println!(
            "{:04x} {:<20} {:<18} {}",
            i.product_id, i.product_name, i.protocol, i.path
        );
    }
    Ok(())
}

fn once() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = HidApi::new()?;
    for iface in list_interfaces(&mut api)? {
        let c = std::ffi::CString::new(iface.path.clone())?;
        let dev = match api.open_path(&c) {
            Ok(d) => d,
            Err(e) => {
                println!("{:04x} {}: cannot open: {e}", iface.product_id, iface.protocol);
                continue;
            }
        };
        let mut session = Session::new(dev, iface.protocol);
        let mut status = DeviceStatus::new(iface.product_id, iface.protocol);
        let readings = session.poll()?;
        let now = SystemTime::now();
        for r in &readings {
            status.apply(r, now);
        }
        if readings.is_empty() {
            println!("{:04x} {}: no answer", iface.product_id, iface.protocol);
        } else {
            println!("{}", describe(&status));
        }
    }
    Ok(())
}

fn watch(interval: Duration) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "Polling every {}s (minimum 5s). Ctrl+C to stop.",
        interval.as_secs()
    );
    let monitor = Monitor::start(Config {
        poll_interval: interval,
        ..Config::default()
    });
    let mut last: Vec<DeviceStatus> = Vec::new();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let now = monitor.snapshot();
        if now != last {
            let t = humantime_now();
            if now.is_empty() {
                println!("[{t}] no devices found yet");
            }
            for s in &now {
                println!("[{t}] {}", describe(s));
            }
            last = now;
        }
    }
}

fn describe(s: &DeviceStatus) -> String {
    let battery = s.battery.map_or("?".into(), |b| format!("{b}%"));
    format!(
        "{} {:04x} via {:04x} ({}): battery {battery}{}{}{}",
        if s.protocol.is_keyboard() { "keyboard" } else { "mouse" },
        s.product_id,
        s.interface_product_id,
        s.protocol,
        if s.charging { ", charging" } else { "" },
        if s.online { "" } else { ", offline" },
        s.firmware.map_or(String::new(), |f| format!(", firmware {f}")),
    )
}

fn humantime_now() -> String {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Local time without extra crates: show UTC hh:mm:ss.
    format!(
        "{:02}:{:02}:{:02} UTC",
        secs / 3600 % 24,
        secs / 60 % 60,
        secs % 60
    )
}

struct StderrLogger;
static LOGGER: StderrLogger = StderrLogger;

impl log::Log for StderrLogger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::max_level()
            && (m.target().starts_with("keychron_core") || m.target().starts_with("kc_probe"))
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("{:<5} {}", r.level(), r.args());
        }
    }
    fn flush(&self) {}
}
