# Mouse battery

How the core reads a mouse's battery level over the three mouse protocols. Byte layouts: [protocol.md](../../protocol.md) → "1K protocol", "8K protocol", "4K / 8K-Nordic protocol". Code: `core/src/protocol/{bridge1k,mouse8k,mouse4k}.rs`, `core/src/session.rs`.

Only the 1K protocol is confirmed on hardware (Keychron Link `0xD030` with an M7 mouse `0xD044`). The 8K and 4K requirements follow Keychron Launcher's code and haven't been tested on a device yet.

## 1K: Keychron Link

### MOUSE-001: No stale answers
Before each 1K request, the core SHALL discard any input still queued from an earlier request, so a late answer to an old request is never taken as the answer to the new one.
Verified by: test

### MOUSE-002: Wait for the Link
After sending the info request, the core SHALL wait up to 3 s for the Link's answer, skipping "busy" answers. On "ready" it SHALL read the reply and report the mouse's battery level, charging state, product ID and firmware version, and mark it online. (The first request after idle takes about 1.4 s: [protocol.md → "Wake-up delay"](../../protocol.md).)
Verified by: test

#### Scenario: Link wakes up slowly
- WHEN the Link answers "busy" and then "ready"
- THEN the core reads the reply once
- AND reports the battery level from it (24 % in the captured reply)

### MOUSE-003: One retry
If no "ready" or other final answer arrives within 3 s, the core SHALL send the request once more. After two attempts without an answer it SHALL report nothing for this poll.
Verified by: test

### MOUSE-004: No reachable mouse
If the Link answers with any status other than "busy" or "ready", the core SHALL report the mouse offline without a battery level.
Verified by: test

### MOUSE-005: 1K reply parsing
The core SHALL only accept an info reply with the right report ID, command and length, and SHALL treat charge states 1 and 2 as charging and 0 and 3 as not charging (the mapping is not yet confirmed on hardware).
Verified by: test

## 8K: Ultra-Link 8K and 8K mice on cable

### MOUSE-006: 8K requests
On the first poll of an interface the core SHALL send the device-info request once. On every poll it SHALL send the full-status request and read reports for up to 1 s, stopping early once one carries a battery level or says the mouse is offline.
Verified by: none

### MOUSE-007: 8K reply parsing
The core SHALL read the product ID and firmware from the info reply, battery and charging from the full-status reply, and online, battery and charging from the base status report and the `0x01`/`0x41` status report. The battery level in a base report SHALL be ignored while it says the mouse is disconnected. Short or unknown reports SHALL be ignored.
Verified by: test

## 4K and 8K-Nordic

### MOUSE-008: 4K work mode
Until it knows which one the device answers, the core SHALL send the status request with the wired work-mode byte and then the wireless one, waiting up to 500 ms each. It SHALL remember the one that got a status reply and use only that one, with a 1 s timeout, from then on.
Verified by: none

### MOUSE-009: 4K reply parsing
The core SHALL read battery and charging from the status reply, and the product ID only when the reply carries vendor ID `0x3434` or `0x362D` (the 8K-Nordic layout). Charge state 3 SHALL count as not charging. Status reports the device pushes on its own SHALL be read with the 8K layout. Other reports SHALL be ignored.
Verified by: test
