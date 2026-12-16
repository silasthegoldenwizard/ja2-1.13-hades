"""Optionale A9-Stichprobe und Zähler für Pegel und Richtungen."""

from struct import Struct

from parity_cache import require
from playtest.calls import ACTION_FIELDS

_GAIN = "ja2_audio_gain"
_SPACE = "ja2_audio_space"
_POINTS = 81
_PACKET = Struct("<6I405I4s")


def verify(data, prior=None):
    require(len(data) > _PACKET.size, "A9-Tonprobe abgeschnitten")
    raw = data[-_PACKET.size:]
    require(prior is None or raw == prior, "Unterschiedliche A9-Tonprobe")
    width, height, speech, effects, a, b, *body, tag = _PACKET.unpack(raw)
    require(tag == b"AUD1" and 9 <= width <= 4096 and 9 <= height <= 4096, "Ungültiges Tonraster")
    require(speech <= 127 and effects <= 127 and a == (83 * speech + 63) // 127
            and b == (83 * effects + 63) // 127, "Abweichende Lautstärke")
    pans, levels, attenuated = set(), set(), set()
    for i in range(_POINTS):
        grid, direction, position, step, value = body[5 * i:5 * i + 5]
        row = (i // 9) * (height - 1) // 8
        col = (i % 9) * (width - 1) // 8
        require(grid == row * width + col, "Abweichende Kachel")
        require(direction == position and position in (0, 96, 128, 160, 255), "Ungültiges Panorama")
        require(step in (58, 83) and value <= 83, "Ungültige Dämpfung")
        pans.add(position)
        levels.add(step)
        attenuated.add(value)
    require({0, 255} <= pans and len(attenuated) >= 2, "Einseitige oder konstante Tonprobe")
    return data[:-_PACKET.size], raw, dict(punkte=_POINTS, bytes=len(raw), panorama=sorted(pans),
                                          stufen=sorted(levels), pegel=sorted(attenuated))


def check_calls(counts, *, points, sources=False):
    natural = {}
    for key in (_GAIN, _SPACE):
        row = counts.get(key, {})
        fields = ACTION_FIELDS[key]
        require(row.keys() == {"aufrufe", "status_abweichend", *fields}
                and all(type(n) is int and n >= 0 for n in row.values()) and not row["status_abweichend"]
                and row["aufrufe"] == sum(row[k] for k in fields), "Unvollständige Prüfung von Tonpegeln")
        for field in fields:
            extra = _POINTS if key == _SPACE else int(field.endswith("pegel"))
            natural[field] = row[field] - (extra if points else 0)
            if sources and field == "effektpegel":
                natural[field] -= 3
    require(min(natural.values()) >= 0 and natural["sprache"] and natural["effekte"],
            "Fehlende Lautstärkevorgaben oder Zusatzaufrufe")
    return natural
