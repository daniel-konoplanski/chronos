//! Chronos core: reads the battery level of Keychron mice and keyboards over USB HID.
//!
//! - [`protocol`]: pure request builders and reply parsers (documented in docs/protocol.md)
//! - [`session`]: I/O for one opened HID interface
//! - [`monitor`]: background threads that find interfaces and keep the latest status
//! - `ffi`: the C interface used by the C# app (`kc_*` functions)

pub mod ffi;
pub mod model;
pub mod monitor;
pub mod protocol;
pub mod session;

pub use model::{DeviceStatus, FirmwareVersion, Protocol, Reading};
pub use monitor::{Config, InterfaceInfo, Monitor, list_interfaces};
