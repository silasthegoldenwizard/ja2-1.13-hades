"""Prüft den Startbildabschnitt des EN-Profils."""

from parity_cache import require
from .calls import ACTION_FIELDS

TRACE_LIMIT = 48 * 1024**2
_PITCH = 2568
_HEIGHT = 720
_VISIBLE = 1280 * 2
_FRAME = _PITCH * _HEIGHT
_PADDING = bytes(_PITCH - _VISIBLE)
_ZERO_ROW = bytes(_VISIBLE)


def verify(data, prior=None, *, enabled):
    require(type(data) is bytes and len(data) <= TRACE_LIMIT,
            "Ungültige Eingabedaten")
    require(prior is None or type(prior) is bytes, "Ungültige Vergleichsdaten")
    require(type(enabled) is bool, "Ungültiger Intro-Schalter")
    require(data[:1] == b"\x03", "Falsche Protokollversion")

    view = memoryview(data)
    logos = 1 if enabled else 2
    offset = 1
    first_logo = None
    for tag in (4,) + (5,) * logos:
        start = offset + 5
        require(start <= len(view), "Paketkopf zu kurz")
        require(view[offset] == tag, "Falsche Paketfolge")
        require(int.from_bytes(view[offset + 1:start], "little") == _PITCH,
                "Falscher Pitch")
        offset = start + _FRAME
        require(offset <= len(view), "Framebuffer zu kurz")
        frame = view[start:offset]

        if tag == 4:
            require(data.count(b"\x00", start, offset) == _FRAME,
                    "Startfläche nicht schwarz")
        elif first_logo is not None:
            require(frame == first_logo, "Logobilder ungleich")
        else:
            first_logo = frame
            has_zero = has_color = False
            for row in range(0, _FRAME, _PITCH):
                end = row + _VISIBLE
                require(frame[end:row + _PITCH] == _PADDING,
                        "Logo-Padding nicht null")
                if not has_zero:
                    has_zero = 0 in frame[row:end].cast("H")
                if not has_color:
                    has_color = frame[row:end] != _ZERO_ROW
            require(has_zero and has_color, "Logo ohne schwarze oder farbige Pixel")

    require(offset == len(view) or view[offset] not in (4, 5),
            "Zusätzliches Startbildpaket")
    if prior is not None:
        require(view[:offset] == memoryview(prior)[:offset],
                "Startbildbytes weichen vom Vergleich ab")
    return dict(logos=logos, bytes=(1 + logos) * _FRAME,
                padding=(1 + logos) * _HEIGHT * len(_PADDING)), offset


def check_calls(counts, summary):
    logos = summary["logos"]
    require(type(logos) is int and logos in (1, 2), "Ungültige Logoanzahl")
    expected = {
        "ja2_platform_splash": dict(
            beginn=0, leeren=1, hinweis=0, warten=0, bild=0, anzeigen=1, ende=1),
        "ja2_platform_logo": dict(
            beginn=0, primaer=logos, ersatz=0, zeichnen=logos, fehler=0, ende=logos),
    }
    for name, actions in expected.items():
        fields = ACTION_FIELDS[name]
        require(set(fields) == actions.keys(), f"{name}: falsche Aktionsfelder")
        record = counts.get(name)
        require(isinstance(record, dict), f"{name}: Zähler fehlen")
        targets = dict(actions, status_abweichend=0,
                       aufrufe=sum(actions[field] for field in fields))
        for field, target in targets.items():
            value = record.get(field)
            require(type(value) is int and value == target, f"{name}: falscher Wert für {field}")
