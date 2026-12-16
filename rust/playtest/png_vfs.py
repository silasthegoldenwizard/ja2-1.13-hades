"""Synthetische PNG- und JPC-Ersatzbilder für den Spielpfad."""

import hashlib
import struct
import zlib
from pathlib import Path

from parity_cache import require
from playtest.calls import parse
from playtest.vfs import layered_files


CASES = {"mod": ("archive", "mod"), "archive": ("mod", "archive")}


def seven(value):
    for extra in range(8):
        if value < 1 << (7 + 7 * extra):
            first = (0xff << (8 - extra)) & 0xff
            return bytes((first | (value >> (8 * extra)),)) + value.to_bytes(8, "little")[:extra]
    return b"\xff" + value.to_bytes(8, "little")


def jpc(entries):
    # Ein Copy-Ordner ohne Zeitstempel. Siehe generate_vfs_fixtures.py in der Engine.
    contents = b"".join(entries.values())
    size = seven(len(contents))
    count = seven(len(entries))
    pack = b"\x06\x00\x01\x09" + size + b"\x00"
    unpack = b"\x07\x0b\x01\x00\x01\x01\x00\x0c" + size + b"\x00"
    streams = b"\x08\x0d" + count + b"\x09"
    streams += b"".join(seven(len(blob)) for blob in list(entries.values())[:-1])
    streams += b"\x0a\x01" + b"".join(struct.pack("<I", zlib.crc32(blob)) for blob in entries.values()) + b"\x00"
    names = b"\x00" + b"".join((name + "\0").encode("utf-16le") for name in entries)
    files = b"\x05" + count + b"\x11" + seven(len(names)) + names + b"\x00"
    header = b"\x01\x04" + pack + unpack + streams + b"\x00" + files + b"\x00"
    start = struct.pack("<QQI", len(contents), len(header), zlib.crc32(header))
    return b"7z\xbc\xaf\x27\x1c\x00\x04" + struct.pack("<I", zlib.crc32(start)) + start + contents + header


def chunk(name, data):
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))


def png(raw, kind, palette, offsets, width=4):
    stride = width * {2: 3, 3: 1, 6: 4}[kind]
    assert len(raw) % stride == 0
    header = struct.pack(">IIBBBBB", width, len(raw) // stride, 8, kind, 0, 0, 0)
    rows = b"".join(b"\0" + raw[start:start + stride] for start in range(0, len(raw), stride))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + (chunk(b"PLTE", palette) if kind == 3 else b"")
            + chunk(b"oFFs", struct.pack(">iiB", *offsets, 0))
            + chunk(b"IDAT", zlib.compress(rows, 0)) + chunk(b"IEND", b""))


def files(layer):
    mod = layer == "mod"
    palette = bytes.fromhex("000000 ff0000 00ff00 0000ff " + ("00ffff" if mod else "ffff00")) + bytes(251 * 3)
    pixels = bytes((0, 4, 1, 0, 2, 0, 3, 3) if mod else (1, 1, 0, 4, 3, 2, 4, 0))
    offsets = (-7, 9) if mod else (10, -13)
    header = bytearray(64)
    struct.pack_into("<4sIIIIHHIHBBB", header, 0, b"STCI", 8, 8, 0, 8, 2, 4, 256, 0, 8, 8, 8)
    header[44] = 8
    sti = bytes(header) + palette + pixels[::-1]
    backup_stream = bytes.fromhex("04 03 02 01 04 00 04 01 04 02 03 00")
    struct.pack_into("<I", header, 8, len(backup_stream))
    struct.pack_into("<I", header, 16, 8 | 32)
    struct.pack_into("<H", header, 28, 1)
    backup = (bytes(header) + palette + struct.pack("<IIhhHH", 0, len(backup_stream), -1, 2, 2, 4)
              + backup_stream)
    indexed = png(pixels, 3, palette, offsets)
    rgb = bytes.fromhex("000000 010101 ff0000 00ff00 0000ff ffffff 4070bc") + palette[12:15]
    rgb_file = png(rgb, 2, palette, offsets)
    rgba = b"".join(rgb[i:i+3] + bytes((i * 11,)) for i in range(0, len(rgb), 3))
    alpha = png(rgba, 6, palette, offsets)
    xml = (b'<ImageData><SubImage index="0"><offset x="21" y="-22"/></SubImage>'
           b'<SubImage index="1"><AuxObjectData><ubNumberOfFrames>2</ubNumberOfFrames>'
           b'</AuxObjectData></SubImage><SubImage index="2"><offset y="27"/></SubImage></ImageData>')
    frames = {"10.png": png(b"\x03", 3, palette, (-3, 4), 1), "0.png": indexed,
              "2.png": png(b"\x02", 3, palette, (5, -6), 1), "app.xml": xml}
    collection = jpc(frames)
    damaged_palette = b"\xff" * 768
    damaged = {**frames, "0.png": png(b"\x03" * 8, 3, damaged_palette, (1, -2)),
               "2.png": png(b"\x04", 3, damaged_palette, (2, -3), 1)}
    single = jpc({"0.png": indexed})
    yield "Images/wahl.sti", sti
    yield "Images/wahl.png", indexed
    yield "Images/wahl.jpc.7z", collection
    yield "Images/ohne.sti", backup
    yield "Images/rgb.png", rgb_file
    yield "Images/alpha.png", alpha
    yield "Images/einzel.jpc.7z", single
    yield "Images/rgb.jpc.7z", jpc({"0.png": rgb_file})
    yield "Images/alpha.jpc.7z", jpc({"0.png": alpha})
    for source in CASES:
        yield f"Images/nur_{source}.sti", sti
        if source == layer:
            yield f"Images/nur_{source}.png", indexed
            yield f"Images/nur_{source}.jpc.7z", single
        yield f"Images/defekt_{source}.sti", backup
        bad = png(b"\x03" * 8, 3, damaged_palette, (32768, 0))
        yield f"Images/defekt_{source}.png", bad if source == layer else indexed
        yield f"Images/defekt_{source}.jpc.7z", jpc(damaged) if source == layer else collection


