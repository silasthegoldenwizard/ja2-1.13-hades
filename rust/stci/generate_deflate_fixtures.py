#!/usr/bin/env python3
import argparse
import hashlib
import json
from pathlib import Path
import struct
import zlib


INDEXED = 8
ZLIB = 16
APP = b"ZLIB\0APP"
PALETTE = bytes(256 * 3)


def pixels(size):
    return bytes(index % 97 if index % 5 else 0 for index in range(size))


def stream(data, *, level=9, dictionary=None):
    if dictionary is None:
        return zlib.compress(data, level=level)
    compressor = zlib.compressobj(level=level, zdict=dictionary)
    return compressor.compress(data) + compressor.flush()


def dynamic_multiblock(data):
    compressor = zlib.compressobj(level=9)
    boundary = len(data) // 2
    result = (compressor.compress(data[:boundary]) + compressor.flush(zlib.Z_SYNC_FLUSH) +
              compressor.compress(data[boundary:]) + compressor.flush())
    if (result[2] >> 1) & 3 != 2 or b"\x00\x00\xff\xff" not in result[3:-4]:
        raise RuntimeError("expected a dynamic block and an explicit block boundary")
    return result


def stci(width, height, compressed, *, app=APP):
    original = width * height
    header = bytearray(64)
    header[:4] = b"STCI"
    struct.pack_into("<IIIIHH", header, 4, original, len(compressed), 0,
                     INDEXED | ZLIB, height, width)
    struct.pack_into("<IHBBB", header, 24, 256, 0, 8, 8, 8)
    header[44] = 8
    header[45:48] = b"\x4d\xa5\x78"
    struct.pack_into("<I", header, 48, len(app))
    return bytes(header) + PALETTE + compressed + app


def main():
    parser = argparse.ArgumentParser(
        description="Generate synthetic indexed STCI files for exact DEFLATE validation."
    )
    parser.add_argument("output_dir", type=Path)
    args = parser.parse_args()
    root = args.output_dir.absolute()
    if any(path.is_symlink() for path in (root, *root.parents)):
        parser.error("output directory and its ancestors must not be symlinks")
    root.mkdir(parents=True, exist_ok=True)

    cases = {}

    def write(name, data, accepted, output_size):
        path = root / name
        if path.is_symlink():
            raise ValueError(f"refusing symlink output leaf: {name}")
        path.write_bytes(data)
        cases[name] = {
            "accepted": accepted,
            "bytes": len(data),
            "output_size": output_size,
            "sha256": hashlib.sha256(data).hexdigest(),
        }

    for size in (4095, 4096, 4097):
        raw = pixels(size)
        write(f"chunk_{size}.sti", stci(size, 1, stream(raw)), True, size)

    dynamic_size = 257 * 64
    raw = pixels(dynamic_size)
    write("dynamic_multiblock.sti", stci(257, 64, dynamic_multiblock(raw)),
          True, dynamic_size)

    stored_size = 256 * 257
    raw = pixels(stored_size)
    stored = stream(raw, level=0)
    first_length = int.from_bytes(stored[3:5], "little")
    second_header = 7 + first_length
    if stored[2] & 7 != 0 or stored[second_header] & 7 != 1:
        raise RuntimeError("expected two stored DEFLATE blocks")
    write("stored_multiblock.sti", stci(256, 257, stored), True, stored_size)

    raw = pixels(6)
    regular = stream(raw)
    write("bad_output_short.sti", stci(6, 1, stream(pixels(5))), False, 6)
    write("bad_output_long.sti", stci(6, 1, stream(pixels(7))), False, 6)
    write("bad_trailing_input.sti", stci(6, 1, regular + b"\xa5"), False, 6)
    write("bad_concatenated.sti", stci(6, 1, regular + stream(b"")), False, 6)
    dictionary = b"P710 synthetic STCI dictionary"
    write("bad_dictionary.sti", stci(6, 1, stream(raw, dictionary=dictionary)), False, 6)

    bad_wrapper = bytearray(regular)
    bad_wrapper[0] ^= 0x20
    write("bad_wrapper.sti", stci(6, 1, bytes(bad_wrapper)), False, 6)
    checksum_raw = pixels(4095)
    bad_checksum = bytearray(stream(checksum_raw))
    bad_checksum[-1] ^= 1
    write("bad_checksum.sti", stci(4095, 1, bytes(bad_checksum)), False, 4095)
    write("bad_truncated.sti", stci(6, 1, regular[:-3]), False, 6)

    manifest = {
        "schema": 1,
        "synthetic_only": True,
        "pattern": "index % 97 unless index % 5 == 0, then 0",
        "output_chunk": 4096,
        "cases": cases,
    }
    manifest_path = root / "deflate_manifest.json"
    if manifest_path.is_symlink():
        raise ValueError("refusing symlink manifest")
    manifest_path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n",
                             encoding="utf-8")
    print(f"Wrote {len(cases)} synthetic STCI DEFLATE fixtures in {root}")


if __name__ == "__main__":
    main()
