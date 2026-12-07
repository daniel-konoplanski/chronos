# Rust–C# interface

The C interface `keychron_core.dll` exports to the C# app. The rules for changing it are in [AGENTS.md → "Interface between Rust and C#"](../../../AGENTS.md). Code: `core/src/ffi.rs`, `app/Chronos.App/Native/`, `app/Chronos.App/BatteryMonitor.cs`.

### FFI-001: Version check before use
The app SHALL call `kc_abi_version()` before any other function and SHALL refuse to start, with a message naming both versions, if it doesn't return the version the app was built for (currently 3) or if its `KcDevice` mirror isn't 16 bytes.
Verified by: manual: run `Chronos.exe` next to a `keychron_core.dll` from an older build; it shows the version error and exits

### FFI-002: Stable struct layout
`KcDevice` SHALL be 16 bytes with 8-byte alignment, with the fields in the order documented in AGENTS.md, and the C# mirror SHALL match it field for field.
Verified by: test

### FFI-003: Device values
Each `KcDevice` SHALL carry the device's product ID, the product ID of the interface it's read through, the protocol (1 = 8K, 2 = 1K, 3 = 4K, 4 = keyboard), the battery level or 255 when unknown, charging and online as 0/1, and the Unix time of the last valid battery reading, or 0 if there's none.
Verified by: test

### FFI-004: Starting
`kc_start` SHALL start the monitor and return a handle, or null on failure. A poll interval of 0 SHALL mean the default (60 s).
Verified by: none

### FFI-005: Snapshot
`kc_snapshot` SHALL copy up to `capacity` devices into the caller's buffer and return the total number of listed devices, which can be more than `capacity`. The app SHALL then grow its buffer and ask again.
Verified by: none

### FFI-006: Invalid handles
`kc_snapshot` and `kc_interface_count` SHALL return -1 for a null handle (and `kc_snapshot` for a null buffer with a non-zero capacity). `kc_stop` SHALL do nothing for a null handle.
Verified by: test

### FFI-007: Stopping
`kc_stop` SHALL stop all of the monitor's threads and free the handle, within about one HID read timeout.
Verified by: manual: Exit from the tray menu; the process ends within about a second

### FFI-008: No panics across the boundary
Every exported function SHALL catch panics and report failure through its return value (null or -1), so a panic never reaches the C# app. Rust memory SHALL never be handed to C# to free, except the handle that `kc_stop` frees.
Verified by: manual: code review; each `kc_*` body is wrapped in `catch_unwind`, and the release profile keeps `panic = "unwind"`
