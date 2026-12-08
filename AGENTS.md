# AGENTS.md

Guidance for AI coding agents (and humans) working in this repository. See `README.md` for what the project is.

## Project summary

Chronos is a Windows tray app that shows the battery level of Keychron mice and keyboards connected over a 2.4 GHz receiver. It shows **one** tray icon (a keyboard and a mouse). Hovering over it shows the battery levels; right-clicking opens a menu. Target: Windows 10/11 x64 only.

## Architecture

```
chronos/
├─ core/     Rust crate `keychron_core` (cdylib): HID, Keychron protocol, device reader threads
├─ app/      C# .NET WinForms tray app: icons, drawing, hover text, menu, settings
├─ installer/ Inno Setup 6 script (chronos.iss) and build.ps1 (self-contained publish + ISCC)
├─ tools/    Python probe scripts for working out the protocol (hidapi); check_spec.py
├─ docs/     Developer docs, not published: protocol notes (docs/protocol.md) and behaviour spec (docs/spec/)
└─ website/  User docs, published to GitHub Pages (Jekyll): install, usage, devices, troubleshooting, keyboard firmware guide
```

### Split of responsibilities

- **Rust (`core/`)** owns everything to do with USB HID and the protocol:
  - finding devices (vendor ID `0x3434`, vendor-specific usage page)
  - sending requests and parsing replies
  - one reader thread per device
  - a cached `last known status` for each device
- **C# (`app/`)** owns everything the user sees: the `NotifyIcon`, hover text, context menu, settings, and starting with Windows. It has **no** HID or protocol code.

### Interface between Rust and C#: keep it small and poll-based

Defined in `core/src/ffi.rs` (ABI version 3):

```rust
#[repr(C)]
pub struct KcDevice {               // 16 bytes, align 8
    pub product_id: u16,            // the mouse or keyboard
    pub interface_product_id: u16,  // receiver (or the device on cable) it's reached through
    pub protocol: u8,               // 1 = 8K, 2 = 1K (Keychron Link), 3 = 4K (mice); 4 = keyboard
    pub battery: u8,                // 0–100, 255 = unknown
    pub charging: u8,               // 0/1
    pub online: u8,                 // 0/1 (0 = asleep/unreachable, battery is last known value)
    pub last_seen_unix: i64,        // last valid battery reading, 0 = never
}

kc_abi_version() -> u32                                             // check before anything else
kc_start(poll_interval_secs: u32) -> *mut KcMonitor                 // 0 = default 60 s; null on failure
kc_snapshot(monitor, out: *mut KcDevice, capacity: usize) -> isize  // devices that answered at least once; total count (may exceed capacity) or -1
kc_interface_count(monitor) -> isize                                // plugged-in receivers/wired devices, answered or not; -1 on error
kc_stop(monitor)                                                    // stop threads, free handle (≈1 s)
```

Rules for this interface:
- **No callbacks** from Rust into C#. C# polls `kc_snapshot` on a WinForms timer.
- **C# owns all buffers.** Rust never returns memory that C# has to free (except the opaque `KcMonitor` handle, which only `kc_stop` frees).
- Bump `KC_ABI_VERSION` whenever `KcDevice` or a signature changes.
- Keep `panic = "unwind"` in the release profile; `catch_unwind` doesn't work with `panic = "abort"`.
- Structs crossing the boundary must be **blittable**: `#[repr(C)]` with fixed-size fields only. No strings, `Vec`s or `bool` (use `u8`). C# derives display names from `product_id`, and mouse vs keyboard from `protocol`.
- **Every exported function wraps its body in `std::panic::catch_unwind`.** A panic must never cross into C#. Report failure with a return code.
- Keep the C# `[StructLayout(LayoutKind.Sequential)]` mirror and the `[LibraryImport]` declarations in a single file, and update them in the same commit as any change to the Rust side.
- Build for x64 only on both sides (`x86_64-pc-windows-msvc`, `<PlatformTarget>x64</PlatformTarget>`).

## Build and run

```powershell
cd core
cargo test                               # unit tests (no hardware needed)
cargo clippy --all-targets               # must be warning-free
cargo build --release                    # target/release/keychron_core.dll
cargo run --bin kc-probe -- --list       # list Keychron mouse and keyboard interfaces
cargo run --bin kc-probe -- --once -vv   # query each interface once, show raw reports
cargo run --bin kc-probe -- --interval 10  # run the monitor, print changes
```

```powershell
dotnet build app\Chronos.App -c Release   # runs `cargo build --release` first, copies keychron_core.dll
app\Chronos.App\bin\Release\net10.0-windows\Chronos.exe
dotnet build app\Chronos.App -p:SkipRustBuild=true   # reuse the existing DLL
uv run --with hidapi python tools/probe_keyboard.py   # raw B2/A4 replies from every 0xFF60 interface
python tools/check_spec.py                # spec requirements vs. tagged tests; must pass
installer\build.ps1                       # installer\Output\Chronos-<version>-setup.exe (needs Inno Setup 6)
cd website; bundle exec jekyll serve      # preview the website at http://localhost:4000/chronos/ (needs Ruby)
```

