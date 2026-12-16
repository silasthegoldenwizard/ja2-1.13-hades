"""Synthetische XML-Tabellen mit zwei Textfeldern für den Spiellink."""

import hashlib
import struct

from parity_cache import require


SCHEMAS = (
    ("Email/EmailMercAvailable.xml", "EMAIL_MERC_AVAILABLE", "EMAIL", "Subject", "Message"),
    ("Email/EmailMercLevelUp.xml", "EMAIL_MERC_LEVEL_UP", "EMAIL", "Subject", "Message"),
    ("Map/Minerals.xml", "MINERALS", "TYPE", "sNameType", "sMineral"),
)
ROW_BYTES = 6552
ROWS = 255
SLOTS = (7, 8, 254)


def files(origin, overlay=False):
    for kind, (filename, root, entry, first, second) in enumerate(SCHEMAS):
        parts = [f"<{root}>"]
        if overlay:
            parts.append(f"<{entry}><uiIndex>6</uiIndex></{entry}>")
        for index in SLOTS:
            if overlay and index == 8:
                continue
            parts.append(f"<{entry}><uiIndex>{index}</uiIndex>")
            if overlay:
                if index == 7 or kind != 1:
                    parts.append(f"<{first}>Ä{kind}-{index}</{first}>")
                if index == 7 or kind == 1:
                    parts.append(f"<{second}>Ö{kind}-{index}</{second}>")
            else:
                parts.append(f"<{first}>{origin}-{kind}-{index}-first-original</{first}>")
                parts.append(f"<{second}>{origin}-{kind}-{index}-second-original</{second}>")
            parts.append(f"</{entry}>")
        parts.append(f"</{root}>")
        if overlay:
            filename = filename.replace("/", "/German.")
        yield "TableData/" + filename, "".join(parts).encode()


def expected(winner):
    def field(code, units):
        return struct.pack("<I", code) * (units - 1) + bytes(4)

    out = bytearray()
    for i in range(ROWS):
        for kind in (0, 1):
            out.append(((0x91, 0xc3)[kind] + i) & 255)
            out += field(0x6000 + kind * 0x200 + i, 128)
            out += field(0x6100 + kind * 0x200 + i, 640)
        out += struct.pack("<IH", 0x91500000 + i, 0x2100 + i)
        out += field(0x6400 + i, 50)
        out += field(0x6500 + i, 50)
    require(len(out) == ROW_BYTES * ROWS, "Unerwartetes XML-Paarlayout")

    def replace(slot, offset, text):
        pos = ROW_BYTES * slot + offset
        data = (text + "\0").encode("utf-32-le")
        out[pos:pos + len(data)] = data

    fields = ((1, 513), (3074, 3586), (6152, 6352))
    for slot in SLOTS:
        for kind, (first, second) in enumerate(fields):
            replace(slot, first, f"{winner}-{kind}-{slot}-first-original")
            replace(slot, second, f"{winner}-{kind}-{slot}-second-original")
        struct.pack_into("<H", out, slot * ROW_BYTES + 6150, 0)
    base = bytes(out)

    # Zeile 6 beginnt ohne Textwerte aus der Basisdatei. In Zeile 254 gilt
    # der zuletzt in derselben Datei gelesene Wert des fehlenden Felds.
    for kind, (first, second) in enumerate(fields):
        replace(6, first, "")
        replace(6, second, "")
        replace(7, first, f"Ä{kind}-7")
        replace(7, second, f"Ö{kind}-7")
        replace(254, first, f"Ä{kind}-" + ("7" if kind == 1 else "254"))
        replace(254, second, f"Ö{kind}-" + ("254" if kind == 1 else "7"))
    struct.pack_into("<H", out, 7 * ROW_BYTES + 6150, 0x7f35)
    struct.pack_into("<H", out, 254 * ROW_BYTES + 6150, 0x539d)
    return base + out


def verify(winner, actual):
    target = expected(winner)
    require(len(actual) == len(target), f"XML-Paare haben {len(actual)} statt {len(target)} Bytes")
    if target != actual:
        for start in range(0, len(target), ROW_BYTES):
            wanted = target[start:start + ROW_BYTES]
            row = actual[start:start + ROW_BYTES]
            if row != wanted:
                step, slot = divmod(start // ROW_BYTES, ROWS)
                offset = next(i for i, (a, b) in enumerate(zip(wanted, row)) if a != b)
                raise RuntimeError(f"Abweichende XML-Paare für {winner} in Durchgang {step + 1}, "
                                   f"Zeile {slot}, Byte {offset}")
    return hashlib.sha256(actual).hexdigest()
