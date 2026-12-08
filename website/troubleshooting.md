# Troubleshooting

Most problems come down to a hidden tray icon, a keyboard without the firmware patch, or a device that's asleep. If your problem isn't here, see [Report a problem](#report-a-problem).

## I can't see the Chronos icon

On Windows 11, new tray icons start hidden behind the <kbd>^</kbd> arrow at the bottom right of the taskbar. Click the arrow, then drag the hourglass icon onto the taskbar. You can also turn it on under *Settings > Personalization > Taskbar > Other system tray icons*.

If it isn't behind the arrow either, Chronos isn't running. Start it from the Start menu.

## My keyboard isn't listed

Stock Keychron keyboard firmware doesn't report its battery, so Chronos can't list the keyboard. Flash the patched firmware described in [Patching keyboard firmware](keyboard-firmware.md).

If the keyboard was listed before and has disappeared, check whether you updated its firmware from Keychron Launcher. An official update replaces the patched firmware; flash the patch again afterwards.

## The hover text says "Devices: waiting…"

A Keychron receiver is plugged in, but no device behind it has answered yet. Usually one of these:

- The mouse or keyboard is asleep or switched off. Move the mouse or press a key. Chronos asks again within a minute.
- The device isn't paired with this receiver. Pair it the way Keychron's manual describes.
- The only device is a keyboard on stock firmware. See [My keyboard isn't listed](#my-keyboard-isnt-listed).

## The hover text says "Devices: not found"

Chronos doesn't see any Keychron receiver or cable-connected device. Check that the receiver is plugged in. If it's in a USB hub, try a port on the PC itself. Devices connected over Bluetooth aren't read by Chronos; Windows shows their battery under *Settings > Bluetooth & devices*.

## A device shows "(offline, 14:05)"

The device didn't answer the last request, usually because it's asleep or switched off. The level shown is the last one it reported, at that time. Use the device and the line updates within a minute.

## The level shows "?"

The device answered but didn't send a valid battery level. If it stays at `?` after the next reading, [report a problem](#report-a-problem).

## The keyboard's level is too high while charging

The keyboard estimates its level from the battery voltage, which rises while it charges. Chronos shows the value the keyboard reports. Unplug the cable for a minute to see the real level.

## The level doesn't change right away

Chronos asks each device once a minute, so a new level can take up to a minute to appear.

## The hover text says "Battery: error"

Chronos couldn't read its device list. It keeps running and tries again every 2 seconds. If the error stays, right-click the icon, choose **Exit**, start Chronos again, and [report the problem](#report-a-problem) with the log if that doesn't help.

## Chronos shows a message and closes when it starts

Chronos couldn't load its battery-reading component. The message says why and where the log is. Run the installer again to repair the installation. With the portable zip, make sure `keychron_core.dll` is in the same folder as `Chronos.exe`.

## Windows says "Windows protected your PC"

The installer isn't code-signed yet, so SmartScreen doesn't recognise it. Click **More info**, then **Run anyway**. Download Chronos only from the [Releases page](https://github.com/daniel-konoplanski/chronos/releases).

## Does Chronos interfere with Keychron Launcher?

No. Chronos shares the receiver, so Launcher can read and change your devices while Chronos is running. Chronos itself only reads battery levels and never changes a device's settings.

## Report a problem

[Open an issue on GitHub](https://github.com/daniel-konoplanski/chronos/issues) and include:

- your mouse or keyboard model, and the receiver or cable it uses;
- what the hover text shows;
- the log file, `%LOCALAPPDATA%\Chronos\chronos.log`. Paste `%LOCALAPPDATA%\Chronos` into the File Explorer address bar to find it.