The installer installs to Program Files (admin, folder can be changed) and offers "Start with Windows" for all users as an HKLM `Run` value. Never change its `AppId`; bump `<Version>` in the csproj for a release.

The C# project treats warnings as errors.

### App layout (`app/Chronos.App/`)

| File | Role |
|---|---|
| `Program.cs` | Entry point: single instance (mutex `Local\Chronos.Tray`), global exception logging, startup error message box. |
| `TrayApp.cs` | `ApplicationContext` with the `NotifyIcon`, right-click menu (Exit) and a 2 s refresh timer. |
| `TrayText.cs` | Builds the hover text (max 63 characters). |
| `BatteryMonitor.cs` | Wraps the native monitor and turns `KcDevice` into `DeviceStatus` (with `DeviceKind` from the protocol). |
| `Native/KeychronCore.cs` | `KcDevice` mirror and `[LibraryImport]` declarations: the only file that knows about the DLL. |
| `Native/MonitorHandle.cs` | `SafeHandle` that calls `kc_stop`. |
| `Log.cs` | File log in `%LOCALAPPDATA%\Chronos\chronos.log` (rolls over at 1 MB). |
| `assets/chronos.ico` | Tray and program icon (16, 20, 24, 32, 48 and 256 px). Not generated by any script: replace the file to change it. |

### Core layout (`core/src/`)

| File | Role |
|---|---|
| `protocol/{mouse8k,bridge1k,mouse4k,keyboard}.rs` | Pure request builders and parsers, with unit tests. No I/O. |
| `model.rs` | `Protocol`, `Reading`, `DeviceStatus`. A protocol is chosen by HID usage page, never by a model list. |
| `session.rs` | I/O for one opened interface (`poll`, `listen`). |
| `monitor.rs` | Supervisor thread (rescans every 5 s) plus one worker thread per interface. Workers end on HID errors and get reopened; nothing panics on device errors. |
| `ffi.rs` | The `kc_*` C interface. |
| `bin/kc-probe.rs` | Command-line test tool. |

## Specification

