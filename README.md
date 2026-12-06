# Chronos

<!-- One sentence: what Chronos is. -->
A small Windows tray app that shows the battery level of Keychron mice and keyboards connected over 2.4 GHz.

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
| TODO (mouse) | TODO (receiver) | `0x....` | TODO |
| TODO (keyboard) | TODO (receiver) | `0x....` | TODO |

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
   Mouse: 26%
   ```
   It can also say:
   - `(charging)`
   - `(offline, 14:05)`: the last known value and when it was read
   - `Mouse: waiting…`: a receiver is plugged in but the mouse hasn't answered yet, for example because it's asleep
   - `Mouse: not found`: no Keychron receiver is plugged in

   The level is read from the mouse every 60 s.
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
- TODO

## License

TODO
