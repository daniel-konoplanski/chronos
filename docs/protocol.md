# Keychron HID protocol notes

Everything Chronos knows about the Keychron HID protocol. **Every byte offset used in `core/` must be documented here first** (see `AGENTS.md`).

Each fact is marked:
- ✅ **Launcher**: read directly from the Keychron Launcher JavaScript.
- 🔬 **Hardware**: checked on a real device (which device is noted).
- ❓ **Unverified**: an assumption that still needs checking.

Sources:
- Keychron Launcher bundle `https://launcher.keychron.com/main.feac53d244a9d2a4.js` (checked 2026-12-06).
- [keychron-tray-rs](https://gitlab.com/popsulfr/keychron-tray-rs) (GPL-3.0): used as a reference only, no code copied.

## Conventions

- Vendor ID: `0x3434`.
- `id` = HID report ID. Interfaces that use report IDs return it as the first byte of every read through `hidapi`. Interfaces without report IDs return the payload directly; writes then need a leading `0x00`.
- `d[n]` = byte `n` of the report **after** removing the report ID. `d[0]` is usually the reply type.
- Multi-byte values are little-endian unless noted.
- On Windows, `hidapi` pads output and feature reports to the interface's maximum report length.
- Battery values above 100 mean "no valid reading". Chronos treats them as unknown.

## How the Launcher chooses a mouse protocol ✅

The Launcher looks at which HID collections a device exposes (`createByMouse`, `detectProtocol`):

| Launcher name | Usage page | Usage | Protocol | Typical hardware |
|---|---|---|---|---|
| `mouse` | `0xFFC1` | `0x01` | `"8k"` | Ultra-Link 8K receiver, 8K mice on cable |
| `bridge` | `0x008C` | `0x01` | `"1k"` | Keychron Link receiver (1K) |
| `mouse_4k` | `0xFF0A` | `0x01` | `"4k"` or `"8k_nordic"` | 4K receivers and mice (Nordic chips) |
| `keyboard` | `0xFF60` | `0x61` | VIA raw HID | Keyboards; trackballs use protocol `"v1"` here |

Priority when a device exposes several: `mouse` → `bridge` → `mouse_4k`.

Chronos selects the protocol the same way, **by interface, not by a list of models**, so new mice that use one of these interfaces work without changes. Trackballs (`v1`, on the keyboard interface) aren't supported yet: see [Trackballs](#trackballs-v1-not-supported-yet).

---

## 1K protocol: Keychron Link (usage page `0x8C`) 🔬

Confirmed on hardware: Keychron Link `0xD030` with mouse `0xD044`. The value read (31 %) matches what Keychron Launcher showed.

### Report descriptor 🔬

| Report ID | Kind | Data bytes | Use |
|---|---|---|---|
| `0xB1` | Input | 32 | — |
| `0x54` | Input | 20 | Command status (`E4 xx`) |
| `0xB2` | Output | 32 | — |
| `0x51` | Feature | 20 | Short commands (info) |
| `0x52` | Feature | 64 | Long commands |
| `0x53` | Feature | 999 | Firmware update |

### Transport ✅🔬

Commands are **feature reports** (the Launcher's "1k receiver" transceiver):
1. `send_feature_report([0x51, cmd, …])`, padded to 20 data bytes.
2. Wait for input report `0x54` `[0xE4, status]`:
   - `0x00`: received, busy. 🔬 Arrives first, about 7–50 ms after sending.
   - `0x01`: ready, read the reply. 🔬 Arrives about 2–8 ms after `0x00`.
   - `0x04`: 🔬 seen on a Link with no reachable mouse. ❓ Meaning assumed to be "no device".

   The Launcher gives up 500 ms after a `0x00` with no `0x01`. That's too short after idle; see [Wake-up delay](#wake-up-delay-).
3. `get_feature_report(0x51)` (21 bytes including the ID). The reply starts with `0x51`.

🔬 Without step 2, `get_feature_report` returns the **previous** reply again, so the ready status must be awaited.

### Wake-up delay 🔬

The **first request after an idle period** is slow. On a Keychron Link `0xD030` with mouse `0xD044` (2026-12-06):

| Request | Time until `E4 01` |
|---|---|
| First after about 1 minute idle | 1354 ms, 1414 ms |
| Follow-ups 2 s apart | 14–98 ms |

Both the `E4 00` and the `E4 01` acks arrive late, so the receiver or mouse is waking up before it even acknowledges. ❓ Why exactly (receiver or mouse power saving) isn't known.

The Launcher's 500 ms limit therefore fails for a once-a-minute poll. Chronos waits **3 s** and retries once. Before every request it discards leftover acks, so a late ack from a timed-out request isn't mistaken for the new answer.

### Info / status: `0x51 [0x06]` ✅🔬

Request: `51 06 00 … 00` (21 bytes).

Reply (`d` = bytes after `0x51`):

| Field | Bytes | Example 🔬 |
|---|---|---|
| Type | `d[0]` = `0x06` | `06` |
| Protocol version | `d[2] << 8 \| d[1]` | 1 |
| Mouse vendor ID | `d[4] << 8 \| d[3]` | `0x3434` |
| **Mouse product ID** | `d[6] << 8 \| d[5]` | `0xD044` |
| Firmware | `d[8]` . `d[7] >> 4` . `d[7] & 0x0F` | 0.1.0 |
| Work mode | `d[9] & 0x07` | 1 (2.4 GHz) |
| **Battery %** | `d[10]` | 31 🔬 matches Launcher |
| **Charge state** | `d[11] & 0x03` | 0 (not charging) |

❓ Charge state values other than 0 haven't been seen yet. Chronos treats `1` and `2` as charging and `0` and `3` as not charging, following the 4K protocol, where the Launcher maps `3` to `0`.

❓ What the reply looks like when the mouse is switched off or asleep.

---

## 8K protocol (usage page `0xFFC1`) ✅

Not yet confirmed on hardware by Chronos. keychron-tray-rs reports it working with the Ultra-Link 8K and the M6 8K.

Uses report IDs. Writes are output reports.

### Requests ✅

| Purpose | Write | Reply type |
|---|---|---|
| Device info | `B5 02 <target> 00…` (20 data bytes) | `0x02` |
| Full status | `B3 06 00…` (63 data bytes) | `0x06` |

❓ `target`: the Launcher sends `0` by default. keychron-tray-rs sends `1` and was tested with the Ultra-Link 8K. Chronos sends `1`.

### Reply `0x02`: device info ✅

| Field | Bytes |
|---|---|
| Product ID | `d[6] << 8 \| d[5]` |
| Firmware | `d[8]` . `d[7] >> 4` . `d[7] & 0x0F` |
| Work mode | `d[9] & 0x07` |

### Reply `0x06`: full status ✅

| Field | Bytes |
|---|---|
| **Battery %** | `d[19] & 0x7F` |
| **Charging** | `d[19] >> 7` |

### Reply `0xE2`: base status, sent by the device on its own ✅

| Field | Bytes |
|---|---|
| **Connected** | `d[2] == 1` |
| **Charging** | `d[3] != 0` |
| **Battery %** | `d[4]` |

### Reply `0x01` / `0x41`, when `d[2]` ∈ {`0x8C`, `0x8E`} and `d[3] == 1` ✅

| Field | Bytes |
|---|---|
| **Charging** | `d[5] != 0` |
| **Battery %** | `d[6]` |

---

## 4K / 8K-Nordic protocol (usage page `0xFF0A`) ✅

Not yet confirmed on hardware. ❓ Chronos assumes this interface has **no report IDs**: the Launcher writes report ID 0, and its parsers read the type from the first data byte.

### Status request ("getPower") ✅

64 data bytes, written as report ID `0x00`:

| Byte | Value |
|---|---|
| `p[0]` | `0x01`, or `0x41` when the mouse is connected through a receiver (work mode 1) |
| `p[2]` | `0x81` |
| `p[3]` | `0x01` |
| `p[63]` | checksum = `0xA1 − (sum(p[0..63]) & 0xFF)` (wrapping) |

❓ Chronos doesn't know the work mode up front. It sends `0x01` first, and `0x41` if there's no reply within 500 ms, then remembers whichever worked.

### Reply type `0x01` / `0x41` with `d[3] == 1` ✅

| Field | Bytes |
|---|---|
| Connection state | `d[4]` (❓ meaning) |
| Vendor ID (8K-Nordic only) | `d[7] << 8 \| d[6]`. It's `0x3434` or `0x362D` when the device uses the 8K-Nordic variant. |
| Product ID (8K-Nordic only) | `d[9] << 8 \| d[8]` |
| **Charge state** | `d[10]`. The Launcher maps `3` to `0`. Non-zero means charging. |
| **Battery %** | `d[11]` |

Pushed status reports with `d[2]` ∈ {`0x8C`, `0x8E`} and `d[3] == 1` use the same layout as in the 8K protocol: charging `d[5]`, battery `d[6]`.

---

## Trackballs (`v1`, not supported yet) ✅

Trackballs (for example the Nape series) use the VIA interface (`0xFF60`/`0x61`) that keyboards also use. Battery request, 32 bytes as report ID 0: `[0xA7, 0x31]` (`KC_USER_CMD_NAPE_GET_BAT_REPORT`). The reply has `d[0] = 0xA7`, `d[1] = 0x31`, battery `d[2]`, status `d[3]`.

Chronos does **not** send this yet. `0xA7` is a general Keychron command group on keyboards too, so it must only go to devices known to be trackballs. That needs a product ID list.

---

## Keyboards over the Keychron Link (usage page `0xFF60`) 🔬

Only what's needed to see whether a keyboard is connected. Keyboard battery is still unknown.

| Command (32 bytes, report ID 0) | Reply | Example 🔬 |
|---|---|---|
| `0xB1` `FR_GET_PROTOCOL_VERSION` | `b1 01 00 …` | Protocol 1 |
| `0xB2` `FR_GET_STATE` | `b2 01 <vid lo> <vid hi> <pid lo> <pid hi> <connected>` | `3434`, `0A23`, connected = 1 |
| `0xB3` `FR_GET_FW_VERSION` | ASCII string | `"d.3.0 Jun  7 2024 12:32:18"` |

The standard VIA command `0x01` (`GET_PROTOCOL_VERSION`) got no reply through the Link. 🔬

## Open questions ❓

1. 1K: the reply and ready status when the mouse is switched off or asleep, and the charge-state value while charging.
2. 8K: whether the mouse sends battery changes on its own, and what the info `target` byte selects.
3. 4K / 8K-Nordic: whether the interface really has no report IDs, and which `0x01`/`0x41` variant a receiver needs.
4. Keyboard battery over the Link.
