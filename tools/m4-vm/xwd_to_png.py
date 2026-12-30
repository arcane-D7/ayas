#!/usr/bin/env python3
"""Convert X11 XWD ZPixmap true-colour captures to PNG using the stdlib."""
import struct
import sys
import zlib


def convert(source, destination):
    data = open(source, "rb").read()
    if len(data) < 100:
        raise ValueError("XWD file is shorter than its 25-word header")
    header = struct.unpack(">25I", data[:100])
    size, version, fmt, depth, width, height = header[:6]
    byte_order, bitmap_unit, bit_order, bitmap_pad, bpp, stride = header[7:13]
    ncolors = header[19]
    if version != 7 or fmt != 2 or depth not in (24, 32) or bpp not in (24, 32):
        raise ValueError("unsupported XWD header: expected version 7 ZPixmap, 24/32 bpp")
    if byte_order != 0 or stride < width * (bpp // 8):
        raise ValueError("unsupported XWD byte order or row stride")
    offset = size + ncolors * 12
    if offset + stride * height > len(data):
        raise ValueError("truncated XWD pixel data")
    rows = []
    for y in range(height):
        row = bytearray([0])
        line = data[offset + y * stride:offset + (y + 1) * stride]
        for x in range(width):
            b, g, r = line[x * (bpp // 8):x * (bpp // 8) + 3]
            row.extend((r, g, b))
        rows.append(bytes(row))
    def chunk(kind, payload):
        return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind + payload) & 0xffffffff)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(b"".join(rows))) + chunk(b"IEND", b"")
    with open(destination, "wb") as output:
        output.write(png)
    return width, height


if __name__ == "__main__":
    try:
        w, h = convert(sys.argv[1], sys.argv[2])
        print(f"{w}x{h}")
    except (OSError, ValueError, IndexError) as error:
        print(f"xwd_to_png: {error}", file=sys.stderr)
        sys.exit(1)
