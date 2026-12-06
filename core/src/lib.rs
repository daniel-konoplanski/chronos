//! Chronos core: reads the battery level of Keychron mice over USB HID.
//!
//! - [`protocol`]: pure request builders and reply parsers (documented in docs/protocol.md)

pub mod model;
pub mod protocol;

pub use model::{FirmwareVersion, MouseStatus, Protocol, Reading};
