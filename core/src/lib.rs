//! Chronos core: reads the battery level of Keychron mice over USB HID.
//!
//! - [`protocol`]: pure request builders and reply parsers (documented in docs/protocol.md)
//! - [`session`]: I/O for one opened HID interface

pub mod model;
pub mod protocol;
pub mod session;

pub use model::{FirmwareVersion, MouseStatus, Protocol, Reading};
