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

<!-- Starting the app, the tray menu, start with Windows, settings. -->
TODO

## Building from source

Requirements:
- TODO

```powershell
# TODO: build commands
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
