"""Private A9-Probe mit abgefangenen Tonaufträgen und echten Sichtbarkeitswerten."""

from struct import Struct

from parity_cache import require
from playtest.calls import ACTION_FIELDS

_SLOTS = "ja2_audio_slots"
_EMITTER = "ja2_audio_emitter"
_PACKET = Struct("<36I4s")
_BASE = 0x80000010


def verify(data, prior=None):
    require(len(data) > _PACKET.size, "Abgeschnittene Quellenprobe")
    raw = data[-_PACKET.size:]
    require(prior is None or raw == prior, "Unterschiedliche Quellenprobe")
    *words, tag = _PACKET.unpack(raw)
    actual = list(zip(words[::3], words[1::3], words[2::3]))
    volumes = [10, 83, 5]
    expected = [(1, _BASE + i, int(i == 2)) for i in range(3)]
    for i, volume in enumerate(volumes):
        expected.extend(((2, _BASE + i, volume), (3, _BASE + i, 128)))
    expected.extend((4, _BASE + i, 0) for i in (2, 1, 0))
    require(tag == b"SRC1" and actual == expected, "Falsche Folge von Tonaufträgen")
    return data[:-_PACKET.size], raw, dict(bytes=len(raw), auftraege=len(expected), pegel=volumes)


def check_calls(counts, *, sources, sector):
    natural = {}
    for key, extra in ((_SLOTS, (3, 3, 1, 1)), (_EMITTER, (3, 3, 1, 3, 3, 3))):
        row = counts.get(key, {})
        fields = ACTION_FIELDS[key]
        require(row.keys() == {"aufrufe", "status_abweichend", *fields}
                and all(type(n) is int and n >= 0 for n in row.values()) and not row["status_abweichend"]
                and row["aufrufe"] == sum(row[k] for k in fields), "Unvollständige Prüfung der Tonquellen")
        for field, delta in zip(fields, extra, strict=True):
            natural[field] = row[field] - (delta if sources else 0)
    require(min(natural.values()) >= 0 and (not sector or natural["ein"] > 0),
            "Fehlende Aktivierung oder unvollständige Quellenprobe")
    return natural
