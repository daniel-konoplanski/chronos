# Polling and device status

How often the core asks each device for its battery level, and how the answers become a device's status. Code: `core/src/monitor.rs`, `core/src/session.rs`, `core/src/model.rs`.

### POLL-001: One worker per interface
The core SHALL read each interface on its own background thread. The thread SHALL poll the device as soon as it starts, then once per poll interval.
Verified by: manual: `cargo run --bin kc-probe -- --interval 10` with two receivers plugged in shows both being read

### POLL-002: Poll interval
The poll interval SHALL be 60 s by default. A shorter interval MAY be configured, but the core SHALL never poll an interface more often than every 5 s.
Verified by: none

#### Scenario: too short an interval
- WHEN the app asks for a poll interval of 1 s
- THEN the core polls every 5 s

### POLL-003: Reports the device sends on its own
Between polls, the core SHALL listen for status reports that 8K and 4K mice send on their own and apply them straight away. Unrequested input on 1K and keyboard interfaces SHALL be ignored.
Verified by: none

### POLL-004: Partial readings
A reading SHALL only change the fields it carries; all other fields of the device's status SHALL be kept.
Verified by: test

#### Scenario: offline report after a battery reading
- WHEN a mouse reported 31 %, and later a report says only that it's offline
- THEN its status is 31 %, offline, with the product ID it reported

### POLL-005: Fresh battery reading
A reading with a valid battery level SHALL mark the device online and record the current time as its last-seen time.
Verified by: test

### POLL-006: Offline keeps the last known level
When a device goes offline (it says so, or its worker ends), the core SHALL keep its last battery level and last-seen time and only set it offline.
Verified by: test

### POLL-007: Lost interfaces are reopened
A worker SHALL end on any HID error (for example when the receiver is unplugged) and mark its device offline. The core SHALL open the interface again on the next scan if it's still there. A device error SHALL never panic.
Verified by: manual: unplug a receiver while Chronos runs; the device shows offline. Plug it back in; it's read again

### POLL-008: Invalid battery values
A battery value above 100 (for example 255) SHALL be treated as "no valid reading", never shown as a percentage.
Verified by: test

### POLL-009: Read-only requests
The core SHALL only send the read-only "get" requests documented in [protocol.md](../../protocol.md). It SHALL never send a request that changes a device's settings.
Verified by: test
