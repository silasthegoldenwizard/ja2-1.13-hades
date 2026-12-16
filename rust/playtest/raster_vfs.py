"""PCX und TGA im echten VFS über HIMAGE und verwaltete Flächen lesen."""

import hashlib
import struct
from pathlib import Path

from parity_cache import require
from playtest.backends import cpp_symbols
from playtest.calls import parse
from playtest.vfs import layered_files


RASTER_CALLERS = {
    "PCX.cpp": ("sgp::raster", {"DecodePcxHeader", "DecodePcx"}),
    "impTGA.cpp": ("sgp::raster", {"DecodeTgaHeader", "DecodeTgaRow"}),
}
CASES = {"mod": ("archive", "mod"), "archive": ("mod", "archive")}
STEMS = ("wahl", "defekt_mod", "defekt_slf")
COLORS = tuple(((i * 8) & 248, (i * 12) & 252, (i * 24) & 248) for i in range(256))
PALETTE = b"".join(bytes(color) for color in COLORS)
RGB565 = tuple((r << 8) | (g << 3) | (b >> 3) for r, g, b in COLORS)
PIXELS24 = bytes.fromhex("ff0000 00ff00 ffff00 0000ff ffffff 000000")
PIXELS16 = (0xfc1f, 0x03e0, 0x7fe0, 0x001f, 0x7fff, 0)
TARGET = (0xf800, 0x07e0, 0xffe0, 0x001f, 0xffff, 0)


def pcx(first, bad):
    header = bytearray(128)
    struct.pack_into("<4B4H", header, 0, 10, 5, 1, 8, 2, 1, 4, 2)
    struct.pack_into("<BHH", header, 65, 1, 4, 1)
    data = bytes((first, 2, 0xc2, 3, 0xc1, 0xc1, 0xc2, 0, 4))
    if bad:
        data = bytes((9, 10, 0xc2, 11, 0xc5, 1))
    palette = bytes(c ^ 0x80 for c in PALETTE) if bad else PALETTE
    return bytes(header) + data + b"\x0c" + palette


def tga(is_archive, bad):
    header = bytearray(18)
    header[:3] = bytes((3, 0, 2))
    if is_archive:
        struct.pack_into("<HHBB", header, 12, 3, 2, 16, 0x20)
        payload = struct.pack("<6H", *PIXELS16)
    else:
        struct.pack_into("<HHBB", header, 12, 3, 2, 24, 0x10)
        payload = bytes.fromhex("000000 ffffff ff0000 00ffff 00ff00 0000ff")
    if bad:
        payload = bytes(c ^ 0x80 for c in payload[:-1])
    return bytes(header) + b"ID!" + payload


def bad_image(layer, stem):
    return stem == ("defekt_slf" if layer == "archive" else "defekt_mod")


def files(layer):
    for extension in ("pcx", "tga"):
        for stem in STEMS:
            bad = bad_image(layer, stem)
            content = (pcx(4 if layer == "archive" else 1, bad) if extension == "pcx"
                       else tga(layer == "archive", bad))
            yield f"Images/{stem}.{extension}", content


def fixtures(root, order):
    return layered_files(root, order, files("mod"), files("archive"), "pictures", b"PCX and TGA")


def padded(pixels):
    half = len(pixels) // 2
    tail = b"\xa5" * (16 - half)
    return pixels[:half] + tail + pixels[half:] + tail


def expected(winner):
    blocks = []
    contents = {layer: dict(files(layer)) for layer in CASES}
    for ext in ("pcx", "tga"):
        for stem in STEMS:
            name = f"Images/{stem}.{ext}"
            blocks.extend(contents[layer][name] for layer in ("mod", "archive", winner))
            if bad_image(winner, stem):
                blocks.append(b"")
                continue
            if ext == "pcx":
                indices = bytes((4 if winner == "archive" else 1, 2, 3, 193, 0, 0))
                palette = b"".join(struct.pack("<4BH", *rgb, 0, color)
                                   for rgb, color in zip(COLORS, RGB565))
                blocks.append(bytes((8, 12)) + indices + palette)
                target = padded(struct.pack("<6H", *(RGB565[i] for i in indices)))
            else:
                blocks.append(bytes((16, 8)) + struct.pack("<6H", *PIXELS16)
                              if winner == "archive" else bytes((24, 8)) + PIXELS24)
                values = (0xf81f, *TARGET[1:]) if winner == "archive" else TARGET
                target = padded(struct.pack("<6H", *values))
            blocks.append(target)
            if stem == "wahl":
                if ext == "pcx":
                    blocks.append(padded(indices))
                blocks.append(target)
    return b"".join(struct.pack("<I", len(block)) + block for block in blocks)


def verify(winner, data):
    wanted = expected(winner)
    if data != wanted:
        offset = next((i for i, (a, b) in enumerate(zip(data, wanted)) if a != b), min(len(data), len(wanted)))
        raise RuntimeError(f"Falsche VFS-, Bild- oder Flächendaten bei {winner} ab Byte {offset}")
    return hashlib.sha256(data).hexdigest()


def expected_calls(side):
    if side == "reference":
        return {}
    calls = {"ja2_slf_decode_header": (1, 0), "ja2_slf_decode_entry": (6, 0),
             "ja2_blt_surface_copy": (2, 0)}
    if side == "rust":
        calls.update(ja2_raster_pcx_header=(8, 0), ja2_raster_pcx_decode=(13, 3),
                     ja2_raster_tga_header=(7, 3), ja2_raster_tga_row=(8, 0))
    return calls


def verify_calls(side, raw):
    expected_counts = expected_calls(side)
    counts = parse(raw, expected_counts.keys())
    observed = {key: (row["aufrufe"], row["status_abweichend"]) for key, row in counts.items()}
    require(observed == expected_counts, f"Falsche Aufrufe im Bildvergleich für {side} {observed}")
    return observed


def check_backend(link, side):
    active = side == "rust"
    files = [p for p in link.inputs if isinstance(p, Path)]
    for name in ("NativeRaster.cpp.o", "libja2_raster_ffi.a"):
        matches = [p for p in files if p.name == name]
        require(len(matches) == int(active), f"Unerwartetes Bild-Backend bei {side} für {name}")
    for source, (namespace, expected_names) in RASTER_CALLERS.items():
        obj = link.one("/sgp/" + source + ".o")
        data = link.run(link.prefix + Path(source).stem, ["nm", "-uC", obj]).decode()
        cpp_symbols(data, namespace, expected_names if active else set(), f"{source} bei {side}")
