"""Feste Sollwerte für Briefing, Sicherung und Versandziele über alle VFS-Schichten."""

import hashlib
import struct

LAYERS = {"base": ("abc", 11), "mod": ("mod", 22), "archive": ("slf", 33), "user": ("usr", 44)}
BRIEFING = "TableData/BriefingRoom/"
SHIPPING = "TableData/Map/"


def files(layer, overlay=False):
    key, value = LAYERS[layer]
    if overlay:
        brief = ("<DATA><uiIndex>1019</uiIndex><Name>Ä</Name><Hidden>0</Hidden>"
                 "<MaxPages>99</MaxPages><NextMission>91</NextMission></DATA>")
        postal = ("<DESTINATION><uiIndex>2</uiIndex><name>Ö</name>"
                  "<ubMapX>99</ubMapX><sGridNo>91</sGridNo></DESTINATION>")
    else:
        brief = (f"<DATA><uiIndex>0</uiIndex><Name>Raum-{key}</Name><Hidden>256</Hidden>"
                 f"<MaxPages>012</MaxPages><MaxImages>-3</MaxImages><ImagePositionX>{value}</ImagePositionX>"
                 "<ImagePositionY>0x11</ImagePositionY><NextMission>-7</NextMission></DATA>"
                 f"<DATA><uiIndex>0X3FB</uiIndex><Name>Ende-{key}</Name><Hidden>1</Hidden>"
                 "<ignored><MaxPages>30</MaxPages></ignored><SecretCode>x</SecretCode></DATA>")
        postal = (f"<DESTINATION><uiIndex>258</uiIndex><name>Ziel-{key}</name><ubMapX>{value}</ubMapX>"
                  "<ubMapY>010</ubMapY><ubMapZ>257</ubMapZ><sGridNo>12tail</sGridNo></DESTINATION>"
                  "<DESTINATION><uiIndex>2</uiIndex><name>Zweit</name></DESTINATION>"
                  "<DESTINATION><uiIndex>7</uiIndex><ubMapY>4</ubMapY><sGridNo>-1</sGridNo></DESTINATION>")
    language = "German." if overlay else ""
    yield BRIEFING + language + "BriefingRoom.xml", f"<BRIEFINGROOM>{brief}</BRIEFINGROOM>".encode()
    yield SHIPPING + language + "ShippingDestinations.xml", f"<DESTINATIONLIST>{postal}</DESTINATIONLIST>".encode()


def expected(winner):
    key, value = LAYERS[winner]

    def word(v):
        return struct.pack("<I", v & 0xffffffff)

    def wide(text):
        return (text + "\0").encode("utf-32le")

    def snapshot(localized):
        table = bytearray()
        backup = bytearray()
        for index in range(1020):
            active = index in (0, 1019)
            name = wide(("Raum-" if not index else "Ende-") + key) if active else b""
            if localized and index == 1019:
                name = wide("Ä") + name[len(wide("Ä")):]
            name = name.ljust(640, b"\0")
            idx = word(index if active else 0)
            flag = bytes([index == 0])
            visible = bytes([index & 1])
            check = word(index + 41)
            next_mission = word(-7 if active else 0)
            xy = word(value if active else 0) + word(index+1) + bytes(8)
            xy += word(17 if active else 0) + bytes(12)
            table += idx + name + flag + xy + word(10 if active else 0) + word(-3 if active else 0)
            table += visible + wide("code").ljust(4480, b"\0") + next_mission + idx + check
            backup += idx + flag + visible + idx + next_mission + check
        for ident, (idx, x, y, z, grid, label) in enumerate((
            (2, value, 10, 1, 12, "Ö" if localized else "Ziel-"+key),
            (2, 0, 0, 0, 0, "Zweit"), (7, 0, 4, 0, -1, "")), 1):
            table += struct.pack("<HIBBBI", ident, idx, x, y, z, grid & 0xffffffff)
            table += word(len(label)) + wide(label)
        return table + backup
    return bytes(snapshot(False) + snapshot(True))


def verify(winner, data):
    wanted = expected(winner)
    if data != wanted:
        offset = next((i for i, (a, b) in enumerate(zip(data, wanted)) if a != b), min(len(data), len(wanted)))
        raise RuntimeError(f"Briefing oder Versandziele bei {winner} ab Byte {offset} unterschiedlich")
    return hashlib.sha256(data).hexdigest()
