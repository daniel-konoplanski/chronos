# Using Chronos

Chronos has one tray icon and no windows. Everything it knows is in the text that appears when you hover over the icon.

## The hover text

The first line is `Chronos`, followed by one line per device: keyboards first, then mice.

```
Chronos
Keyboard: 52%
Mouse: 26%
```

Each device line can show:

| Text | Meaning |
|---|---|
| `Mouse: 26%` | The battery level from the last reading. |
| `Mouse: ?` | The device answered, but didn't send a valid battery level. |
| `Keyboard: 61% (charging)` | The device is connected and charging. |
| `Mouse: 26% (offline, 14:05)` | The device is asleep, switched off or out of range. `26%` is the last level it reported, at 14:05. |
| `Mouse: ? (offline)` | The device went offline before it ever reported a level. |

When no device is listed, the second line says why:

| Text | Meaning |
|---|---|
| `Devices: waiting…` | A Keychron receiver or cable is plugged in, but no device behind it has answered yet. The device may be asleep, not paired, or a keyboard without the [firmware patch](keyboard-firmware.md). |
| `Devices: not found` | No Keychron receiver or cable-connected device is plugged in. |
| `Battery: error` | Chronos couldn't read its own device list. It tries again every 2 seconds and writes the error to the log. |

Windows limits tray text to 63 characters. When the lines don't fit, Chronos leaves out the `Chronos` title first, then shortens the text with `…`.

## How often it updates

Chronos asks each device for its battery level once a minute, and as soon as it starts. The hover text is rebuilt every 2 seconds from the latest answers, so a new level can take up to a minute to appear.

Receivers you plug in while Chronos is running are picked up within about 5 seconds. You don't need to restart it.

A keyboard estimates its battery level from the battery voltage, so it reads high while it's charging. Chronos shows the level exactly as the keyboard reports it.

## The menu

Right-click the icon and choose **Exit** to close Chronos. Only one copy runs at a time: starting it again while it's already running does nothing.

## Starting with Windows

The installer adds Chronos to start-up for all users when **Start Chronos when Windows starts** is ticked. To change this, run the installer again and tick or untick the box. Your other choices are kept.

There are no other settings.

## What Chronos does and doesn't do

- It only sends requests that read the battery level. It never changes a device's settings or firmware.
- It shares the receiver with other apps, so Keychron Launcher works while Chronos is running.
- It doesn't connect to the internet.

## Log file

Chronos writes a log to `%LOCALAPPDATA%\Chronos\chronos.log`: when it starts and exits, and any errors. When the file grows past 1 MB, it's renamed to `chronos.old.log` and a new one is started. Paste `%LOCALAPPDATA%\Chronos` into the File Explorer address bar to open the folder.
