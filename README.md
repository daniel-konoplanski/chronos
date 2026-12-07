<p align="center">
  <img src="docs/images/logo.png" alt="Chronos logo: an hourglass on a keycap" width="128" height="128">
</p>

<h1 align="center">Chronos</h1>

<p align="center">
  A small Windows tray app that shows the battery level of Keychron mice and keyboards connected over 2.4 GHz.
</p>

> **Status:** in development. Works with the devices under [Supported devices](#supported-devices).

<!-- Screenshot of the tray icons and hover text goes here. -->
<!-- ![Tray icons](docs/images/tray.png) -->

## Why

Windows shows the battery level of Bluetooth devices, but not of mice and keyboards connected through a 2.4 GHz receiver. Keychron Launcher can show a mouse's battery, but it's a web page you have to open first, and it doesn't show keyboard battery at all. Chronos keeps both levels one hover away in the taskbar.

## Features

- One tray icon. Hovering shows the battery level of each Keychron mouse and keyboard.
- Shows when a device is charging, and the last known level and time when it's asleep or switched off.
- Works through the Keychron Link receiver and over the USB cable.
- Picks up receivers plugged in later on its own.
- Reads each device once a minute. Doesn't block Keychron Launcher, which can stay open at the same time.
- Only sends read-only requests. It never changes a device's settings.
- Logs to `%LOCALAPPDATA%\Chronos\chronos.log`.

## Supported devices

| Device | Connection | Product ID | Status |
|---|---|---|---|
| Keychron M7 (mouse) | Keychron Link `0xD030` | `0xD044` | Works |
| Keychron K2 Max (keyboard) | Keychron Link `0xD030`, or USB cable | `0x0A23` | Works with **patched firmware** (see below) |

Other mice on the Keychron Link, Ultra-Link 8K and 4K receivers should work too, but haven't been tested yet.

### Keyboards need patched firmware

Stock Keychron keyboard firmware doesn't report its battery over the 2.4 GHz Link, so Chronos can't read it. A small QMK patch adds a battery command. [docs/guides/keyboard_firmware.md](docs/guides/keyboard_firmware.md) shows how to build and flash it. It covers the K Max, K HE and K version 3/6 keyboards with 2.4 GHz; only the K2 Max has been tested with Chronos so far.

> **A firmware update from Keychron Launcher removes the patch.** Rebuild and flash again afterwards.

Without the patch, Chronos doesn't list the keyboard.

The keyboard estimates its battery level from the voltage, so the reading runs high while charging.

## How it works

Chronos has two parts. A Rust library finds Keychron receivers and devices over USB HID. It asks each one for its battery level on its own background thread, once a minute, and keeps the latest values. The C# tray app loads that library, reads the latest values every 2 s and shows them. It has no USB code of its own.

| Part | Language | Role |
|---|---|---|
| `core/` | Rust | USB HID, the Keychron protocols, one background thread per device. Built as `keychron_core.dll`. |
| `app/` | C# (.NET, WinForms) | Tray icon, hover text and menu |

The protocol details (which bytes to send and where the battery level is in the reply) are in [docs/protocol.md](docs/protocol.md).

## Installation

There are no ready-made downloads yet. Build it from source (see [Building from source](#building-from-source)).

To run it on another PC:
1. Copy the whole build folder `app\Chronos.App\bin\Release\net10.0-windows\`. `Chronos.exe` needs the other files next to it, including `keychron_core.dll`.
2. Install the [.NET 10 Desktop Runtime](https://dotnet.microsoft.com/download/dotnet/10.0).

To start Chronos with Windows, press Win+R, type `shell:startup`, and put a shortcut to `Chronos.exe` in the folder that opens.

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
├─ core/    Rust library (keychron_core.dll) and the kc-probe command-line tool
├─ app/     C# tray app (Chronos.exe)
├─ tools/   Python scripts for probing the protocol (probe_mouse.py, probe_keyboard.py)
└─ docs/    Protocol notes, step-by-step guides (guides/), images
```

## Contributing

See [AGENTS.md](AGENTS.md) for project rules and the commit message format.

## Credits

- [keychron-tray-rs](https://gitlab.com/popsulfr/keychron-tray-rs): mouse protocol reference
- BatteryHub (Wireless-Device-Battery-Monitor): the keyboard battery firmware patch and protocol reference

## License

[MIT](LICENSE).

The keyboard firmware patch described in [docs/guides/keyboard_firmware.md](docs/guides/keyboard_firmware.md) isn't part of this repository. It's GPL-licensed, like QMK itself.
