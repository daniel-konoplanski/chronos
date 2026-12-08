# Keychron K keyboards: battery over the Keychron Link (patched firmware)

Stock Keychron keyboard firmware reports its battery only over Bluetooth. Through the 2.4 GHz Keychron Link it ignores every request, so Chronos can't read it. This guide flashes slightly patched QMK firmware onto the **keyboard** so it answers a battery request through the Link and over the USB cable. The Link itself stays on stock firmware.

The examples use the K2 Max ANSI White. For any other model, swap in your own model and variant (step 2 shows how to find them).

- Source: [Keychron/qmk_firmware](https://github.com/Keychron/qmk_firmware), branch `2025q3`, commit `57e682c`
- Patch: `k5_max_battery.patch` from BatteryHub's `docs/keychron_keyboard_firmware/` folder (originally [ldkv/qmk_firmware#1](https://github.com/ldkv/qmk_firmware/pull/1)), GPL-2.0-or-later like QMK

What the patch does:
- adds the raw HID command `0xA4` (`KC_GET_BATTERY`), reply `[A4][percent][mV lo][mV hi][0 = on battery / 1 = charging / 2 = full][transport][model id]`, details in the [protocol notes](https://github.com/daniel-konoplanski/chronos/blob/main/docs/protocol.md#keyboards-usage-page-0xff60-usage-0x61) under "Keyboards";
- passes raw HID requests that arrive over the wireless link to the keyboard's handler. Stock firmware ignores them.

Nothing else changes: keymaps, lighting and Keychron Launcher keep working.

## Which keyboards

The patch works for Keychron QMK keyboards with the 2.4 GHz wireless module, i.e. those whose `keyboards/keychron/<model>/config.h` has `LK_WIRELESS_ENABLE`. In branch `2025q3` these are:

| Series | Models (QMK folder) | Chip |
|---|---|---|
| K Max | `k0_max`, `k1_max`, `k2_max`, `k3_max`, `k4_max`, `k5_max`, `k7_max`, `k8_max`, `k9_max`, `k10_max`, `k10_max_v2`, `k11_max`, `k13_max`, `k15_max`, `k17_max` | STM32 |
| K HE | `k2_he`, `k4_he`, `k6_he`, `k8_he`, `k10_he` | STM32 |
| K version 3 / 6 | `k1_version_6`, `k2_version_3`, `k3_version_3`, `k4_version_3` | WB32 |

| Model | Status |
|---|---|
| K2 Max ANSI White (`0x0A23`) | ✅ Built, flashed and read by Chronos, over the Link and the cable (2026-12-07) |
| K5 Max ANSI RGB (`0x0A50`) | ✅ Tested by BatteryHub |
| All others in the table | ❓ Should work the same way, not tested yet |

Notes:
- **K0 Max** has no charging-detection pin, so it always reports "on battery".
- **K version 3 / 6** boards use a WB32 chip instead of STM32. Flashing works the same way, but the bootloader shows up under a different name (step 6).
- **Not covered:** K Pro boards such as the K8 Pro (Bluetooth only, no 2.4 GHz, so nothing to read through the Link), Ultra 8K boards (ZMK firmware, not QMK), and older K models that don't run QMK.

---

## 1. One-time setup

- Install **QMK MSYS** to build the firmware: <https://github.com/qmk/qmk_distro_msys/releases/latest> (official, linked from <https://docs.qmk.fm/newbs_getting_started>).
- Install **QMK Toolbox** to flash it: <https://github.com/qmk/qmk_toolbox/releases>. It installs the bootloader drivers the first time it runs.
- In Keychron Launcher, **export or back up any custom keymap**. Flashing can reset it to defaults.

## 2. Find your model and variant

Each model comes in several variants (layout × backlight), and each variant has its own USB product ID. **The firmware must match the variant exactly**, or the keymap will be wrong.

1. Switch the keyboard to **Cable** and plug it in.
2. Read its product ID, either way:
   - Device Manager → *Keyboards* → your keyboard → *Properties → Details → Hardware Ids*: the 4 hex digits after `PID_`;
   - or, in this repository: `cd core` then `cargo run --bin kc-probe -- --list`. The keyboard shows up with its own product ID.
3. After step 3 below, find the variant with that product ID (here `0A23`):

   ```sh
   grep -ril '"pid": "0x0A23"' keyboards/keychron/k*/
   # keyboards/keychron/k2_max/ansi/white/keyboard.json
   ```

   The folder gives you everything:
   - **model** = `k2_max`;
   - **build target** = `keychron/k2_max/ansi/white`.

## 3. Get the source and apply the patch

In the **QMK MSYS** shell (Start menu → QMK MSYS), not PowerShell. Replace `/c/path/to/` with where you keep repositories and where you saved the patch.

```sh
cd /c/path/to/
git clone --recurse-submodules -b 2025q3 https://github.com/Keychron/qmk_firmware.git keychron_qmk
cd keychron_qmk
git checkout 57e682c && git submodule update --init --recursive
git apply /c/path/to/k5_max_battery.patch
```

Most of the patch changes the shared code in `keyboards/keychron/common/`, which every model in the table uses. Its last section edits `k5_max/config.h`; for other models that part does nothing, and step 4 does the same for your model.

## 4. Turn the feature on for your model

Skip this step for the **K5 Max**: the patch already did it.

In `keyboards/keychron/<model>/config.h` (the model folder, not the variant folder), add one line inside the `#ifdef LK_WIRELESS_ENABLE` block, right after `#define WIRELESS_NKRO_ENABLE`:

```c
#    define WILRESS_RAW_ENABLE
```

Keep the misspelling: that's how Keychron's code spells it. `KC_BATTERY_MODEL_ID` isn't needed, because the patch defaults it to 0.

Or let `sed` do it:

```sh
MODEL=k2_max
sed -i 's/^#    define WIRELESS_NKRO_ENABLE$/&\n\n\/* Answer raw HID requests over the wireless link (battery via Keychron Link) *\/\n#    define WILRESS_RAW_ENABLE/' keyboards/keychron/$MODEL/config.h
grep -n WILRESS keyboards/keychron/$MODEL/config.h   # should print one line
```

## 5. Build

```sh
make keychron/k2_max/ansi/white:keychron
```

Output: `keychron_k2_max_ansi_white_keychron.bin` in the repository root (the target with `/` replaced by `_`).

## 6. Flash

1. Set the keyboard's switch to **Cable** and unplug the cable.
2. Hold the **top-left key** (Esc on most models) while plugging the cable in. QMK Toolbox should report a bootloader:
   - *"STM32 DFU device connected"* on K Max and K HE boards;
   - *"WB32 DFU device connected"* on K version 3 / 6 boards.

   If nothing shows up, use the small reset button on the board instead. On many models it's under the space bar keycap; Keychron's support page for your model shows where. Hold it while plugging the cable in.
3. In QMK Toolbox, open the `.bin`, then click **Flash**. Don't unplug until it says it's done.

The bootloader is built into the chip, so a bad flash can't brick the keyboard. You can always flash again.

## 7. Check it

1. Switch the keyboard back to **2.4 GHz** and press a key to wake it.
2. In a clone of the [Chronos repository](https://github.com/daniel-konoplanski/chronos), run:

   ```sh
   uv run --with hidapi python tools/probe_keyboard.py
   ```

   For each Link it prints the connected device (`B2`) and the battery reply (`A4`). The first `A4` after the link has been idle is sometimes lost; run it again if it says *no reply*. Example:

   ```
   B2: b2 01 34 34 23 0a 01 …  -> 1 slot(s): 3434:0a23 connected=1
   A4: a4 34 9f 0e 00 04 …     -> 52%, 3743 mV, on battery, transport 4, model 0
   ```

3. Start Chronos. The tooltip shows a `Keyboard:` line within a minute.

The battery level is estimated from the voltage, so it reads high while charging.

## Undoing it

Flash Keychron's official firmware for your model the same way, or update from Keychron Launcher. Either one also removes the patch, so **don't run Launcher's firmware update** while you're using it. After an update, repeat steps 4–6 (the source checkout can be reused).

## License

QMK and the patch are GPL-2.0-or-later. If you share a binary built from it, you must also make the source change available. The patch isn't part of this repository; Chronos itself is MIT-licensed.
