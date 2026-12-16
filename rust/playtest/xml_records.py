"""Vollständige Datensätze, Teilübersetzungen und Verbrauch von Hinweisen und Stimmen."""

import hashlib
import struct
from parity_cache import require


TAGS = {"base": "std", "user": "usr", "mod": "los", "archive": "slf"}


def base_files(layer):
    tag = TAGS[layer]
    texts = "".join(f"<szText{i}>Feld{i}-{tag}</szText{i}>" for i in range(10))
    return {
        "Data/events.xml": (
            f"<CAMPAIGNSTATSEVENTS><EVENT><uiIndex>65537</uiIndex><usCityTaken>259</usCityTaken>{texts}"
            "<szText4>ü</szText4></EVENT><EVENT><uiIndex>19</uiIndex><szText2>Extra</szText2></EVENT>"
            "</CAMPAIGNSTATSEVENTS>"),
        "Data/hints.xml": (
            f"<LOADSCREENHINTS><LOADSCREENHINT><uiIndex>1</uiIndex><szName>Hinweis-{tag}</szName>"
            "<lore>1</lore><lore>0</lore><covertops>257</covertops><keybind>256</keybind></LOADSCREENHINT>"
            "<LOADSCREENHINT><uiIndex>2</uiIndex><szName>Zweiter</szName><szName>B</szName>"
            "<items>1</items></LOADSCREENHINT></LOADSCREENHINTS>"),
        "Data/alumni.xml": (
            f"<OLD_MERC><MERC><uiIndex>256</uiIndex><FaceID>65535</FaceID><Name>Name-{tag}</Name>"
            f"<NickName>Kurz-{tag}</NickName><Bio>Lang-{tag}</Bio></MERC>"
            "<MERC><uiIndex>254</uiIndex><Name>Andere</Name><FaceID>42</FaceID></MERC></OLD_MERC>"),
        "Data/voices.xml": (
            "<IMPVOICELIST><VOICE><voiceset>65543</voiceset><bSex>1</bSex>"
            f"<szVoiceSetName>Erste-{tag}</szVoiceSetName></VOICE>"
            "<VOICE><voiceset>8</voiceset><bSex>0</bSex><szVoiceSetName>M</szVoiceSetName></VOICE>"
            "<VOICE><bSex>2</bSex></VOICE><VOICE><voiceset>9</voiceset><bSex>1</bSex>"
            "<szVoiceSetName>Ö</szVoiceSetName></VOICE></IMPVOICELIST>"),
    }


def translations():
    return {
        "Data/DE.events.xml": (
            "<CAMPAIGNSTATSEVENTS><EVENT><uiIndex>19</uiIndex><usCityTaken>8</usCityTaken>"
            "<szText1>Übersetzt</szText1></EVENT><EVENT><uiIndex>1</uiIndex>"
            "<szText9>Neu</szText9></EVENT></CAMPAIGNSTATSEVENTS>"),
        "Data/DE.hints.xml": (
            "<LOADSCREENHINTS><LOADSCREENHINT><uiIndex>2</uiIndex><szName>Neu!</szName></LOADSCREENHINT>"
            "<LOADSCREENHINT><uiIndex>1</uiIndex><food>1</food></LOADSCREENHINT></LOADSCREENHINTS>"),
        "Data/DE.alumni.xml": (
            "<OLD_MERC><MERC><uiIndex>254</uiIndex><NickName>X</NickName><FaceID>1</FaceID></MERC>"
            "<MERC><uiIndex>0</uiIndex><Name>Ö</Name></MERC></OLD_MERC>"),
    }


def files(layer, overlay=False):
    data = translations() if overlay else base_files(layer)
    return [(name, text.encode()) for name, text in data.items()]


def field(units, *values):
    data = bytearray(units * 4)
    for value in values:
        encoded = (value + "\0").encode("utf-32-le")
        require(len(encoded) <= len(data), "Zu langes Testfeld")
        data[:len(encoded)] = encoded
    return bytes(data)


def expected(winner):
    tag = TAGS[winner]
    campaigns = [bytes(2 + 10 * 300 * 4 + 1)] * 20
    hints = [bytes(2 + 190 * 4 + 4 + 1)] * 1000
    alumni = [bytes(1 + (160 + 160 + 1120) * 4 + 2 + 1)] * 255
    woman = field(20, "Erste-" + tag)
    man = field(20, "Erste-" + tag, "M")
    other = field(20, "Erste-" + tag, "M", "Ö")
    voices = [(woman, 7, 1), (man, 8, 0), (man, 8, 2), (other, 9, 1)]
    array = b"".join(text + struct.pack("<HBB", number, sex, 1) for text, number, sex in voices)
    states = []
    for overlay in (False, True):
        for index in (1, 19):
            texts = []
            for n in range(10):
                values = [f"Feld{n}-{tag}"] if index == 1 else ["Extra" if n == 2 else ""]
                if index == 1 and n == 4:
                    values.append("ü")
                if overlay:
                    values.append("Übersetzt" if n == 1 else "Neu" if index == 1 and n == 9 else "")
                texts.append(field(300, *values))
            stored_index = 6 if overlay and index == 19 else index
            campaigns[index] = struct.pack("<H", stored_index) + b"".join(texts) + bytes((3 if index == 1 else 0,))
        for index in (1, 2):
            values = ["Hinweis-" + tag] if index == 1 else ["Zweiter", "B"]
            if overlay:
                values.append("Neu!")
            stored_index = 37 if overlay and index == 2 else index
            hints[index] = (struct.pack("<H", stored_index) + field(190, *values)
                            + struct.pack("<IB", 257 if index == 1 else 4, int(overlay and index == 2)))
        for index in (0, 254):
            nickname = ["Kurz-" + tag]
            name = ["Name-" + tag if index == 0 else "Andere"]
            bio = ["Lang-" + tag]
            if overlay:
                nickname.append("X")
                name.append("Ö" if index == 0 else "")
                bio.append("")
            stored_index = 8 if overlay and index == 254 else index
            alumni[index] = (bytes((stored_index,)) + field(160, *nickname) + field(160, *name)
                             + field(1120, *bio) + struct.pack("<hB", -1 if index == 0 else 42, int(index == 254)))
        states.append(b"".join(campaigns + hints) + struct.pack("<H", 1 if overlay else 2) + b"".join(alumni) + array)
    for i in (1, 3, 0, 1):
        states.append(struct.pack("<iH", i, voices[i][1]) + voices[i][0])
    states.append(field(190, "Hinweis-" + tag, "Neu!"))
    return b"".join(states)


def verify(winner, actual):
    wanted = expected(winner)
    require(len(actual) == len(wanted), f"XML-Datensätze haben {len(actual)} statt {len(wanted)} Bytes")
    if actual != wanted:
        for start in range(0, len(wanted), 4096):
            left, right = actual[start:start + 4096], wanted[start:start + 4096]
            if left != right:
                delta = next(i for i, (a, b) in enumerate(zip(left, right)) if a != b)
                raise RuntimeError(f"XML-Datensätze oder Verbraucher für {winner} ab Byte {start + delta}")
    return hashlib.sha256(actual).hexdigest()
