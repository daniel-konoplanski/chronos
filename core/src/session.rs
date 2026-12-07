//! Device I/O for one opened HID interface, built on the pure parsers in `protocol`.

use std::time::{Duration, Instant};

use hidapi::{HidDevice, HidResult};
use log::{debug, trace};

use crate::model::{Protocol, Reading};
use crate::protocol::keyboard::{self, LinkState};
use crate::protocol::{bridge1k, mouse4k, mouse8k};

const REPLY_TIMEOUT: Duration = Duration::from_millis(1000);
/// The Launcher waits 500 ms, but the first request after an idle period takes
/// about 1.4 s on a Keychron Link (docs/protocol.md → "Wake-up delay").
const ACK_TIMEOUT_1K: Duration = Duration::from_secs(3);
const ATTEMPTS_1K: usize = 2;
/// How long to wait for a 4K reply before trying the other work-mode byte.
const MODE_PROBE_TIMEOUT: Duration = Duration::from_millis(500);
/// keychron-tray-rs uses 1 with the Ultra-Link 8K (unverified, see docs).
const INFO_TARGET_8K: u8 = 1;
/// The Keychron Link answers its own state request.
const LINK_STATE_TIMEOUT: Duration = Duration::from_millis(500);
const KEYBOARD_REPLY_TIMEOUT: Duration = Duration::from_millis(1000);
/// The first battery request after idle can be lost (docs/protocol.md → "Keyboards").
const ATTEMPTS_KEYBOARD: usize = 2;

/// The HID calls a session needs; implemented by `hidapi::HidDevice` and by test fakes.
pub trait HidIo {
    fn write(&self, data: &[u8]) -> HidResult<usize>;
    fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> HidResult<usize>;
    fn send_feature_report(&self, data: &[u8]) -> HidResult<()>;
    fn get_feature_report(&self, buf: &mut [u8]) -> HidResult<usize>;
}

impl HidIo for HidDevice {
    fn write(&self, data: &[u8]) -> HidResult<usize> {
        HidDevice::write(self, data)
    }
    fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> HidResult<usize> {
        HidDevice::read_timeout(self, buf, timeout_ms)
    }
    fn send_feature_report(&self, data: &[u8]) -> HidResult<()> {
        HidDevice::send_feature_report(self, data)
    }
    fn get_feature_report(&self, buf: &mut [u8]) -> HidResult<usize> {
        HidDevice::get_feature_report(self, buf)
    }
}

pub struct Session<D = HidDevice> {
    dev: D,
    protocol: Protocol,
    ack_timeout_1k: Duration,
    info_requested_8k: bool,
    /// Which 4K work-mode byte gets an answer, once known.
    wireless_4k: Option<bool>,
    /// Whether a keyboard interface belongs to a Keychron Link (`true`) or to a
    /// keyboard on its cable (`false`), once known.
    keyboard_via_link: Option<bool>,
    keyboard_reply_timeout: Duration,
}

impl<D: HidIo> Session<D> {
    pub fn new(dev: D, protocol: Protocol) -> Self {
        Self {
            dev,
            protocol,
            ack_timeout_1k: ACK_TIMEOUT_1K,
            info_requested_8k: false,
            wireless_4k: None,
            keyboard_via_link: None,
            keyboard_reply_timeout: KEYBOARD_REPLY_TIMEOUT,
        }
    }

    pub fn protocol(&self) -> Protocol {
        self.protocol
    }

    /// Asks the device for its current status and returns the readings it sent back.
    ///
    /// An empty result means the device didn't answer, for example because it's asleep
    /// or a keyboard runs stock firmware.
    ///
    /// # Errors
    /// Returns the HID error if the device was unplugged or a write failed.
    pub fn poll(&mut self) -> HidResult<Vec<Reading>> {
        match self.protocol {
            Protocol::Mouse8k => self.poll_8k(),
            Protocol::Bridge1k => self.poll_1k(),
            Protocol::Mouse4k => self.poll_4k(),
            Protocol::Keyboard => self.poll_keyboard(),
        }
    }

