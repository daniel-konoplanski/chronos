<p align="center">
  <img src="website/images/logo.png" alt="Chronos logo: an hourglass on a keycap" width="128" height="128">
</p>

<h1 align="center">Chronos</h1>

<p align="center">
  A small Windows tray app that shows the battery level of Keychron mice and keyboards connected over 2.4 GHz.
</p>

<p align="center">
  <a href="https://daniel-konoplanski.github.io/chronos/"><b>Documentation</b></a> ·
  <a href="https://github.com/daniel-konoplanski/chronos/releases/latest"><b>Download</b></a>
</p>

> **Status:** in development. Tested with the Keychron M7 mouse and the K2 Max keyboard; see [Supported devices](https://daniel-konoplanski.github.io/chronos/devices.html).

<!-- Screenshot of the tray icon and hover text goes here. -->
<!-- ![Tray icon](website/images/tray.png) -->

## Why

Windows shows the battery level of Bluetooth devices, but not of mice and keyboards connected through a 2.4 GHz receiver. Keychron Launcher can show a mouse's battery, but it's a web page you have to open first, and it doesn't show keyboard battery at all. Chronos keeps both levels one hover away in the taskbar.

- One tray icon. Hovering shows the battery level of each Keychron mouse and keyboard, whether it's charging, and the last known level when it's asleep.
- Works through the Keychron Link receiver and over the USB cable, and picks up receivers plugged in later.
- Only sends read-only requests, and doesn't block Keychron Launcher.

Keyboards need **patched firmware**, because stock Keychron firmware doesn't report the battery over the 2.4 GHz Link. [Patching keyboard firmware](website/keyboard-firmware.md) shows how.

## Documentation

The [website](https://daniel-konoplanski.github.io/chronos/) is the user guide:

- [Getting started](https://daniel-konoplanski.github.io/chronos/getting-started.html): download, install, find the tray icon
- [Using Chronos](https://daniel-konoplanski.github.io/chronos/usage.html): what each line of the hover text means
- [Supported devices](https://daniel-konoplanski.github.io/chronos/devices.html)
- [Troubleshooting](https://daniel-konoplanski.github.io/chronos/troubleshooting.html)

For contributors, [docs/](docs/) holds the protocol notes and the behaviour spec.

## How it works

Chronos has two parts. A Rust library finds Keychron receivers and devices over USB HID. It asks each one for its battery level on its own background thread, once a minute, and keeps the latest values. The C# tray app loads that library, reads the latest values every 2 s and shows them. It has no USB code of its own.

| Part | Language | Role |
|---|---|---|
| `core/` | Rust | USB HID, the Keychron protocols, one background thread per device. Built as `keychron_core.dll`. |
| `app/` | C# (.NET, WinForms) | Tray icon, hover text and menu |

The protocol details (which bytes to send and where the battery level is in the reply) are in [docs/protocol.md](docs/protocol.md). What Chronos does, requirement by requirement, is in the specification in [docs/spec/](docs/spec/README.md).

## Building from source

Requirements:
- Windows 10/11 x64
- [Rust](https://rustup.rs) (MSVC toolchain) and the Visual Studio C++ Build Tools
- [.NET 10 SDK](https://dotnet.microsoft.com/download)

```powershell
dotnet build app\Chronos.App -c Release   # also builds the Rust core and copies keychron_core.dll
app\Chronos.App\bin\Release\net10.0-windows\Chronos.exe
```

### Building the installer

Also needs [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
installer\build.ps1   # -> installer\Output\Chronos-<version>-setup.exe
```

It publishes a self-contained `Chronos.exe` (with the .NET runtime inside) and `keychron_core.dll` into `installer\publish\`, then builds the installer from `installer\chronos.iss`. The version comes from `<Version>` in `app\Chronos.App\Chronos.App.csproj`.

### Rust core only

Tests and the `kc-probe` command-line tool:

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
├─ installer/  Inno Setup script and build script for the installer
├─ tools/   Python scripts for probing the protocol (probe_mouse.py, probe_keyboard.py) and checking the spec (check_spec.py)
├─ docs/    Developer docs: protocol notes and the behaviour spec (spec/)
└─ website/ The documentation website (GitHub Pages), including the keyboard firmware guide
```

## Contributing

See [AGENTS.md](AGENTS.md) for project rules and the commit message format. Changes in behaviour update the specification in [docs/spec/](docs/spec/README.md); check it with `python tools/check_spec.py`.

The user documentation lives in [website/](website/). Preview it with `cd website; bundle exec jekyll serve` (needs Ruby).

## Credits

- [keychron-tray-rs](https://gitlab.com/popsulfr/keychron-tray-rs): mouse protocol reference
- BatteryHub (Wireless-Device-Battery-Monitor): the keyboard battery firmware patch and protocol reference

## License

[MIT](LICENSE).

The keyboard firmware patch described in [website/keyboard-firmware.md](website/keyboard-firmware.md) isn't part of this repository. It's GPL-licensed, like QMK itself.
