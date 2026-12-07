//! Pure request builders and reply parsers, one module per protocol.
//! No I/O here: every offset is documented in docs/protocol.md.

pub mod bridge1k;
pub mod keyboard;
pub mod mouse4k;
pub mod mouse8k;

/// Keychron's USB vendor ID.
pub const VENDOR_ID: u16 = 0x3434;