    /// Waits up to `timeout` for reports the device sends on its own.
    ///
    /// # Errors
    /// Returns the HID error if the device was unplugged.
    pub fn listen(&mut self, timeout: Duration) -> HidResult<Vec<Reading>> {
        let mut out = Vec::new();
        self.read_until(timeout, |r| {
            out.extend(r);
            false
        })?;
        Ok(out)
    }

    fn poll_8k(&mut self) -> HidResult<Vec<Reading>> {
        if !self.info_requested_8k {
            self.dev.write(&mouse8k::info_request(INFO_TARGET_8K))?;
            self.info_requested_8k = true;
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
        for attempt in 1..=ATTEMPTS_1K {
            // Acks from an earlier, timed-out request would make us read a stale reply.
            self.drain()?;
            self.dev.send_feature_report(&bridge1k::info_request())?;
            match self.wait_for_ack_1k()? {
                Some(bridge1k::Ack::Ready) => {
                    let mut rep = [0u8; bridge1k::SHORT_REPORT_LEN];
                    rep[0] = bridge1k::REPORT_ID_SHORT;
                    let n = self.dev.get_feature_report(&mut rep)?;
                    trace!("1K info: {:02x?}", &rep[..n]);
                    let reading = bridge1k::parse_info(&rep[..n]).map(|r| Reading {
                        online: Some(true),
                        ..r
                    });
                    return Ok(reading.into_iter().collect());
                }
                Some(bridge1k::Ack::Other(status)) => {
                    debug!("1K receiver answered status {status:#04x}: no reachable mouse");
                    return Ok(vec![Reading {
                        online: Some(false),
                        ..Default::default()
                    }]);
                }
                _ => debug!("1K receiver: no ready signal (attempt {attempt}/{ATTEMPTS_1K})"),
            }
        }
        Ok(Vec::new())
    }

    /// Returns the first ack other than `Busy`, or `None` if none arrives in time.
    fn wait_for_ack_1k(&self) -> HidResult<Option<bridge1k::Ack>> {
        let started = Instant::now();
        let deadline = started + self.ack_timeout_1k;
        let mut buf = [0u8; 65];
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            let n = self.dev.read_timeout(&mut buf, millis(left))?;
            if n == 0 {
                continue;
            }
            trace!("1K input after {:?}: {:02x?}", started.elapsed(), &buf[..n]);
            match bridge1k::parse_ack(&buf[..n]) {
                Some(bridge1k::Ack::Busy) | None => continue,
                ack => return Ok(ack),
            }
        }
    }

    fn drain(&self) -> HidResult<()> {
        let mut buf = [0u8; 65];
        while self.dev.read_timeout(&mut buf, 0)? > 0 {
            trace!("discarded stale input: {:02x?}", &buf[..4]);
        }
        Ok(())
    }

    fn poll_keyboard(&mut self) -> HidResult<Vec<Reading>> {
        let mut target = None;
        if self.keyboard_via_link != Some(false) {
            let reply = self.query_keyboard(&keyboard::link_state_request(), LINK_STATE_TIMEOUT)?;
            match reply.as_deref().and_then(keyboard::parse_link_state) {
                Some(LinkState::NotALink) => {
                    debug!("keyboard interface is a keyboard on its cable");
                    self.keyboard_via_link = Some(false);
                }
                Some(LinkState::NoneConnected) => {
                    self.keyboard_via_link = Some(true);
                    return Ok(vec![Reading {
                        online: Some(false),
                        ..Default::default()
                    }]);
                }
                Some(LinkState::Connected(pid)) => {
                    self.keyboard_via_link = Some(true);
                    target = Some(pid);
                }
                None => {
                    debug!("keyboard interface: no answer to the Link state request");
                    return Ok(Vec::new());
                }
            }
        }

        for attempt in 1..=ATTEMPTS_KEYBOARD {
            let timeout = self.keyboard_reply_timeout;
            let Some(reply) = self.query_keyboard(&keyboard::battery_request(), timeout)? else {
                debug!("keyboard: no battery reply (attempt {attempt}/{ATTEMPTS_KEYBOARD})");
                continue;
            };
            if keyboard::is_unhandled(&reply) {
                debug!("keyboard has no battery command (stock firmware?)");
            }
            // The product ID only comes with a battery value, so a device that can't
            // report one (a mouse behind the Link, stock firmware) never shows up.
            let reading = keyboard::parse_battery(&reply).map(|r| Reading {
                product_id: target,
                online: Some(true),
                ..r
            });
            return Ok(reading.into_iter().collect());
        }
        Ok(Vec::new())
    }

