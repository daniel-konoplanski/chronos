# K2 Max: battery over the Keychron Link (patched firmware)

Flash patched QMK firmware onto the **keyboard** so it reports its battery through the 2.4 GHz Keychron Link. The Link itself stays on stock firmware.

- Keyboard: Keychron K2 Max ANSI White, `3434:0A23`, firmware 1.1.1
- QMK target: `keychron/k2_max/ansi/white`
- Source: [Keychron/qmk_firmware](https://github.com/Keychron/qmk_firmware), branch `2025q3`, commit `57e682c`
- Patch: `Wireless-Device-Battery-Monitor/docs/keychron_keyboard_firmware/k5_max_battery.patch` (from BatteryHub, GPL-2.0-or-later like QMK)

What the patch does:
- adds raw HID command `0xA4` (`KC_GET_BATTERY`), reply `[A4][percent][mV lo][mV hi][0 = on battery / 1 = charging / 2 = full][transport][model id]`;
- passes raw HID requests that arrive over the wireless link to the keyboard's handler. Stock firmware ignores them.

Status: built and flashed on a K2 Max on 2026-12-07. Battery reads over the cable and through the Keychron Link (see `docs/protocol.md` → "Keyboards").

---

## 1. One-time setup

- Install **QMK MSYS** to build the firmware: <https://github.com/qmk/qmk_distro_msys/releases/latest> (official, linked from <https://docs.qmk.fm/newbs_getting_started>).
- Install **QMK Toolbox** to flash it: <https://github.com/qmk/qmk_toolbox/releases>. It installs the bootloader drivers the first time it runs.
- In Keychron Launcher, **export or back up any custom keymap**. Flashing can reset it to defaults.

## 2. Get the source and apply the patch

In the **QMK MSYS** shell (Start menu → QMK MSYS), not PowerShell. Windows PowerShell 5.1 doesn't understand `&&` or `/c/...` paths; there, run the two `git checkout`/`git submodule` commands on separate lines and use `C:\Users\Daniel\...` for the patch path. Steps 3 and 4 (`sed`, `make`) only work in QMK MSYS.

```sh
cd /c/Users/Daniel/Repos
git clone --recurse-submodules -b 2025q3 https://github.com/Keychron/qmk_firmware.git keychron_qmk
cd keychron_qmk
git checkout 57e682c && git submodule update --init --recursive
git apply /c/Users/Daniel/Repos/Wireless-Device-Battery-Monitor/docs/keychron_keyboard_firmware/k5_max_battery.patch
```

Most of the patch changes the shared code in `keyboards/keychron/common/`, which the K2 Max also uses. Its last section edits `k5_max/config.h`, which the K2 Max build never reads.

## 3. Turn the feature on for the K2 Max

In `keyboards/keychron/k2_max/config.h`, add one line inside the `#ifdef LK_WIRELESS_ENABLE` block, right after `#define WIRELESS_NKRO_ENABLE`:

```c
#    define WILRESS_RAW_ENABLE
```

Keep the misspelling: that's how Keychron's code spells it. `KC_BATTERY_MODEL_ID` isn't needed, because the patch already defaults it to 0.

Or let `sed` do it:

```sh
sed -i 's/^#    define WIRELESS_NKRO_ENABLE$/&\n\n\/* Answer raw HID requests over the wireless link (battery via Keychron Link) *\/\n#    define WILRESS_RAW_ENABLE/' keyboards/keychron/k2_max/config.h
grep -n WILRESS keyboards/keychron/k2_max/config.h   # should print one line
```

## 4. Build

```sh
make keychron/k2_max/ansi/white:keychron
```

Output: `keychron_k2_max_ansi_white_keychron.bin` in the repository root.

Only use the `ansi/white` target. It matches the product ID `0x0A23`; a build for another layout would give you a wrong keymap.

## 5. Flash

1. Set the keyboard's switch to **Cable** and unplug the cable.
2. Hold **Esc** while plugging the cable in. QMK Toolbox should show *"STM32 DFU device connected"*.
   - If it doesn't: take off the space bar keycap, hold the small reset button on the board under it, and plug the cable in.
3. In QMK Toolbox, open the `.bin`, then click **Flash**. Don't unplug until it says it's done.

The bootloader is built into the chip, so a bad flash can't brick the keyboard. You can always flash again.

## 6. Check it

1. Switch the keyboard back to **2.4 GHz** and press a key to wake it.
2. Send `B2` to the Link (`3434:D030`, usage page `FF60`, usage `61`, 32-byte reports, report ID 0). The reply lists the connected keyboard: `0A23`, connected = 1.
3. Send `A4`. Send it twice if needed: the first request after the link has been idle is often lost. The reply should start with `A4` followed by the battery percentage.

Or run `uv run --with hidapi python tools/probe_keyboard.py` from the Chronos repo, which does both steps on every Link.

Quick check script (run with `uv run --with hidapi python check_k2_battery.py`):

```python
import hid

LINK_VID, LINK_PID = 0x3434, 0xD030


def query(dev, cmd, timeout_ms=400):
    dev.write(bytes([0x00, cmd]) + bytes(31))  # report ID 0 + 32 bytes
    while True:
        r = dev.read(32, timeout_ms)
        if not r:
            return None
        if r[0] == cmd:
            return r


path = next(
    d["path"] for d in hid.enumerate(LINK_VID, LINK_PID)
    if d["usage_page"] == 0xFF60 and d["usage"] == 0x61
)
dev = hid.device()
dev.open_path(path)
try:
    state = query(dev, 0xB2)
    print("B2:", bytes(state[:17]).hex(" ") if state else "no reply")
    bat = query(dev, 0xA4) or query(dev, 0xA4)
    if bat is None:
        print("A4: no reply (stock firmware, or keyboard asleep)")
    else:
        mv = bat[2] | (bat[3] << 8)
        charge = {0: "on battery", 1: "charging", 2: "full"}.get(bat[4], f"unknown ({bat[4]})")
        print(f"Battery {bat[1]}%, {mv} mV, {charge}")
finally:
    dev.close()
```

## Undoing it

Flash Keychron's official K2 Max firmware the same way, or update from Keychron Launcher. Either one also removes the patch, so **don't run Launcher's firmware update** while you're using it.

## License

QMK and the patch are GPL-2.0-or-later. If you share a binary built from it, you must also make the source change available.
