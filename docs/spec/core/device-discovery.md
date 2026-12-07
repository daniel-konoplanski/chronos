# Device discovery

How the Rust core finds Keychron receivers and devices, decides which protocol each one speaks, and which devices it reports. Code: `core/src/monitor.rs`, `core/src/model.rs`.

An **interface** is one HID interface Chronos talks to: a receiver (Keychron Link, Ultra-Link) or a mouse or keyboard on its cable. A **device** is the mouse or keyboard whose battery is read, possibly through a receiver.

### DISC-001: Keychron devices only
The core SHALL only open HID interfaces with the Keychron vendor ID `0x3434`.
Verified by: manual: `cargo run --bin kc-probe -- --list` lists only `3434:` interfaces

### DISC-002: Protocol chosen by usage page
The core SHALL choose an interface's protocol from its HID usage page and usage alone, never from a list of product IDs, and SHALL ignore interfaces with any other usage page:

| Usage page | Usage | Protocol |
|---|---|---|
| `0xFFC1` | `0x01` | 8K (Ultra-Link 8K, 8K mice on cable) |
| `0x008C` | `0x01` | 1K (Keychron Link) |
| `0xFF0A` | `0x01` | 4K / 8K-Nordic |
| `0xFF60` | `0x61` | Keyboard (raw HID), on a Keychron Link or on the cable |

See [protocol.md → "How the Launcher chooses a mouse protocol"](../../protocol.md).
Verified by: none

### DISC-003: Receivers plugged in later
The core SHALL look for new interfaces every 5 s and start reading each new one, so receivers and cables plugged in after start-up are picked up without restarting Chronos.
Verified by: manual: start Chronos with no receiver, plug one in; the device appears after the next scan and its first answer

#### Scenario: receiver plugged in while running
- WHEN a Keychron Link is plugged in 30 s after Chronos started
- THEN within about 5 s the core opens it and asks for the battery level

### DISC-004: Unplugged interfaces are forgotten
The core SHALL forget an interface once it no longer shows up in a scan and its worker has ended. While its worker still runs, the interface SHALL be kept even if one scan misses it.
Verified by: none

### DISC-005: Keychron Launcher keeps working
The core SHALL open interfaces in shared mode, so Keychron Launcher can use the same receiver while Chronos runs.
Verified by: manual: with Chronos running, open Keychron Launcher in the browser; it still finds and reads the mouse

### DISC-006: One entry per device
When the same device is seen through several interfaces (for example on its cable and through its receiver), the core SHALL report it once: the online entry wins over an offline one, then the one with the newest battery reading.
Verified by: none

### DISC-007: Only identified devices are listed
The core SHALL list a device only once it has reported a battery level or its own product ID. Interfaces whose device never answered (a receiver with nothing paired, a keyboard with stock firmware) SHALL NOT be listed as devices.
Verified by: test

### DISC-008: Interface count
The core SHALL report how many interfaces are plugged in and open, including those whose device hasn't answered yet, so the app can tell "no receiver" apart from "waiting for the device".
Verified by: none

#### Scenario: receiver with an unpaired mouse
- WHEN a Keychron Link is plugged in but its mouse never answers
- THEN the device list is empty
- AND the interface count is 1