`docs/spec/` holds the behaviour spec: numbered requirements (`KBD-003`, `TRAY-005`, …) with WHEN/THEN scenarios, one file per area, grouped like the repository: `core/` (Rust backend, including the FFI), `app/` (C# UI) and `installer/`. Its README defines the format.

- A change in behaviour updates the matching requirement **in the same commit** as the code. New behaviour gets a new requirement. Never renumber or reuse an ID.
- Tag each test that proves a requirement with `// spec: <ID>[, <ID>]` on the line above `#[test]`. Only tag tests that really prove it.
- When a test is added for a requirement marked `Verified by: none` or `manual`, change it to `test`.
- Byte layouts stay in `docs/protocol.md`; the spec links to them.
- `python tools/check_spec.py` must pass before committing.

## Website

`website/` is the GitHub Pages site for users, deployed by `.github/workflows/pages.yml` on every push to `main` that changes it. `docs/` is for contributors and isn't published.

- Write for people who use Chronos, not for people who build it: no requirement IDs, byte layouts or code paths. Link to `docs/` on GitHub when a page needs them.
- When a change alters what users see (hover text, installer options, supported devices), update the matching page in `website/` in the same commit as the spec.
- Sidebar order lives in `website/_data/nav.yml`. A new page needs an entry there.

## Protocol knowledge

Write down **all** protocol findings in `docs/protocol.md`: request bytes, reply offsets, which device/firmware they apply to, and how each was confirmed. Never guess byte offsets in code. Every offset used in `core/` must be listed there.

Current status (details and confirmation level for each fact are in `docs/protocol.md`):

| Interface (usage page) | Protocol | Status |
|---|---|---|
| `0x008C` Keychron Link | 1K, feature reports | Implemented, **confirmed on hardware** (Link `0xD030` + mouse `0xD044`) |
| `0xFFC1` Ultra-Link 8K / 8K mice | 8K | Implemented from the Launcher code, not yet tested by us |
| `0xFF0A` 4K / 8K-Nordic | 4K | Implemented from the Launcher code, not yet tested by us |
| `0xFF60` keyboards | Raw HID `B2` + `A4` | Implemented, **confirmed on hardware** (K2 Max `0x0A23` via Link `0xD030` and on cable). Needs **patched keyboard firmware** (`website/keyboard-firmware.md`) |
| `0xFF60` trackballs (`v1`) | VIA | Not implemented (needs a product ID list, see docs) |

Don't implement anything for trackballs until it's written down in `docs/protocol.md`. Never send commands other than the documented read-only "get" requests.

## Rules

- **Licensing:** [keychron-tray-rs](https://gitlab.com/popsulfr/keychron-tray-rs) is GPL-3.0. Use it only as a *reference for the protocol*. **Do not copy its code** into this repo.
- Don't hold a device open in a way that blocks Keychron Launcher. Open HID devices in shared mode.
- Poll every 60 seconds by default (the core never polls faster than every 5 s). Rely on the status reports devices send on their own for faster updates.
- The tray icon is a static multi-size `.ico` loaded at `SystemInformation.SmallIconSize`. If icons are ever drawn at runtime, release every GDI handle (`Icon.FromHandle(bitmap.GetHicon())` needs `DestroyIcon`) and redraw when the display scaling changes. The app runs for days.
- No `println!` or `Console.WriteLine` for diagnostics. The app has no console; log to a file in `%LOCALAPPDATA%\Chronos\`.
- Keep the Rust core free of UI code and the C# app free of HID/protocol code.

## Code comments

Write comments only when the code can't say it itself. Prefer clear names and small functions over explanations.

### When to comment

- **Do** comment:
  - **why** something is done, when it isn't obvious (a workaround, a protocol quirk, a non-obvious trade-off);
  - constraints a reader could break by accident ("must stay `panic = "unwind"`");
  - every `unsafe` block, with a `// SAFETY:` line explaining why it's sound.
- **Don't** comment:
  - what the code does when the code already says it (`// increment counter`);
  - history or authorship. That's what git is for;
  - commented-out code. Delete it.
- **Protocol bytes:** don't repeat byte layouts in comments. Name the constants well and point to the section in `docs/protocol.md` once, in the module doc comment.
- **TODOs** must say what's missing and why: `// TODO: handle E4 04 status once its meaning is confirmed`. No bare `// TODO`.

### Function and type descriptions

Document **public** items only: functions, types, constants and modules that are used outside their file. Private helpers get a doc comment only if their behaviour isn't obvious from the name and signature.

**Rust** (`///` doc comments, standard rustdoc sections):

```rust
/// Asks the device for its current status and returns the readings it sent back.
///
/// An empty result means the device didn't answer, for example because the mouse is asleep.
///
/// # Errors
/// Returns the HID error if the device was unplugged or the write failed.
pub fn poll(&mut self) -> HidResult<Vec<Reading>> {
```

- The first line is **one sentence** in the third person ("Returns…", "Asks…"), ending with a period.
- Add a second paragraph only for things the caller must know: special return values, units, side effects.
- Use the sections `# Errors`, `# Panics` and `# Safety` (required for every `unsafe fn`) when they apply. Leave out any that don't.
- Don't restate parameter types or names already in the signature.
- Module docs (`//!`) are one or two lines saying what the module is for.

**C#** (XML doc comments):

```csharp
/// <summary>Draws the battery percentage onto a tray icon of the given size.</summary>
/// <param name="percent">Battery level 0–100, or <c>null</c> when unknown.</param>
/// <returns>A new icon. The caller must dispose it.</returns>
public static Icon DrawBatteryIcon(int? percent, Size size)
```

- `<summary>` is one sentence, following the same style as Rust.
- Add `<param>` and `<returns>` only when they add something beyond the name and type, such as units, allowed values or ownership.
- Add `<remarks>` only for things the caller must know.

## Commit messages

Every commit message uses this format:

```
[tag] title

description
```

- **tag**: one of the tags below, in square brackets, lowercase.
- **title**: short summary in the imperative mood ("Add", "Fix", not "Added"), at most 72 characters, no trailing period.
- **blank line** between the title and the description.
- **description**: what changed and **why**, wrapped at 72 characters. You may leave it out only for trivial changes (typos, formatting).
- One logical change per commit. Changes to the Rust–C# interface update both sides in the same commit.

### Tags

| Tag | Use for |
|---|---|
| `[feat]` | New functionality |
| `[fix]` | Bug fixes |
| `[refactor]` | Code changes that don't change behaviour |
| `[protocol]` | Protocol findings, `docs/protocol.md`, probe scripts in `tools/` |
| `[ffi]` | Changes to the Rust–C# interface |
| `[ui]` | Tray icons, drawing, menus, settings (C# side) |
| `[build]` | Cargo/.csproj/build scripts, dependencies |
| `[ci]` | CI configuration |
| `[test]` | Adding or fixing tests |
| `[docs]` | README, AGENTS.md, other documentation |
| `[chore]` | Anything else (cleanup, tooling config) |

### Example

```
[protocol] Document Ultra-Link 8K battery reply offsets

Record request bytes for the info (0xB5) and full-status (0xB3 0x06)
requests and the battery/charging offsets for reply types 0x06, 0xE2
and 0x01/0x41. Confirmed with tools/probe_mouse.py on an M6 8K, while
charging and while running on battery.
```
