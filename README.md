<p align="center">
  <img src="docs/images/logo.png" alt="Chronos logo: an hourglass on a keycap" width="128" height="128">
</p>

<h1 align="center">Chronos</h1>

<!-- One sentence: what Chronos is. -->
<p align="center">
  A small Windows tray app that shows the battery level of Keychron mice and keyboards connected over 2.4 GHz.
</p>

> **Status:** <!-- planning | in development | usable --> planning

<!-- Screenshot of the tray icons and hover text goes here. -->
<!-- ![Tray icons](docs/images/tray.png) -->

## Why

<!-- The problem this solves. -->
TODO

## Features

<!-- What the app does, one bullet each. -->
- TODO

## Supported devices

| Device | Connection | Product ID | Status |
|---|---|---|---|
| Keychron M7 (mouse) | Keychron Link `0xD030` | `0xD044` | Works |
| Keychron K2 Max (keyboard) | Keychron Link `0xD030`, or USB cable | `0x0A23` | Works with **patched firmware** (see below) |

Other mice on the Keychron Link, Ultra-Link 8K and 4K receivers should work too, but haven't been tested yet.

### Keyboards need patched firmware

Stock Keychron keyboard firmware doesn't report its battery over the 2.4 GHz Link, so Chronos can't read it. A small QMK patch adds a battery command. [docs/k2_max_firmware.md](docs/k2_max_firmware.md) shows how to build and flash it for the K2 Max. Other Keychron QMK keyboards work the same way, with their own build target.

> **A firmware update from Keychron Launcher removes the patch.** Rebuild and flash again afterwards.

Without the patch, Chronos doesn't list the keyboard.

The keyboard estimates its battery level from the voltage, so the reading runs high while charging.

## How it works

<!-- Short overview: Rust core (HID + protocol) + C# WinForms tray app. -->
TODO

| Part | Language | Role |
|---|---|---|
| `core/` | Rust | TODO |
| `app/` | C# (.NET, WinForms) | TODO |

## Installation

<!-- Where to download it and what's needed (e.g. .NET Desktop Runtime). -->
TODO

## Usage

1. Start `Chronos.exe`. A keyboard-and-mouse icon appears in the notification area at the bottom right of the taskbar. Starting it again does nothing; only one copy runs.
2. **Hover** over the icon to see the battery level:
   ```
   Chronos
   Keyboard: 52%
   Mouse: 26%
   ```
   It can also say:
   - `(charging)`
   - `(offline, 14:05)`: the last known value and when it was read
   - `Devices: waiting…`: a receiver is plugged in but no device has answered yet, for example because it's asleep
   - `Devices: not found`: no Keychron receiver is plugged in

   The level is read from each device every 60 s. If both lines are long, the `Chronos` title is left out, because Windows limits the text to 63 characters.
3. **Right-click → Exit** to close it.

> **Windows 11:** new tray icons start hidden behind the ^ arrow. Drag the icon onto the taskbar, or turn it on under *Settings → Personalization → Taskbar → Other system tray icons*.

If Chronos can't start, it shows a message. Details are logged to `%LOCALAPPDATA%\Chronos\chronos.log`.

## Building from source

Requirements:
- Windows 10/11 x64
- [Rust](https://rustup.rs) (MSVC toolchain) and the Visual Studio C++ Build Tools
- [.NET 10 SDK](https://dotnet.microsoft.com/download)

```powershell
dotnet build app\Chronos.App -c Release   # also builds the Rust core and copies keychron_core.dll
app\Chronos.App\bin\Release\net10.0-windows\Chronos.exe
```

Rust core only (tests and the `kc-probe` command-line tool):

```powershell
cd core
cargo test
cargo run --bin kc-probe -- --once
```

## Project structure

```
chronos/
├─ core/    TODO
├─ app/     TODO
├─ tools/   TODO
└─ docs/    TODO
```

## Contributing

See [AGENTS.md](AGENTS.md) for project rules and the commit message format.

## Credits

<!-- Projects and sources that helped, e.g. protocol references. -->
- [keychron-tray-rs](https://gitlab.com/popsulfr/keychron-tray-rs): mouse protocol reference
- BatteryHub (Wireless-Device-Battery-Monitor): the keyboard battery firmware patch and protocol reference

## License

TODO
