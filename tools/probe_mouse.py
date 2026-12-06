"""Probe a Keychron 8K-protocol mouse/receiver and log battery reports.

Answers the open questions in docs/protocol.md:
  - what battery/connected read when the mouse is off or asleep,
  - whether 0xE2 / 0x01 / 0x41 reports arrive without being asked,
  - what battery reads while charging.

Requires: pip install hidapi

Usage:
  python tools/probe_mouse.py --list            # list all Keychron HID interfaces
  python tools/probe_mouse.py                   # open the first 0xFFC1 interface and log
  python tools/probe_mouse.py --interval 30     # request full status every 30 s
  python tools/probe_mouse.py --target 1        # info request target byte (0 = Launcher default)
  python tools/probe_mouse.py --path "<path>"   # open a specific interface from --list

Stop with Ctrl+C. Redirect output to a file to keep a log.
"""

import argparse
import sys
import time
from datetime import datetime

try:
    import hid
except ImportError:
    sys.exit("Missing dependency: pip install hidapi")

VENDOR_ID = 0x3434
USAGE_PAGE_8K = 0xFFC1
USAGE_8K = 0x01

REPORT_ID_INFO = 0xB5  # 20 data bytes
REPORT_ID_STATUS = 0xB3  # 63 data bytes


def ts() -> str:
    return datetime.now().strftime("%H:%M:%S.%f")[:-3]


def hexs(data) -> str:
    return " ".join(f"{b:02x}" for b in data)


def list_interfaces() -> list[dict]:
    devs = hid.enumerate(VENDOR_ID, 0)
    for d in devs:
        print(
            f"pid={d['product_id']:04x} if={d['interface_number']:>2} "
            f"page={d['usage_page']:04x} usage={d['usage']:04x} "
            f"{d['product_string']!r}\n    path={d['path'].decode(errors='replace')}"
        )
    if not devs:
        print("No Keychron (0x3434) HID interfaces found.")
    return devs


def decode(d: list[int]) -> str:
    """Decode a report payload (report ID already removed). See docs/protocol.md."""
    if not d:
        return "(empty)"
    t = d[0]
    if t == 0x02 and len(d) >= 11:
        fw = f"{d[8]}.{d[7] >> 4}.{d[7] & 0x0F}"
        return (
            f"INFO vid={d[4] << 8 | d[3]:04x} pid={d[6] << 8 | d[5]:04x} "
            f"proto={d[2] << 8 | d[1]} fw={fw} work_mode={d[9] & 7} bridge={d[10]:#04x}"
        )
    if t == 0x06 and len(d) >= 20:
        return f"FULL battery={d[19] & 0x7F}% charging={d[19] >> 7} profile={d[1]} sleep={d[18]}"
    if t == 0xE2 and len(d) >= 8:
        return (
            f"BASE(0xE2) battery={d[4]}% charging={int(d[3] != 0)} "
            f"connected={int(d[2] == 1)} (raw d[2]={d[2]}) work_mode={d[1]}"
        )
    if t in (0x01, 0x41) and len(d) >= 10 and d[2] in (140, 142) and d[3] == 1:
        return f"STATUS({t:#04x}) battery={d[6]}% charging={int(d[5] != 0)} dpi_level={d[8]}"
    return f"type={t:#04x} (not decoded)"


def request_info(dev, target: int) -> None:
    dev.write([REPORT_ID_INFO, 0x02, target] + [0] * 18)


def request_status(dev) -> None:
    dev.write([REPORT_ID_STATUS, 0x06] + [0] * 62)


def pick_path(args) -> bytes:
    if args.path:
        return args.path.encode()
    for d in hid.enumerate(VENDOR_ID, 0):
        if d["usage_page"] == USAGE_PAGE_8K and d["usage"] == USAGE_8K:
            print(f"Using pid={d['product_id']:04x} {d['product_string']!r}")
            return d["path"]
    sys.exit("No 0xFFC1/0x01 interface found. Run with --list to see what is there.")


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--list", action="store_true", help="list Keychron HID interfaces and exit")
    p.add_argument("--path", help="HID path to open (from --list)")
    p.add_argument("--interval", type=float, default=60.0, help="seconds between full-status requests (default 60)")
    p.add_argument("--target", type=int, default=0, help="target byte of the info request (default 0)")
    p.add_argument("--raw", action="store_true", help="also print raw bytes of decoded reports")
    args = p.parse_args()

    if args.list:
        list_interfaces()
        return

    dev = hid.device()
    dev.open_path(pick_path(args))
    dev.set_nonblocking(True)

    print(f"{ts()} requesting info (target={args.target}) and full status; Ctrl+C to stop")
    request_info(dev, args.target)
    request_status(dev)
    next_poll = time.monotonic() + args.interval

    try:
        while True:
            if time.monotonic() >= next_poll:
                print(f"{ts()} -> full status request")
                request_status(dev)
                next_poll = time.monotonic() + args.interval
            data = dev.read(65)  # report ID + up to 64 bytes
            if not data:
                time.sleep(0.01)
                continue
            report_id, payload = data[0], data[1:]
            text = decode(payload)
            print(f"{ts()} <- id={report_id:#04x} {text}")
            if args.raw or "not decoded" in text:
                print(f"           {hexs(data)}")
    except KeyboardInterrupt:
        pass
    except OSError as e:
        print(f"{ts()} read/write error: {e}")
    finally:
        dev.close()


if __name__ == "__main__":
    main()
