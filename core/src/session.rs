//! Device I/O for one opened HID interface. Builds on the pure parsers in
//! `protocol`; each method returns the readings it collected.

use std::time::{Duration, Instant};

use hidapi::{HidDevice, HidResult};
use log::{debug, trace};

use crate::model::{Protocol, Reading};
use crate::protocol::{bridge1k, mouse4k, mouse8k};

/// How long to wait for the reply to a request.
const REPLY_TIMEOUT: Duration = Duration::from_millis(1000);
/// How long the 1K receiver may take to signal `Ready` (the Launcher uses 500 ms).
const ACK_TIMEOUT: Duration = Duration::from_millis(500);
/// How long to wait for a 4K reply before trying the other work-mode byte.
const MODE_PROBE_TIMEOUT: Duration = Duration::from_millis(500);
/// keychron-tray-rs uses 1 with the Ultra-Link 8K (unverified, see docs).
const INFO_TARGET_8K: u8 = 1;

pub struct Session {
    dev: HidDevice,
    protocol: Protocol,
    /// 8K: whether the info request was sent already.
    info_requested: bool,
    /// 4K: which work-mode byte gets an answer (`None` = not found yet).
    wireless_4k: Option<bool>,
}

impl Session {
    pub fn new(dev: HidDevice, protocol: Protocol) -> Self {
        Self {
            dev,
            protocol,
            info_requested: false,
            wireless_4k: None,
        }
    }

    pub fn protocol(&self) -> Protocol {
        self.protocol
    }

    /// Asks the device for its current status and returns what came back.
    /// An empty result means the device didn't answer (e.g. mouse asleep).
    pub fn poll(&mut self) -> HidResult<Vec<Reading>> {
        match self.protocol {
            Protocol::Mouse8k => self.poll_8k(),
            Protocol::Bridge1k => self.poll_1k(),
            Protocol::Mouse4k => self.poll_4k(),
        }
    }

    /// Waits up to `timeout` for reports the device sends on its own.
    pub fn listen(&mut self, timeout: Duration) -> HidResult<Vec<Reading>> {
        let mut out = Vec::new();
        self.read_until(timeout, |r| {
            if let Some(reading) = r {
                out.push(reading);
            }
            false
        })?;
        Ok(out)
    }

    fn poll_8k(&mut self) -> HidResult<Vec<Reading>> {
        if !self.info_requested {
            self.dev.write(&mouse8k::info_request(INFO_TARGET_8K))?;
            self.info_requested = true;
        }
        self.dev.write(&mouse8k::status_request())?;
        let mut out = Vec::new();
        self.read_until(REPLY_TIMEOUT, |r| {
            let done = matches!(r, Some(x) if x.battery.is_some() || x.online == Some(false));
            out.extend(r);
            done
        })?;
        Ok(out)
    }

    fn poll_1k(&mut self) -> HidResult<Vec<Reading>> {
        self.dev.send_feature_report(&bridge1k::info_request())?;

        let deadline = Instant::now() + ACK_TIMEOUT;
        let mut buf = [0u8; 65];
        let ack = loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break None;
            }
            let n = self.dev.read_timeout(&mut buf, millis(left))?;
            if n == 0 {
                continue;
            }
            trace!("1K input: {:02x?}", &buf[..n]);
            match bridge1k::parse_ack(&buf[..n]) {
                Some(bridge1k::Ack::Busy) | None => continue,
                other => break other,
            }
        };

        match ack {
            Some(bridge1k::Ack::Ready) => {
                let mut rep = [0u8; bridge1k::SHORT_REPORT_LEN];
                rep[0] = bridge1k::REPORT_ID_SHORT;
                let n = self.dev.get_feature_report(&mut rep)?;
                trace!("1K info: {:02x?}", &rep[..n]);
                Ok(bridge1k::parse_info(&rep[..n])
                    .map(|mut r| {
                        r.online = Some(true);
                        r
                    })
                    .into_iter()
                    .collect())
            }
            Some(bridge1k::Ack::Other(status)) => {
                debug!("1K receiver answered status {status:#04x}: no reachable mouse");
                Ok(vec![Reading {
                    online: Some(false),
                    ..Default::default()
                }])
            }
            // Timed out. Don't read the feature report: it would return the previous reply.
            _ => Ok(Vec::new()),
        }
    }

    fn poll_4k(&mut self) -> HidResult<Vec<Reading>> {
        // Until we know which work-mode byte this interface answers to, try both.
        let modes = match self.wireless_4k {
            Some(w) => vec![w],
            None => vec![false, true],
        };
        let mut out = Vec::new();
        for wireless in modes {
            self.dev.write(&mouse4k::status_request(wireless))?;
            let timeout = if self.wireless_4k.is_some() {
                REPLY_TIMEOUT
            } else {
                MODE_PROBE_TIMEOUT
            };
            let mut answered = false;
            let mut buf = [0u8; 65];
            let deadline = Instant::now() + timeout;
            loop {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                let n = self.dev.read_timeout(&mut buf, millis(left))?;
                if n == 0 {
                    continue;
                }
                let d = &buf[..n];
                trace!("4K input: {d:02x?}");
                out.extend(mouse4k::parse(d));
                if mouse4k::is_status_reply(d) {
                    answered = true;
                    break;
                }
            }
            if answered {
                if self.wireless_4k.is_none() {
                    debug!("4K interface answers with wireless = {wireless}");
                }
                self.wireless_4k = Some(wireless);
                break;
            }
        }
        Ok(out)
    }

    /// Reads input reports until `deadline` passes or `on_report` returns true.
    /// Passes the parsed reading (or `None` for reports we don't understand).
    fn read_until(
        &self,
        timeout: Duration,
        mut on_report: impl FnMut(Option<Reading>) -> bool,
    ) -> HidResult<()> {
        let deadline = Instant::now() + timeout;
        let mut buf = [0u8; 65];
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            let n = self.dev.read_timeout(&mut buf, millis(left))?;
            if n == 0 {
                continue;
            }
            let report = &buf[..n];
            trace!("{} input: {report:02x?}", self.protocol);
            let reading = match self.protocol {
                // Numbered reports: skip the report ID.
                Protocol::Mouse8k => report.get(1..).and_then(mouse8k::parse),
                Protocol::Mouse4k => mouse4k::parse(report),
                // The 1K receiver sends only command acks on its own.
                Protocol::Bridge1k => None,
            };
            if on_report(reading) {
                return Ok(());
            }
        }
    }
}

fn millis(d: Duration) -> i32 {
    d.as_millis().clamp(1, i32::MAX as u128) as i32
}
