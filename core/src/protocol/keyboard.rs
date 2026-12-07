//! Keyboard raw-HID interface (usage page 0xFF60), on a Keychron Link or a keyboard on its cable.
//! No report IDs; battery needs patched firmware. See docs/protocol.md → "Keyboards".

use crate::model::{Reading, battery_percent};
use crate::protocol::VENDOR_ID;

pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x0061;
/// Data bytes per report, without the leading report ID 0 that writes need.
pub const REPORT_LEN: usize = 32;

/// Keychron Link `FR_GET_STATE`: lists the devices paired with the Link.
pub const CMD_LINK_STATE: u8 = 0xB2;
/// `KC_GET_BATTERY`, added by the firmware patch.
pub const CMD_BATTERY: u8 = 0xA4;
/// VIA's reply type for commands the firmware doesn't know.
const UNHANDLED: u8 = 0xFF;

const MAX_SLOTS: usize = 3;
const FIRST_SLOT: usize = 2;
const SLOT_LEN: usize = 5;
const CHARGE_STATE_CHARGING: u8 = 1;

/// What the Keychron Link reported about its paired devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    /// The interface answered "unhandled": it's a keyboard on its cable, not a Link.
    NotALink,
    /// A Link with no connected device (keyboard off, asleep or on its cable).
    NoneConnected,
    /// A Link whose first connected Keychron device has this product ID.
    Connected(u16),
}

/// Write buffer for the Link state request.
pub fn link_state_request() -> [u8; REPORT_LEN + 1] {
    request(CMD_LINK_STATE)
}

/// Write buffer for the battery request.
pub fn battery_request() -> [u8; REPORT_LEN + 1] {
    request(CMD_BATTERY)
}

fn request(cmd: u8) -> [u8; REPORT_LEN + 1] {
    let mut b = [0u8; REPORT_LEN + 1];
    b[1] = cmd;
    b
}

/// True if `report` answers `cmd`, either with data or as "unhandled".
pub fn is_reply_to(cmd: u8, report: &[u8]) -> bool {
    matches!(report.first(), Some(&t) if t == cmd || t == UNHANDLED)
}

/// True if the firmware answered "unhandled".
pub fn is_unhandled(report: &[u8]) -> bool {
    report.first() == Some(&UNHANDLED)
}

/// Parses the reply to `link_state_request`.
pub fn parse_link_state(d: &[u8]) -> Option<LinkState> {
    match d {
        [UNHANDLED, ..] => Some(LinkState::NotALink),
        [CMD_LINK_STATE, slots, ..] => {
            let connected = d[FIRST_SLOT..]
                .as_chunks::<SLOT_LEN>()
                .0
                .iter()
                .take(usize::from(*slots).min(MAX_SLOTS))
                .find_map(|s| {
                    let vid = u16::from_le_bytes([s[0], s[1]]);
                    let pid = u16::from_le_bytes([s[2], s[3]]);
                    (vid == VENDOR_ID && pid != 0 && s[4] == 1).then_some(pid)
                });
            Some(connected.map_or(LinkState::NoneConnected, LinkState::Connected))
        }
        _ => None,
    }
}

