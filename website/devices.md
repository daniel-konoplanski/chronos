# Supported devices

Chronos reads Keychron mice and keyboards connected through a Keychron 2.4 GHz receiver or a USB cable. It recognises a device by the kind of connection it offers, not by a list of models, so new Keychron models that use the same receivers usually work without an update.

## Tested

| Device | Connection | Product ID | Status |
|---|---|---|---|
| Keychron M7 mouse | Keychron Link `0xD030` | `0xD044` | Works |
| Keychron K2 Max keyboard | Keychron Link `0xD030`, or USB cable | `0x0A23` | Works with [patched firmware](keyboard-firmware.md) |

## Mice

| Receiver or connection | Status |
|---|---|
| Keychron Link (1K) | Tested with the M7 |
| Ultra-Link 8K receiver, and 8K mice on their cable | Should work, not tested yet |
| 4K and 8K-Nordic receivers and mice | Should work, not tested yet |

Mice need no changes: Chronos uses the same requests as Keychron Launcher.

## Keyboards

Stock Keychron keyboard firmware doesn't report its battery over the 2.4 GHz Keychron Link. To read a keyboard, flash firmware with a small QMK patch that adds a battery command; [Patching keyboard firmware](keyboard-firmware.md) walks through it. Once patched, the keyboard is read both through the Link and on its USB cable.

The patch fits Keychron QMK keyboards with the 2.4 GHz wireless module:

| Series | Status |
|---|---|
| K Max (K0 Max to K17 Max) | K2 Max tested with Chronos; K5 Max tested by BatteryHub, who maintain the patch |
| K HE (K2, K4, K6, K8, K10 HE) | Should work, not tested yet |
| K version 3 and 6 (K1 v6, K2 to K4 v3) | Should work, not tested yet |

The guide lists the exact models.

## Not supported

- **Trackballs** such as the Nape series. They use a different battery request that Chronos doesn't send yet.
- **Keyboards on stock firmware.** They're not listed at all; the hover text shows `Devices: waiting…` if nothing else is connected.
- **Devices connected over Bluetooth.** Chronos only reads through a receiver or a USB cable. Windows shows the battery level of Bluetooth devices itself, under *Settings > Bluetooth & devices*.
- **Keychron keyboards without 2.4 GHz**, such as the K Pro series, and **Ultra 8K keyboards**, which run ZMK instead of QMK firmware.

## Tell us about your device

If you try Chronos with a device or receiver that isn't marked as tested, please [open an issue](https://github.com/daniel-konoplanski/chronos/issues) whether it works or not. Include the device and receiver model, what the hover text shows, and the log from `%LOCALAPPDATA%\Chronos\chronos.log`.
