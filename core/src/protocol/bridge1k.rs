//! 1K protocol: Keychron Link receiver, usage page 0x008C.
//! Commands are feature reports; see docs/protocol.md → "1K protocol".

use crate::model::{Reading, battery_percent, firmware};

pub const USAGE_PAGE: u16 = 0x008C;
pub const USAGE: u16 = 0x0001;

/// Feature report used for short commands (20 data bytes).
pub const REPORT_ID_SHORT: u8 = 0x51;
/// Feature report length including the report ID.
pub const SHORT_REPORT_LEN: usize = 21;
/// Input report carrying the command status `[0xE4, status]`.
pub const REPORT_ID_STATUS: u8 = 0x54;

const CMD_INFO: u8 = 0x06;
const STATUS_TYPE: u8 = 0xE4;

/// Command status sent by the receiver on input report 0x54.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ack {
    /// 0x00: command received, still working.
    Busy,
    /// 0x01: reply is ready to be read with a feature-report read.
    Ready,
    /// Anything else. 0x04 was seen on a Link with no reachable mouse.
    Other(u8),
}

/// `send_feature_report` buffer for the info/status command.
pub fn info_request() -> [u8; SHORT_REPORT_LEN] {
    let mut b = [0u8; SHORT_REPORT_LEN];
    b[0] = REPORT_ID_SHORT;
    b[1] = CMD_INFO;
    b
}

/// Parses an input report as returned by `hidapi` (report ID first).
pub fn parse_ack(report: &[u8]) -> Option<Ack> {
    match report {
        [REPORT_ID_STATUS, STATUS_TYPE, status, ..] => Some(match status {
            0x00 => Ack::Busy,
            0x01 => Ack::Ready,
            s => Ack::Other(*s),
        }),
        _ => None,
    }
}

/// Parses the feature report read back after an `Ack::Ready` (report ID first).
pub fn parse_info(report: &[u8]) -> Option<Reading> {
    let (&id, d) = report.split_first()?;
    if id != REPORT_ID_SHORT || d.len() < 12 || d[0] != CMD_INFO {
        return None;
    }
    let product_id = u16::from_le_bytes([d[5], d[6]]);
    let charge_state = d[11] & 0x03;
    Some(Reading {
        product_id: (product_id != 0).then_some(product_id),
        battery: battery_percent(d[10]),
        // Unverified: 1 and 2 = charging, 0 and 3 = not (see docs/protocol.md).
        charging: Some(matches!(charge_state, 1 | 2)),
        online: None,
        firmware: Some(firmware(d[8], d[7])),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FirmwareVersion;

    /// Captured from a Keychron Link 0xD030 with mouse 0xD044 (31 %, confirmed in Launcher).
    const CAPTURED_INFO: [u8; 21] = [
        0x51, 0x06, 0x01, 0x00, 0x34, 0x34, 0x44, 0xd0, 0x10, 0x00, 0x09, 0x1f, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    // spec: POLL-009
    #[test]
    fn request_bytes() {
        let r = info_request();
        assert_eq!(r.len(), 21);
        assert_eq!(&r[..2], &[0x51, 0x06]);
        assert!(r[2..].iter().all(|&b| b == 0));
    }

    // spec: MOUSE-002, MOUSE-005
    #[test]
    fn parses_captured_info() {
        let r = parse_info(&CAPTURED_INFO).unwrap();
        assert_eq!(r.product_id, Some(0xD044));
        assert_eq!(r.battery, Some(31));
        assert_eq!(r.charging, Some(false));
        assert_eq!(
            r.firmware,
            Some(FirmwareVersion {
                major: 0,
                minor: 1,
                patch: 0
            })
        );
    }

    // spec: MOUSE-005
    #[test]
    fn charge_state_mapping() {
        let mut b = CAPTURED_INFO;
        for (state, charging) in [(0, false), (1, true), (2, true), (3, false)] {
            b[12] = state;
            assert_eq!(parse_info(&b).unwrap().charging, Some(charging), "state {state}");
        }
    }

    // spec: MOUSE-005
    #[test]
    fn rejects_other_reports() {
        assert_eq!(parse_info(&[]), None);
        assert_eq!(parse_info(&[0x52, 0x06, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), None);
        let mut b = CAPTURED_INFO;
        b[1] = 0x07;
        assert_eq!(parse_info(&b), None);
    }

    // spec: MOUSE-002, MOUSE-004
    #[test]
    fn parses_acks() {
        assert_eq!(parse_ack(&[0x54, 0xe4, 0x00, 0]), Some(Ack::Busy));
        assert_eq!(parse_ack(&[0x54, 0xe4, 0x01, 0]), Some(Ack::Ready));
        assert_eq!(parse_ack(&[0x54, 0xe4, 0x04, 0]), Some(Ack::Other(4)));
        assert_eq!(parse_ack(&[0xb1, 0xe4, 0x01]), None);
        assert_eq!(parse_ack(&[0x54]), None);
    }
}
