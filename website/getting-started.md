# Getting started

Chronos runs on 64-bit Windows 10 and Windows 11. You need a Keychron mouse or keyboard connected through a Keychron receiver or a USB cable; see [Supported devices](devices.md).

## Download

Get the latest version from the [Releases page](https://github.com/daniel-konoplanski/chronos/releases/latest). Each release has two files:

| File | Choose it if |
|---|---|
| `Chronos-<version>-setup.exe` | You want Chronos installed for everyone on the PC, with a Start menu entry and the option to start with Windows. Recommended. |
| `Chronos-<version>-portable.zip` | You can't or don't want to install anything. Unzip it anywhere and run `Chronos.exe`. |

Both include everything Chronos needs, including the .NET runtime, so there's nothing else to install.

## Install

1. Run `Chronos-<version>-setup.exe`.
2. If Windows says *Windows protected your PC*, click **More info**, then **Run anyway**. The installer isn't code-signed yet, so SmartScreen doesn't recognise it.
3. Allow the administrator prompt. Chronos installs for all users of the PC.
4. Keep `C:\Program Files\Chronos` or choose another folder.
5. Leave **Start Chronos when Windows starts (all users)** ticked to have it run every time you sign in.
6. On the last page, leave **Start Chronos now** ticked and click **Finish**.

## Find the tray icon

Chronos shows its icon, an hourglass on a keycap, in the notification area at the bottom right of the taskbar.

On Windows 11, new tray icons start hidden behind the <kbd>^</kbd> arrow. To keep the Chronos icon visible, drag it from there onto the taskbar, or turn it on under *Settings > Personalization > Taskbar > Other system tray icons*.

Hover over the icon to see your battery levels. [Using Chronos](usage.md) explains what each line means.

## Keyboards

A Keychron keyboard only appears once it runs patched firmware, because stock firmware doesn't report its battery over the Keychron Link. Follow [Patching keyboard firmware](keyboard-firmware.md) to add it. Mice work without any changes.

## Update

Download the new installer and run it. It closes a running Chronos, replaces the old version in the same folder and keeps your choices.

With the portable zip, close Chronos (right-click the icon, then **Exit**) and replace the files with the new ones.

## Uninstall

Open *Settings > Apps > Installed apps*, find **Chronos** and choose **Uninstall**. This stops Chronos and removes it, its Start menu shortcut and the start-with-Windows entry.

The log in `%LOCALAPPDATA%\Chronos\` stays behind. Delete that folder if you don't need it.