/// Parses the reply to `battery_request`. `None` for any other report, including "unhandled".
pub fn parse_battery(d: &[u8]) -> Option<Reading> {
    if d.len() < 5 || d[0] != CMD_BATTERY {
        return None;
    }
    Some(Reading {
        battery: battery_percent(d[1]),
        // 2 = full: on the cable, but no longer charging.
        charging: Some(d[4] == CHARGE_STATE_CHARGING),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(bytes: &[u8]) -> [u8; REPORT_LEN] {
        let mut r = [0u8; REPORT_LEN];
        r[..bytes.len()].copy_from_slice(bytes);
        r
    }

    // spec: KBD-008, POLL-009
    #[test]
    fn request_bytes() {
        let r = battery_request();
        assert_eq!(r.len(), 33);
        assert_eq!(&r[..2], &[0x00, 0xA4]);
        assert!(r[2..].iter().all(|&b| b == 0));
        assert_eq!(&link_state_request()[..2], &[0x00, 0xB2]);
    }

    // spec: KBD-002
    #[test]
    fn parses_captured_link_states() {
        // K2 Max on one Link, M7 mouse on the other (2026-12-07).
        let kb = report(&[0xb2, 0x01, 0x34, 0x34, 0x23, 0x0a, 0x01]);
        assert_eq!(parse_link_state(&kb), Some(LinkState::Connected(0x0A23)));
        let mouse = report(&[0xb2, 0x01, 0x34, 0x34, 0x44, 0xd0, 0x01]);
        assert_eq!(parse_link_state(&mouse), Some(LinkState::Connected(0xD044)));
    }

    // spec: KBD-002
    #[test]
    fn link_state_without_connected_device() {
        let off = report(&[0xb2, 0x01, 0x34, 0x34, 0x23, 0x0a, 0x00]);
        assert_eq!(parse_link_state(&off), Some(LinkState::NoneConnected));
        assert_eq!(parse_link_state(&report(&[0xb2, 0x00])), Some(LinkState::NoneConnected));
    }

    // spec: KBD-002
    #[test]
    fn link_state_picks_first_connected_slot() {
        let r = report(&[
            0xb2, 0x03, //
            0x34, 0x34, 0x23, 0x0a, 0x00, // not connected
            0x34, 0x12, 0x99, 0x09, 0x01, // other vendor
            0x34, 0x34, 0x60, 0x12, 0x01,
        ]);
        assert_eq!(parse_link_state(&r), Some(LinkState::Connected(0x1260)));
    }

    // spec: KBD-002
    #[test]
    fn link_state_ignores_slots_beyond_count_and_short_reports() {
        let r = report(&[0xb2, 0x01, 0, 0, 0, 0, 0, 0x34, 0x34, 0x23, 0x0a, 0x01]);
        assert_eq!(parse_link_state(&r), Some(LinkState::NoneConnected));
        // Slot count larger than the report: no panic.
        assert_eq!(
            parse_link_state(&[0xb2, 0x03, 0x34, 0x34, 0x23]),
            Some(LinkState::NoneConnected)
        );
        assert_eq!(parse_link_state(&[0xb2]), None);
        assert_eq!(parse_link_state(&[]), None);
    }

    // spec: KBD-001
    #[test]
    fn unhandled_means_not_a_link() {
        assert_eq!(parse_link_state(&report(&[0xff])), Some(LinkState::NotALink));
    }

    // spec: KBD-007
    #[test]
    fn parses_captured_battery_replies() {
        let link = parse_battery(&report(&[0xa4, 0x37, 0xb6, 0x0e, 0x00, 0x04])).unwrap();
        assert_eq!(link.battery, Some(55));
        assert_eq!(link.charging, Some(false));
        assert_eq!(link.product_id, None);

        let cable = parse_battery(&report(&[0xa4, 0x4c, 0x53, 0x0f, 0x01, 0x01])).unwrap();
        assert_eq!(cable.battery, Some(76));
        assert_eq!(cable.charging, Some(true));
    }

    // spec: KBD-007
    #[test]
    fn full_is_not_charging() {
        let r = parse_battery(&report(&[0xa4, 100, 0x68, 0x10, 0x02, 0x01])).unwrap();
        assert_eq!(r.charging, Some(false));
    }

    // spec: KBD-007
    #[test]
    fn rejects_unhandled_and_short_battery_replies() {
        assert_eq!(parse_battery(&report(&[0xff])), None);
        assert_eq!(parse_battery(&report(&[0xb2, 0x01])), None);
        assert_eq!(parse_battery(&[0xa4, 0x37, 0xb6, 0x0e]), None);
    }

    // spec: KBD-007, POLL-008
    #[test]
    fn invalid_battery_value_is_unknown() {
        let r = parse_battery(&report(&[0xa4, 0xff, 0, 0, 0, 0x04])).unwrap();
        assert_eq!(r.battery, None);
    }

    // spec: KBD-006
    #[test]
    fn reply_matching() {
        assert!(is_reply_to(0xA4, &[0xa4, 1]));
        assert!(is_reply_to(0xA4, &[0xff]));
        assert!(!is_reply_to(0xA4, &[0xb2, 1]));
        assert!(!is_reply_to(0xA4, &[]));
        assert!(is_unhandled(&[0xff, 0]));
        assert!(!is_unhandled(&[0xa4]));
    }
}
