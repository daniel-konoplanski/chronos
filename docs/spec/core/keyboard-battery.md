# Keyboard battery

How the core reads a keyboard's battery level on the raw-HID interface (usage page `0xFF60`), either through a Keychron Link or with the keyboard on its cable. Stock Keychron firmware has no battery command; this needs the patched firmware from [website/keyboard-firmware.md](../../../website/keyboard-firmware.md). Byte layouts: [protocol.md → "Keyboards"](../../protocol.md). Code: `core/src/protocol/keyboard.rs`, `core/src/session.rs`.

Confirmed on hardware with a K2 Max (`0x0A23`) through a Keychron Link `0xD030` and on its cable.

### KBD-001: Link or cable
Unless the interface is already known to be a keyboard on its cable, each poll SHALL start with the Link state request (`B2`), waiting up to 500 ms:
- "unhandled" reply: the interface is a keyboard on its cable. The core SHALL remember this and skip `B2` on later polls;
- no connected device: the core SHALL report the device offline and not ask for the battery;
- a connected device: the core SHALL ask for its battery and report it under the device's product ID;
- no reply: the core SHALL report nothing for this poll.
Verified by: test

#### Scenario: keyboard on its cable
- WHEN the interface answers `B2` with "unhandled" and `A4` with 76 %, charging
- THEN the core reports 76 %, charging, under the interface's own product ID
- AND on the next poll it sends only `A4`

### KBD-002: Which device behind the Link
From the Link state reply, the core SHALL take the first slot that is connected and has the Keychron vendor ID and a non-zero product ID. It SHALL look at no more slots than the reply says it has, and at most 3, and SHALL NOT fail on a reply that is shorter than its slot count.
Verified by: test

### KBD-003: Retry a lost battery request
The core SHALL send the battery request (`A4`) a second time when the first gets no reply within 1 s. After two attempts without a reply it SHALL report nothing for this poll.
Verified by: test

#### Scenario: first request after idle is lost
- WHEN the K2 Max behind the Link doesn't answer the first `A4`
- THEN the core sends `A4` again
- AND reports 55 %, not charging, online, product ID `0x0A23` from the second reply

### KBD-004: Stock firmware
When the keyboard answers `A4` with "unhandled" (stock firmware), the core SHALL NOT retry and SHALL report nothing, so the keyboard isn't listed.
Verified by: test

### KBD-005: Other devices behind the Link
When the device behind a Link doesn't answer `A4` at all (for example an M7 mouse on its own Link), the core SHALL report nothing for it on this interface.
Verified by: test

### KBD-006: Matching replies to requests
Before each request the core SHALL discard any queued input. While waiting, it SHALL accept only a reply to the command it sent, or "unhandled", and skip any other report.
Verified by: test

#### Scenario: late battery reply from the previous poll
- WHEN a battery reply is still queued when the next poll starts
- THEN the core discards it
- AND doesn't report it as the answer to the new request

### KBD-007: Battery reply parsing
The core SHALL read the battery level and charge state from the `A4` reply. Only the "charging" state SHALL count as charging; "full" (on the cable, no longer charging) SHALL NOT. A level above 100 SHALL be unknown. Replies that are too short, "unhandled" or for another command SHALL be rejected. The reading SHALL mark the device online.
Verified by: test

### KBD-008: Request format
Keyboard requests SHALL be 32-byte output reports with report ID 0 and the command in the first data byte; all other bytes are 0.
Verified by: test

### KBD-009: Reading runs high while charging
The battery level is the keyboard's own voltage-based estimate. Chronos SHALL show it as reported, without correcting it, so it reads high while charging.
Verified by: manual: compare the level on the cable and right after unplugging
