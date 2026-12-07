# Chronos specification

This folder says **what Chronos does**, as numbered requirements that live in the repository next to the code ("spec as code"). Each requirement says how it's verified, and the tests that prove a requirement name its ID. `tools/check_spec.py` checks that the two stay in step.

The folders follow the repository's parts:

| Folder | Part | File | Prefix | Covers |
|---|---|---|---|---|
| `core/` | Rust backend (`core/`) | [device-discovery.md](core/device-discovery.md) | `DISC` | Finding Keychron receivers and devices, choosing a protocol, which devices are listed |
| | | [polling.md](core/polling.md) | `POLL` | Worker threads, poll timing, how readings update a device's status |
| | | [mouse-battery.md](core/mouse-battery.md) | `MOUSE` | Reading mice over the 1K (Keychron Link), 8K and 4K protocols |
| | | [keyboard-battery.md](core/keyboard-battery.md) | `KBD` | Reading keyboards (patched firmware) through the Link or on the cable |
| | | [ffi.md](core/ffi.md) | `FFI` | The `kc_*` interface between the Rust core and the C# app |
| `app/` | C# UI (`app/`) | [tray-app.md](app/tray-app.md) | `TRAY` | Tray icon, hover text, menu, start-up and logging |
| `installer/` | Installer (`installer/`) | [installer.md](installer/installer.md) | `INST` | The Windows installer |

A new area gets its own file with a new prefix, in the folder of the part it belongs to.

The spec describes behaviour. Byte layouts, offsets and how each protocol fact was confirmed stay in [../protocol.md](../protocol.md); requirements link to its sections instead of repeating them.

IDs are unique across the whole spec, not just within a folder.

## Format

```markdown
### KBD-003: Retry a lost battery request
The core SHALL send the battery request a second time when the first gets no reply within 1 s.
Verified by: test

#### Scenario: first request after idle is lost
- WHEN the keyboard behind the Link doesn't answer the first battery request
- THEN the core sends it again
- AND reports the level from the second reply
```

- **Heading:** `### <PREFIX>-<NNN>: <title>`. Three digits. One prefix per file.
- **Wording:** SHALL (must), SHOULD (expected, with known exceptions), MAY (allowed), as in RFC 2119.
- **`Verified by:`** on its own line, directly after the requirement text. One of:
  - `test`: at least one automated test is tagged with the ID (see below);
  - `manual: <how>`: checked by hand, for example on hardware or by running the installer. Say how;
  - `none`: not verified yet. This marks a known gap; the checker lists these.
- **Scenarios** are optional. Use `WHEN` / `THEN` / `AND` bullets with concrete values.

## IDs never change

- Never renumber or reuse an ID. New requirements get the next free number in their file.
- To drop a requirement, keep its heading as `### KBD-007: (removed) <old title>` with one line saying why, and remove its test tags.
- To change behaviour, edit the requirement text and keep its ID.

## Linking tests

Put a `// spec:` comment directly above the test that proves a requirement. Several IDs are separated by commas:

```rust
// spec: KBD-004
#[test]
fn stock_firmware_gives_no_reading() {
```

Only tag a test that really proves the requirement. A test that only parses a report doesn't prove a timing or threading rule.

## Checking

```powershell
python tools/check_spec.py        # or: uv run python tools/check_spec.py
```

It prints every requirement with its tests, and fails on duplicate or malformed IDs, a missing or invalid `Verified by:`, a tag naming an unknown or removed ID, a `test` requirement without a tagged test, and a tagged test on a requirement not marked `test`.

## Changing the spec

- A change in behaviour updates the spec **in the same commit** as the code, and the tests' tags with it.
- New behaviour gets a requirement before or with its code, not afterwards.
- Run the checker before committing.