    /// Sends a keyboard request and returns its reply (or the "unhandled" reply),
    /// or `None` if none arrives within `timeout`. Other reports are skipped.
    fn query_keyboard(&self, request: &[u8], timeout: Duration) -> HidResult<Option<Vec<u8>>> {
        let cmd = request[1];
        self.drain()?;
        self.dev.write(request)?;
        let deadline = Instant::now() + timeout;
        let mut buf = [0u8; 65];
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            let n = self.dev.read_timeout(&mut buf, millis(left))?;
            if n == 0 {
                continue;
            }
            let report = &buf[..n];
            trace!("keyboard input for {cmd:#04x}: {report:02x?}");
            if keyboard::is_reply_to(cmd, report) {
                return Ok(Some(report.to_vec()));
            }
        }
    }

    fn poll_4k(&mut self) -> HidResult<Vec<Reading>> {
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

    /// Reads input reports until `timeout` passes or `on_report` returns true.
    /// `on_report` gets `None` for reports that don't parse.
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
                // The 1K receiver only sends command acks on its own,
                // and keyboards only answer requests.
                Protocol::Bridge1k | Protocol::Keyboard => None,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    const BUSY: [u8; 3] = [0x54, 0xE4, 0x00];
    const READY: [u8; 3] = [0x54, 0xE4, 0x01];
    const NO_MOUSE: [u8; 3] = [0x54, 0xE4, 0x04];
    /// Captured from a Keychron Link with mouse 0xD044 at 24 %.
    const INFO_24: [u8; 21] = [
        0x51, 0x06, 0x01, 0x00, 0x34, 0x34, 0x44, 0xd0, 0x10, 0x00, 0x09, 0x18, 0, 0, 0, 0, 0, 0,
        0, 0, 0,
    ];

    /// A Keychron Link that answers each feature request with a scripted list of acks.
    #[derive(Default)]
    struct FakeLink {
        /// Acks queued after the n-th `send_feature_report`.
        acks_per_request: Vec<Vec<&'static [u8]>>,
        pending: RefCell<VecDeque<Vec<u8>>>,
        requests: RefCell<usize>,
    }

    impl FakeLink {
        fn new(acks_per_request: Vec<Vec<&'static [u8]>>) -> Self {
            Self {
                acks_per_request,
                ..Default::default()
            }
        }
    }

    impl HidIo for FakeLink {
        fn write(&self, data: &[u8]) -> HidResult<usize> {
            Ok(data.len())
        }
        fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> HidResult<usize> {
            match self.pending.borrow_mut().pop_front() {
                Some(r) => {
                    buf[..r.len()].copy_from_slice(&r);
                    Ok(r.len())
                }
                None => {
                    std::thread::sleep(Duration::from_millis(timeout_ms.max(0) as u64));
                    Ok(0)
                }
            }
        }
        fn send_feature_report(&self, _: &[u8]) -> HidResult<()> {
            let mut n = self.requests.borrow_mut();
            let acks = self.acks_per_request.get(*n).cloned().unwrap_or_default();
            self.pending
                .borrow_mut()
                .extend(acks.into_iter().map(<[u8]>::to_vec));
            *n += 1;
            Ok(())
        }
        fn get_feature_report(&self, buf: &mut [u8]) -> HidResult<usize> {
            buf[..INFO_24.len()].copy_from_slice(&INFO_24);
            Ok(INFO_24.len())
        }
    }

    fn session(link: FakeLink) -> Session<FakeLink> {
        let mut s = Session::new(link, Protocol::Bridge1k);
        s.ack_timeout_1k = Duration::from_millis(50);
        s
    }

    // spec: MOUSE-002
    #[test]
    fn reads_battery_after_busy_then_ready() {
        let mut s = session(FakeLink::new(vec![vec![&BUSY, &READY]]));
        let r = s.poll().unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].battery, Some(24));
        assert_eq!(r[0].online, Some(true));
        assert_eq!(*s.dev.requests.borrow(), 1);
    }

    // spec: MOUSE-003
    #[test]
    fn retries_once_when_the_first_request_times_out() {
        let mut s = session(FakeLink::new(vec![vec![&BUSY], vec![&BUSY, &READY]]));
        let r = s.poll().unwrap();
        assert_eq!(r[0].battery, Some(24));
        assert_eq!(*s.dev.requests.borrow(), 2);
    }

    // spec: MOUSE-003
    #[test]
    fn gives_up_after_two_silent_attempts() {
        let mut s = session(FakeLink::new(vec![vec![], vec![]]));
        assert!(s.poll().unwrap().is_empty());
        assert_eq!(*s.dev.requests.borrow(), 2);
    }

    // spec: MOUSE-004
    #[test]
    fn other_status_means_no_reachable_mouse() {
        let mut s = session(FakeLink::new(vec![vec![&BUSY, &NO_MOUSE]]));
        let r = s.poll().unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].online, Some(false));
        assert_eq!(r[0].battery, None);
    }

    /// Reports sent back for one request; empty means no reply.
    type Replies = Vec<&'static [u8]>;

    /// A keyboard raw-HID interface that answers each command with scripted replies,
    /// in order, one entry per request.
    #[derive(Default)]
    struct FakeKeyboard {
        script: RefCell<Vec<(u8, VecDeque<Replies>)>>,
        pending: RefCell<VecDeque<Vec<u8>>>,
        sent: RefCell<Vec<u8>>,
    }

    impl FakeKeyboard {
        fn new(script: Vec<(u8, Vec<Replies>)>) -> Self {
            Self {
                script: RefCell::new(script.into_iter().map(|(c, r)| (c, r.into())).collect()),
                ..Default::default()
            }
        }
    }

    impl HidIo for FakeKeyboard {
        fn write(&self, data: &[u8]) -> HidResult<usize> {
            assert_eq!(data.len(), keyboard::REPORT_LEN + 1);
            assert_eq!(data[0], 0, "no report ID on this interface");
            let cmd = data[1];
            self.sent.borrow_mut().push(cmd);
            let mut script = self.script.borrow_mut();
            let replies = script
                .iter_mut()
                .find(|(c, _)| *c == cmd)
                .and_then(|(_, r)| r.pop_front())
                .unwrap_or_default();
            self.pending
                .borrow_mut()
                .extend(replies.into_iter().map(<[u8]>::to_vec));
            Ok(data.len())
        }
        fn read_timeout(&self, buf: &mut [u8], timeout_ms: i32) -> HidResult<usize> {
            match self.pending.borrow_mut().pop_front() {
                Some(r) => {
                    buf[..r.len()].copy_from_slice(&r);
                    Ok(r.len())
                }
                None => {
                    std::thread::sleep(Duration::from_millis(timeout_ms.max(0) as u64));
                    Ok(0)
                }
            }
        }
        fn send_feature_report(&self, _: &[u8]) -> HidResult<()> {
            unreachable!("keyboards use output reports")
        }
        fn get_feature_report(&self, _: &mut [u8]) -> HidResult<usize> {
            unreachable!("keyboards use output reports")
        }
    }

    const B2_KEYBOARD: &[u8] = &[0xb2, 0x01, 0x34, 0x34, 0x23, 0x0a, 0x01];
    const B2_MOUSE: &[u8] = &[0xb2, 0x01, 0x34, 0x34, 0x44, 0xd0, 0x01];
    const B2_NONE: &[u8] = &[0xb2, 0x01, 0x34, 0x34, 0x23, 0x0a, 0x00];
    const A4_LINK: &[u8] = &[0xa4, 0x37, 0xb6, 0x0e, 0x00, 0x04];
    const A4_CABLE: &[u8] = &[0xa4, 0x4c, 0x53, 0x0f, 0x01, 0x01];
    const UNHANDLED: &[u8] = &[0xff];

    fn keyboard_session(kb: FakeKeyboard) -> Session<FakeKeyboard> {
        let mut s = Session::new(kb, Protocol::Keyboard);
        s.keyboard_reply_timeout = Duration::from_millis(50);
        s
    }

    // spec: KBD-001, KBD-003, KBD-006
    #[test]
    fn keyboard_via_link_retries_lost_battery_request() {
        let mut s = keyboard_session(FakeKeyboard::new(vec![
            (0xB2, vec![vec![B2_KEYBOARD]]),
            (0xA4, vec![vec![], vec![&[0x01, 0x02], A4_LINK]]),
        ]));
        let r = s.poll().unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].product_id, Some(0x0A23));
        assert_eq!(r[0].battery, Some(55));
        assert_eq!(r[0].charging, Some(false));
        assert_eq!(r[0].online, Some(true));
        assert_eq!(*s.dev.sent.borrow(), [0xB2, 0xA4, 0xA4]);
    }

    // spec: KBD-001
    #[test]
    fn keyboard_on_cable_skips_link_state_after_the_first_poll() {
        let mut s = keyboard_session(FakeKeyboard::new(vec![
            (0xB2, vec![vec![UNHANDLED]]),
            (0xA4, vec![vec![A4_CABLE], vec![A4_CABLE]]),
        ]));
        let r = s.poll().unwrap();
        assert_eq!(r[0].product_id, None, "the interface is the keyboard itself");
        assert_eq!(r[0].battery, Some(76));
        assert_eq!(r[0].charging, Some(true));
        s.poll().unwrap();
        assert_eq!(*s.dev.sent.borrow(), [0xB2, 0xA4, 0xA4]);
    }

    // spec: KBD-001
    #[test]
    fn link_without_connected_keyboard_is_offline() {
        let mut s = keyboard_session(FakeKeyboard::new(vec![(0xB2, vec![vec![B2_NONE]])]));
        let r = s.poll().unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].online, Some(false));
        assert_eq!(r[0].product_id, None);
        assert_eq!(*s.dev.sent.borrow(), [0xB2]);
    }

    // spec: KBD-004
    #[test]
    fn stock_firmware_gives_no_reading() {
        let mut s = keyboard_session(FakeKeyboard::new(vec![
            (0xB2, vec![vec![UNHANDLED]]),
            (0xA4, vec![vec![UNHANDLED]]),
        ]));
        assert!(s.poll().unwrap().is_empty());
        assert_eq!(*s.dev.sent.borrow(), [0xB2, 0xA4], "unhandled is final, no retry");
    }

    // spec: KBD-003, KBD-005
    #[test]
    fn silent_device_behind_link_gives_no_reading() {
        // The M7 mouse ignores A4 (docs/protocol.md).
        let mut s = keyboard_session(FakeKeyboard::new(vec![(0xB2, vec![vec![B2_MOUSE]])]));
        assert!(s.poll().unwrap().is_empty());
        assert_eq!(*s.dev.sent.borrow(), [0xB2, 0xA4, 0xA4]);
    }

    // spec: KBD-006
    #[test]
    fn stale_keyboard_reply_is_discarded_before_a_request() {
        let kb = FakeKeyboard::new(vec![(0xB2, vec![vec![B2_KEYBOARD]])]);
        kb.pending.borrow_mut().push_back(A4_LINK.to_vec());
        let mut s = keyboard_session(kb);
        assert!(s.poll().unwrap().is_empty());
    }

    // spec: MOUSE-001
    #[test]
    fn stale_acks_are_discarded_before_a_request() {
        let link = FakeLink::new(vec![vec![]]);
        link.pending.borrow_mut().push_back(READY.to_vec());
        let mut s = session(link);
        s.ack_timeout_1k = Duration::from_millis(20);
        // Without draining, the stale Ready would be taken as the answer.
        assert!(s.poll().unwrap().is_empty());
    }
}
