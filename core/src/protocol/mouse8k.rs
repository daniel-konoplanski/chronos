//! 8K protocol: usage page 0xFFC1 (Ultra-Link 8K receiver, 8K mice on cable).
//! Uses numbered input/output reports; see docs/protocol.md → "8K protocol".

use crate::model::{Reading, battery_percent, firmware};

pub const USAGE_PAGE: u16 = 0xFFC1;
pub const USAGE: u16 = 0x0001;

pub const REPORT_ID_INFO: u8 = 0xB5;
pub const REPORT_ID_STATUS: u8 = 0xB3;

const TYPE_INFO: u8 = 0x02;
const TYPE_FULL_STATUS: u8 = 0x06;
const TYPE_BASE: u8 = 0xE2;
const TYPE_STATUS: u8 = 0x01;
const TYPE_STATUS_WIRELESS: u8 = 0x41;

/// Output report asking for device info (report ID + 20 data bytes).
/// `target`: the Launcher sends 0; keychron-tray-rs sends 1 (unverified, see docs).
pub fn info_request(target: u8) -> [u8; 21] {
    let mut b = [0u8; 21];
    b[0] = REPORT_ID_INFO;
    b[1] = TYPE_INFO;
    b[2] = target;
    b
}

/// Output report asking for the full status (report ID + 63 data bytes).
pub fn status_request() -> [u8; 64] {
    let mut b = [0u8; 64];
    b[0] = REPORT_ID_STATUS;
    b[1] = TYPE_FULL_STATUS;
    b
}

/// True if the reading came from a full-status reply (the answer to `status_request`).
pub fn is_full_status(payload: &[u8]) -> bool {
    payload.first() == Some(&TYPE_FULL_STATUS) && payload.len() >= 20
}

/// Parses an input report payload (report ID already removed).
pub fn parse(d: &[u8]) -> Option<Reading> {
    match *d.first()? {
        TYPE_INFO if d.len() >= 10 => {
            let pid = u16::from_le_bytes([d[5], d[6]]);
            Some(Reading {
                product_id: (pid != 0).then_some(pid),
                firmware: Some(firmware(d[8], d[7])),
                ..Default::default()
            })
        }
        TYPE_FULL_STATUS if d.len() >= 20 => Some(Reading {
            battery: battery_percent(d[19] & 0x7F),
            charging: Some(d[19] >> 7 == 1),
            ..Default::default()
        }),
        TYPE_BASE if d.len() >= 5 => {
            let online = d[2] == 1;
            Some(Reading {
                online: Some(online),
                // Only trust battery/charging while the mouse is connected.
                battery: if online { battery_percent(d[4]) } else { None },
                charging: online.then_some(d[3] != 0),
                ..Default::default()
            })
        }
        TYPE_STATUS | TYPE_STATUS_WIRELESS
            if d.len() >= 7 && matches!(d[2], 0x8C | 0x8E) && d[3] == 1 =>
        {
            Some(Reading {
                battery: battery_percent(d[6]),
                charging: Some(d[5] != 0),
                ..Default::default()
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: POLL-009
    #[test]
    fn requests() {
        let i = info_request(1);
        assert_eq!(&i[..3], &[0xB5, 0x02, 0x01]);
        let s = status_request();
        assert_eq!(s.len(), 64);
        assert_eq!(&s[..2], &[0xB3, 0x06]);
    }

    // spec: MOUSE-007
    #[test]
    fn full_status_battery_and_charging() {
        let mut d = [0u8; 54];
        d[0] = 0x06;
        d[19] = 0x80 | 57;
        let r = parse(&d).unwrap();
        assert_eq!(r.battery, Some(57));
        assert_eq!(r.charging, Some(true));
        assert!(is_full_status(&d));
    }

    // spec: MOUSE-007
    #[test]
    fn info_product_id_and_firmware() {
        let d = [0x02, 0x06, 0x00, 0x34, 0x34, 0x49, 0xd0, 0x01, 0x01, 0x01];
        let r = parse(&d).unwrap();
        assert_eq!(r.product_id, Some(0xD049));
        assert_eq!(r.firmware.unwrap().to_string(), "1.0.1");
    }

    // spec: MOUSE-007
    #[test]
    fn base_report() {
        let r = parse(&[0xE2, 1, 1, 0, 83, 2, 3, 5]).unwrap();
        assert_eq!(r.online, Some(true));
        assert_eq!(r.battery, Some(83));
        assert_eq!(r.charging, Some(false));

        // Disconnected: battery is not trusted.
        let r = parse(&[0xE2, 1, 0, 0, 255, 2, 3, 5]).unwrap();
        assert_eq!(r.online, Some(false));
        assert_eq!(r.battery, None);
    }

    // spec: MOUSE-007
    #[test]
    fn status_report_filter() {
        let r = parse(&[0x41, 0, 0x8C, 1, 0, 1, 90, 0, 2, 3]).unwrap();
        assert_eq!(r.battery, Some(90));
        assert_eq!(r.charging, Some(true));
        assert_eq!(parse(&[0x41, 0, 0x81, 1, 0, 1, 90, 0, 2, 3]), None);
    }

    // spec: MOUSE-007
    #[test]
    fn short_or_unknown_reports_are_ignored() {
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&[0x06, 1, 2]), None);
        assert_eq!(parse(&[0x99; 30]), None);
    }
}