def fixtures(root, order):
    return layered_files(root, order, files("mod"), files("archive"), "images", b"PNG and JPC")


def rgb565(r, g, b):
    packed = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
    return struct.pack("<H", packed or int(bool(r or g or b)))


def parts(layer, kind):
    mod = layer == "mod"
    colors = [(0, 0, 0), (255, 0, 0), (0, 255, 0), (0, 0, 255),
              (0, 255, 255) if mod else (255, 255, 0)]
    palette = b"".join(bytes((*rgb, 0)) for rgb in colors) + bytes(251 * 4)
    indices = [0, 4, 1, 0, 2, 0, 3, 3] if mod else [1, 1, 0, 4, 3, 2, 4, 0]
    offset = (-7, 9) if mod else (10, -13)
    app = b""
    objects = []
    if kind == "sti":
        content = bytes(indices[::-1])
        display = b"".join(rgb565(*colors[x]) for x in content)
        depth = 8
    elif kind == "backup":
        depth = 8
        content = bytes.fromhex("04 03 02 01 04 00 04 01 04 02 03 00")
        objects = [(0, 12, -1, 2, 4, 2)]
        display = b"".join(rgb565(*colors[x]) for x in (3, 2, 1, 4, 1, 4, 2, 3))
    elif kind in ("indexed", "frames"):
        depth = 8
        content = bytes.fromhex("81 02 04 01 81 00 01 02 81 02 03 03 00" if mod else
                                "02 01 01 81 01 04 00 03 03 02 04 81 00")
        display = b"".join(rgb565(*colors[x]) for x in indices)
        objects = [(0, len(content), *offset, 4, 2)]
        if kind == "frames":
            objects = [(0, len(content), 21, -22, 4, 2), (len(content), 3, 5, -6, 1, 1),
                       (len(content) + 3, 3, 0, 27, 1, 1)]
            content += bytes.fromhex("01 02 00 01 03 00")
            app = bytes(24) + b"\x02" + bytes(23)
            display = b""
    else:
        palette = b""
        rgb = [(0, 0, 0), (1, 1, 1), *colors[1:4], (255, 255, 255), (64, 112, 188), colors[4]]
        if kind == "rgb":
            depth = 16
            display = content = b"".join(rgb565(*color) for color in rgb)
        else:
            assert kind == "alpha"
            depth = 32
            content = b"".join(bytes((*color, i * 33)) for i, color in enumerate(rgb))
            display = b"".join(rgb565(*(v * i * 33 // 255 for v in color)) for i, color in enumerate(rgb))
        objects = [(0, len(content), *offset, 4, 2)]
    frames = b"".join(struct.pack("<IIhhHH", *item) for item in objects)
    return depth, palette, content, frames, app, display


def image(name, kind, layer, mask=28):
    depth, palette, data, frames, app, _ = parts(layer, kind)
    reader = 4 if name.endswith(".sti") else 16 if name.endswith(".png") else 32
    width, height = (640, 480) if kind == "frames" else (4, 2)
    if not mask & 4:
        palette = b""
    if not mask & 8:
        data = frames = b""
    if not mask & 16:
        app = b""
    flags = 4 * bool(palette) | 8 * bool(data) | 16 * bool(app) | 2 * bool(frames and depth == 8)
    fields = struct.pack("<IHHBHHII", reader, width, height, depth, flags, len(frames) // 16, len(data), len(app))
    return ("Images\\" + name + "\0").encode() + fields + palette + data + frames + app


def surface(kind, layer):
    display = parts(layer, kind)[-1]
    if not display:
        return b""
    return display[:8] + bytes([0xa5]) * 8 + display[8:] + bytes([0xa5]) * 8


def video_object(name, kind, layer):
    depth, palette, data, frames, _, _ = parts(layer, kind)
    if depth == 8:
        colors = b"".join(rgb565(*palette[i:i+3]) for i in range(0, len(palette), 4))
        payload = palette + colors + data + frames
    else:
        payload = frames[8:12] + data
    return bytes([depth]) + ("Images\\" + name + "\0").encode() + payload


def blocks(winner):
    source = {layer: dict(files(layer)) for layer in CASES}
    for ext in ("sti", "png", "jpc.7z"):
        for layer in ("mod", "archive", winner):
            yield source[layer]["Images/wahl." + ext]
    yield image("wahl.sti", "sti", winner)
    yield image("wahl.jpc.7z", "frames", winner)
    direct = [("rgb.png", "rgb"), ("alpha.png", "alpha"), ("einzel.jpc.7z", "indexed"),
              ("rgb.jpc.7z", "rgb"), ("alpha.jpc.7z", "alpha")]
    for mask in range(0, 32, 4):
        yield image("wahl.png", "indexed", winner, mask)
        yield image("wahl.jpc.7z", "frames", winner, mask)
        for name, kind in direct:
            yield image(name, kind, winner, mask)
    yield from (b"", b"", image("ohne.sti", "backup", winner), image("ohne.sti", "backup", winner))
    yield from (b"", b"")
    yield from [video_object("ohne.sti", "backup", winner)] * 2
    yield from (b"", b"")
    yield from [surface("backup", winner)] * 2
    yield surface("indexed", winner)
    yield b""
    yield video_object("wahl.png", "indexed", winner)
    yield video_object("wahl.jpc.7z", "frames", winner)
    for name, kind in direct:
        yield surface(kind, winner)
        yield video_object(name, kind, winner)
    for layer in CASES:
        yield image(f"nur_{layer}.png", "indexed", layer)
        yield image(f"nur_{layer}.jpc.7z", "indexed", layer)
        yield surface("indexed", layer)
        stem = f"defekt_{layer}"
        yield image(stem + ".sti", "backup", winner)
        if layer == winner:
            yield from [b""] * 6
            yield image(stem + ".png", "indexed", winner)
            yield image(stem + ".jpc.7z", "frames", winner)
        else:
            for mask in (0, 28):
                yield image(stem + ".png", "indexed", winner, mask)
                yield image(stem + ".jpc.7z", "frames", winner, mask)
            yield surface("indexed", winner)
            yield video_object(stem + ".jpc.7z", "frames", winner)


def expected(winner):
    return b"".join(struct.pack("<I", len(blob)) + blob for blob in blocks(winner))


OUTPUT = b"images=70 rejected=6 surfaces=11 objects=10\n"
REFERENCE = {
    "mod": (56186, "3be51fc64b0c253a7f99b41a1bb0f9ec890db7afbf2d567ed39854e1a1e4ad73"),
    "archive": (56174, "91c4add302de010879f013f7a30085073cc461ba41cb6cd91a5e469debf7bf61"),
}


def verify(winner, data):
    checksum = hashlib.sha256(data).hexdigest()
    require((len(data), checksum) == REFERENCE[winner], "Abweichung vom ursprünglichen PNG-/JPC-Lader")
    require(data == expected(winner), "Abweichung vom unabhängigen PNG-/JPC-Modell")
    return checksum


def check_backend(link, side):
    files = [p for p in link.inputs if isinstance(p, Path)]
    active = side == "rust"
    require(sum(p.name == "libja2_png_ffi.a" for p in files) == int(active), "Falsche PNG-Bibliothek")
    obj = link.one("/sgp/PngLoader.cpp.o")
    refs = link.run(link.prefix + "png-ref", ["nm", "-u", obj]).decode().splitlines()
    actual = {line.split()[-1] for line in refs if "ja2_png_" in line}
    wanted = {name for name in expected_calls(side) if name.startswith("ja2_png_")}
    require(actual == wanted, "Falsche PNG-Verweise im Spielobjekt")


def expected_calls(side):
    if side == "reference":
        return {}
    calls = {"ja2_slf_decode_header": (1, 0), "ja2_slf_decode_entry": (19, 0),
             "ja2_blt_surface_image": (11, 0)}
    if side == "rust":
        calls.update(ja2_png_header=(131, 0), ja2_png_offsets=(131, 4), ja2_png_frame=(114, 0))
    return calls


def verify_calls(side, raw):
    wanted = expected_calls(side)
    counts = parse(raw, wanted.keys())
    actual = {key: (row["aufrufe"], row["status_abweichend"]) for key, row in counts.items()}
    require(actual == wanted, f"Falsche Aufrufe im PNG-/JPC-Vergleich für {side} {actual}")
    return actual
