"""Probe Keychron raw-HID interfaces (usage page 0xFF60) for keyboard battery.

Sends B2 (Keychron Link state) and then A4 (KC_GET_BATTERY, needs patched
keyboard firmware, see docs/guides/keyboard_firmware.md) to every 0xFF60/0x61 interface
and prints the raw replies. Both are read-only "get" requests; see
docs/protocol.md -> "Keyboards (usage page 0xFF60)".

Requires: pip install hidapi  (or: uv run --with hidapi python tools/probe_keyboard.py)

Usage:
  python tools/probe_keyboard.py            # B2 + A4 on every 0xFF60 interface
  python tools/probe_keyboard.py --no-a4    # B2 only
  python tools/probe_keyboard.py --pid d030 # only interfaces of this product ID
"""

import argparse
import sys
import time

try:
    import hid
except ImportError:
    sys.exit("Missing dependency: pip install hidapi")

VENDOR_ID = 0x3434
USAGE_PAGE = 0xFF60
USAGE = 0x61
REPORT_LEN = 32

CMD_LINK_STATE = 0xB2
CMD_BATTERY = 0xA4


def hexs(data) -> str:
    return " ".join(f"{b:02x}" for b in data)


def query(dev, cmd: int, timeout_ms: int) -> tuple[list[int] | None, list[list[int]]]:
    """Sends [cmd] and returns (reply starting with cmd or 0xFF, other reports seen)."""
    # Drop stale input. read(n, 0) blocks forever in python-hidapi, so switch to non-blocking.
    dev.set_nonblocking(True)
    while dev.read(REPORT_LEN):
        pass
    dev.set_nonblocking(False)
    dev.write(bytes([0x00, cmd]) + bytes(REPORT_LEN - 1))
    others = []
    end = time.monotonic() + timeout_ms / 1000
    while (left := end - time.monotonic()) > 0:
        r = dev.read(REPORT_LEN, max(1, int(left * 1000)))
        if not r:
            continue
        if r[0] in (cmd, 0xFF):
            return r, others
        others.append(r)
    return None, others


def describe_link_state(r: list[int]) -> str:
    if r[0] == 0xFF:
        return "unhandled (not a Link: keyboard on cable?)"
    slots = []
    for i in range(min(r[1], 3)):
        o = 2 + 5 * i
        if o + 4 >= len(r):
            break
        vid, pid, conn = r[o] | r[o + 1] << 8, r[o + 2] | r[o + 3] << 8, r[o + 4]
        slots.append(f"{vid:04x}:{pid:04x} connected={conn}")
    return f"{r[1]} slot(s): " + ", ".join(slots)


def describe_battery(r: list[int]) -> str:
    if r[0] == 0xFF:
        return "unhandled (stock firmware)"
    mv = r[2] | r[3] << 8
    charge = {0: "on battery", 1: "charging", 2: "full"}.get(r[4], f"state {r[4]}")
    return f"{r[1]}%, {mv} mV, {charge}, transport {r[5]}, model {r[6]}"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-a4", action="store_true", help="only send B2")
    ap.add_argument("--pid", type=lambda s: int(s, 16), help="only this product ID (hex)")
    ap.add_argument("--timeout", type=int, default=1000, help="reply timeout in ms")
    args = ap.parse_args()

    found = [
        d for d in hid.enumerate(VENDOR_ID, 0)
        if d["usage_page"] == USAGE_PAGE and d["usage"] == USAGE
        and (args.pid is None or d["product_id"] == args.pid)
    ]
    if not found:
        print("No Keychron 0xFF60/0x61 interfaces found.")
    for d in found:
        print(f"== {d['product_id']:04x} {d['product_string']!r} {d['path'].decode(errors='replace')}")
        dev = hid.device()
        dev.open_path(d["path"])
        try:
            cmds = [CMD_LINK_STATE] if args.no_a4 else [CMD_LINK_STATE, CMD_BATTERY]
            for cmd in cmds:
                r, others = query(dev, cmd, args.timeout)
                for o in others:
                    print(f"   other: {hexs(o[:16])}")
                if r is None:
                    print(f"   {cmd:02X}: no reply")
                    continue
                text = describe_link_state(r) if cmd == CMD_LINK_STATE else describe_battery(r)
                print(f"   {cmd:02X}: {hexs(r[:16])}  -> {text}")
        finally:
            dev.close()


if __name__ == "__main__":
    main()
