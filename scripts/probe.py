#!/usr/bin/env python3
"""Dump read-only dos feature reports do Redragon M721-Pro (04d9:fc5c).

Uso: sudo python3 scripts/probe.py [/dev/hidraw2]
Somente leitura (HIDIOCGFEATURE). Nao envia SET_FEATURE.
"""
import fcntl
import os
import sys

VID_PID = "000004D9:0000FC5C"
REPORT_PAYLOADS = {2: 15, 3: 63, 4: 255, 5: 1023, 6: 2047}


def hidioctl_gfeature(length):
    # _IOC(_IOC_READ|_IOC_WRITE, 'H', 0x07, length)
    return (3 << 30) | (length << 16) | (0x48 << 8) | 0x07


def check_device(path):
    name = os.path.basename(os.path.realpath(path))
    uevent = f"/sys/class/hidraw/{name}/device/uevent"
    try:
        with open(uevent) as f:
            content = f.read()
    except OSError as e:
        print(f"aviso: nao li {uevent}: {e}", file=sys.stderr)
        return
    if VID_PID not in content:
        print(f"aviso: {path} nao parece ser 04d9:fc5c ({uevent})", file=sys.stderr)


def dump_hex(label, data):
    print(f"{label} ({len(data)} bytes):")
    for off in range(0, len(data), 16):
        chunk = data[off:off + 16]
        hexs = " ".join(f"{b:02x}" for b in chunk)
        print(f"  {off:04x}: {hexs}")
    nz = sum(1 for b in data if b)
    print(f"  bytes nao-zero: {nz}")


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "/dev/hidraw2"
    check_device(path)
    fd = os.open(path, os.O_RDWR)
    try:
        for rid, payload in sorted(REPORT_PAYLOADS.items()):
            length = payload + 1  # inclui report ID
            buf = bytearray(length)
            buf[0] = rid
            try:
                res = fcntl.ioctl(fd, hidioctl_gfeature(length), buf)
                out = bytes(res) if isinstance(res, (bytes, bytearray)) else bytes(buf)
                # Se o ioctl retornou apenas o buffer sem o ID, mantém o primeiro byte.
                if not out or out[0] != rid:
                    out = bytes(buf)
                dump_hex(f"feature id={rid}", out)
            except OSError as e:
                print(f"feature id={rid} ({payload}B): ERRO {e.__class__.__name__}: {e}")
    finally:
        os.close(fd)


if __name__ == "__main__":
    main()
