//! 4K / 8K-Nordic protocol: usage page 0xFF0A.
//! Unverified on hardware; assumes no report IDs. See docs/protocol.md → "4K / 8K-Nordic".

use crate::model::{Reading, battery_percent};

pub const USAGE_PAGE: u16 = 0xFF0A;
pub const USAGE: u16 = 0x0001;

const CMD_STATUS: u8 = 0x01;
const WIRELESS_FLAG: u8 = 0x40;
const STATUS_SUBCMD: u8 = 0x81;
const CHECKSUM_BASE: u8 = 0xA1;

/// Vendor IDs that mark the 8K-Nordic reply layout (product ID at d[8..10]).
const NORDIC_VENDOR_IDS: [u16; 2] = [0x3434, 0x362D];

/// Write buffer for the status ("getPower") request: leading 0x00 report ID
/// followed by 64 data bytes. `wireless` sets the work-mode bit (0x41).
pub fn status_request(wireless: bool) -> [u8; 65] {
    let mut b = [0u8; 65];
    let p = &mut b[1..];
    p[0] = CMD_STATUS | if wireless { WIRELESS_FLAG } else { 0 };
    p[2] = STATUS_SUBCMD;
    p[3] = 0x01;
    p[63] = checksum(&p[..63]);
    b
}

/// `0xA1 − (sum & 0xFF)`, wrapping, as computed by the Launcher.
fn checksum(bytes: &[u8]) -> u8 {
    let sum = bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    CHECKSUM_BASE.wrapping_sub(sum)
}

/// True if the payload is the reply to `status_request`.
pub fn is_status_reply(d: &[u8]) -> bool {
    d.len() >= 12
        && matches!(d[0], 0x01 | 0x41)
        && d[3] == 1
        && !matches!(d[2], 0x8C | 0x8E)
}

/// Parses an input report payload (no report ID on this interface).
pub fn parse(d: &[u8]) -> Option<Reading> {
    if d.len() < 7 || !matches!(d[0], 0x01 | 0x41) || d[3] != 1 {
        return None;
    }
    if matches!(d[2], 0x8C | 0x8E) {
        // Status pushed by the device: same layout as the 8K protocol.
        return Some(Reading {
            battery: battery_percent(d[6]),
            charging: Some(d[5] != 0),
            ..Default::default()
        });
    }
    if d.len() < 12 {
        return None;
    }
    let vid = u16::from_le_bytes([d[6], d[7]]);
    let pid = u16::from_le_bytes([d[8], d[9]]);
    let charge_state = d[10];
    Some(Reading {
        product_id: (NORDIC_VENDOR_IDS.contains(&vid) && pid != 0).then_some(pid),
        battery: battery_percent(d[11]),
        // The Launcher maps 3 to 0; anything else non-zero is charging.
        charging: Some(charge_state != 0 && charge_state != 3),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: POLL-009
    #[test]
    fn request_layout_and_checksum() {
        let r = status_request(false);
        assert_eq!(r[0], 0x00, "report ID");
        assert_eq!(&r[1..5], &[0x01, 0x00, 0x81, 0x01]);
        // Launcher: 161 - (1 + 129 + 1) = 30
        assert_eq!(r[64], 30);
        let sum: u32 = r[1..].iter().map(|&b| b as u32).sum();
        assert_eq!(sum % 256, 161);

        let w = status_request(true);
        assert_eq!(w[1], 0x41);
        assert_eq!(w[64], 161u8.wrapping_sub(0x41 + 0x81 + 1));
    }

    // spec: MOUSE-009
    #[test]
    fn nordic_status_reply() {
        let mut d = [0u8; 32];
        d[0] = 0x01;
        d[2] = 0x81;
        d[3] = 1;
        d[6..10].copy_from_slice(&[0x34, 0x34, 0x40, 0xd0]);
        d[10] = 1;
        d[11] = 76;
        assert!(is_status_reply(&d));
        let r = parse(&d).unwrap();
        assert_eq!(r.product_id, Some(0xD040));
        assert_eq!(r.battery, Some(76));
        assert_eq!(r.charging, Some(true));
    }

    // spec: MOUSE-009
    #[test]
    fn plain_4k_reply_has_no_product_id_and_maps_state_3() {
        let mut d = [0u8; 32];
        d[0] = 0x41;
        d[2] = 0x81;
        d[3] = 1;
        d[10] = 3;
        d[11] = 50;
        let r = parse(&d).unwrap();
        assert_eq!(r.product_id, None);
        assert_eq!(r.charging, Some(false));
        assert_eq!(r.battery, Some(50));
    }

    // spec: MOUSE-009
    #[test]
    fn pushed_status() {
        let r = parse(&[0x01, 0, 0x8E, 1, 0, 0, 64, 0, 0]).unwrap();
        assert_eq!(r.battery, Some(64));
        assert_eq!(r.charging, Some(false));
        assert!(!is_status_reply(&[0x01, 0, 0x8E, 1, 0, 0, 64, 0, 0, 0, 0, 0]));
    }

    // spec: MOUSE-009
    #[test]
    fn ignores_other_reports() {
        assert_eq!(parse(&[0x02, 0, 0x81, 1, 0, 0, 0]), None);
        assert_eq!(parse(&[0x01, 0, 0x81, 0, 0, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(parse(&[0x01]), None);
    }
}
