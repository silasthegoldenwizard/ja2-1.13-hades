"""Prüft Geometrie, Farbfüllungen und Musikabfragen der Ladebalken bei 1280 × 720."""
import math
import struct

from parity_cache import require


_EINHEIT = struct.unpack(">f", struct.pack(">f", 0.01))[0]


def _wort(wert):
    return int.from_bytes(struct.pack(">d", wert), "big")


def _bereich(wort):
    require(wort < 2**64, "Bereichswort passt nicht in u64")
    wert = struct.unpack(">d", wort.to_bytes(8, "big"))[0]
    require(0 <= wert <= 65535 * _EINHEIT, "Bereichswert außerhalb u16")
    n = round(wert / _EINHEIT)
    require(wort == _wort(n * _EINHEIT), "Bereichswort nicht exakt codiert")
    return wert


def _runden(wert):
    bruch, ganz = math.modf(wert)
    return int(ganz) + int(bruch >= 0.5) - int(bruch <= -0.5)


def _kanonisch(zeile):
    require(
        isinstance(zeile, list)
        and len(zeile) == 15
        and all(type(n) is int and n >= 0 for n in zeile),
        "Unvollständige oder ungültige Zeile für den Ladebalken",
    )
    require(zeile[13] in (0, 1), "Ungültiger Pollwert")
    return zeile[:13] + [0, zeile[14]]


def verify(rows, previous, *, sector):
    require(isinstance(rows, list), "Zeilen müssen eine Liste sein")
    kanonisch = []
    summary = dict(erzeugt=0, entfernt=0, zeichnen=0, musik=0, bytes=0)
    links = set()
    rechteck = None
    letztes_wort = 0

    for zeile in rows:
        kanonisch.append(_kanonisch(zeile))
        (kind, left, top, right, bottom, startbits, endbits, lastbits,
         percentage, fill_right, color, byte_count, success, poll, reset) = zeile
        require(kind in (1, 2, 3), "Unbekannte Ereignisart")

        if kind != 2:
            require(not any(zeile[8:14]), "Renderfelder ohne Render")
        require(reset in ((0, 1) if kind == 1 else (0,)), "Ungültiger Resetwert")

        if kind == 3 and rechteck is None:
            require(not any(zeile[1:]), "Remove ohne Balken muss leer sein")
            summary["entfernt"] += 1
            continue

        require(0 <= left < right <= 1280 and (top, bottom) == (641, 665),
                "Ungültiges Rechteck für 1280x720")
        aktuelle_grenzen = (left, top, right, bottom)
        start, ende = _bereich(startbits), _bereich(endbits)

        if kind == 1:
            require((startbits, endbits, lastbits) == (0, _wort(100 * _EINHEIT), 0),
                    "Falscher Anfangszustand")
            rechteck, letztes_wort = aktuelle_grenzen, 0
            summary["erzeugt"] += 1
            links.add(left)
            continue

        require(rechteck is not None, "Render ohne aktiven Balken")
        require(aktuelle_grenzen == rechteck, "Rechteck des Balkens verändert")

        if kind == 3:
            require(lastbits == letztes_wort, "Remove verändert last")
            rechteck = None
            summary["entfernt"] += 1
            continue

        require(percentage < 2**32 and color < 2**16, "Ungültiges u32 oder RGB565")
        actual = start + (ende - start) * percentage * 0.01
        last_int = _runden(actual * 100)
        require(-(2**31) <= last_int < 2**31, "Gerundetes last passt nicht in i32")
        require(lastbits == _wort(last_int * 0.01), "Falsches last-Wort")

        rand = left + _runden(actual * (right - left))
        require(-(2**31) <= rand < 2**31, "Gerundeter Füllrand passt nicht in i32")
        fuellrand = min(right, max(left, rand))
        erfolgreich = int(fuellrand > left)
        anzahl_bytes = (fuellrand - left) * (bottom - top) * 2
        require(fill_right == fuellrand, "Falscher Füllrand")
        require(success == erfolgreich, "Falscher Erfolgswert")
        require(byte_count == anzahl_bytes, "Falsche Bytezahl")

        letztes_wort = lastbits
        summary["zeichnen"] += 1
        summary["musik"] += poll
        summary["bytes"] += anzahl_bytes

    require(rechteck is None, "Am Ende ist noch ein Balken aktiv")
    if sector:
        require(summary["erzeugt"] > 0 and summary["bytes"] > 0,
                "Sektor braucht eine Erzeugung und eine erfolgreiche Füllung")
    if previous is not None:
        require(isinstance(previous, list), "Vergleichszeilen müssen eine Liste sein")
        require(kanonisch == [_kanonisch(zeile) for zeile in previous],
                "Protokolle unterscheiden sich außerhalb des Pollfelds")
    summary["links"] = sorted(links)
    return kanonisch, summary


def check_calls(counts, summary):
    require(isinstance(counts, dict), "Zähler müssen ein dict sein")

    def zahl(eintrag, feld):
        wert = eintrag.get(feld)
        require(type(wert) is int and wert >= 0, f"Ungültiges Zählerfeld {feld}")
        return wert

    aufrufe = {}
    for name in ("rect", "range", "offset", "title", "fill", "poll", "delay"):
        schluessel = "ja2_platform_progress_" + name
        eintrag = counts.get(schluessel)
        require(isinstance(eintrag, dict), f"Fehlender oder ungültiger Zähler {schluessel}")
        anzahl = aufrufe[name] = zahl(eintrag, "aufrufe")
        require(zahl(eintrag, "status_abweichend") == 0, f"Statusabweichung bei {name}")
        if name == "poll":
            musik, warten = zahl(eintrag, "musik"), zahl(eintrag, "warten")
            require(musik + warten == anzahl, "Poll-Teilsummen stimmen nicht")
            require(musik == summary["musik"], "Musikzähler stimmt nicht")
        if name == "delay":
            require(zahl(eintrag, "sofort") + zahl(eintrag, "pause") == anzahl,
                    "Delay-Teilsummen stimmen nicht")

    require(aufrufe["rect"] == summary["erzeugt"], "Rect-Zähler stimmt nicht")
    require(aufrufe["offset"] >= aufrufe["range"] >= aufrufe["rect"],
            "Zu wenige Range- oder Offset-Aufrufe")
    require(aufrufe["title"] == 0, "Unerwarteter Title-Aufruf")
    require(aufrufe["fill"] == aufrufe["poll"] == summary["zeichnen"],
            "Fill- oder Poll-Zähler stimmt nicht")
    require(aufrufe["delay"] == summary["entfernt"], "Delay-Zähler stimmt nicht")



def check_panel(counts, summary, hints=None):
    ereignisse = (
        "stopp", "hell", "dunkel", "mitte", "hintergrund", "titel",
        "wiederherstellen", "meldung", "hinweis", "fuellen", "rand", "innen",
        "innenfuellung", "bereich", "warteschlange", "ende", "ausgabe",
    )
    require(isinstance(counts, dict), "Zählerübersicht fehlt oder ist ungültig")
    require(isinstance(summary, dict), "Zeichenübersicht fehlt oder ist ungültig")

    def zeile(name):
        wert = counts.get(name)
        require(isinstance(wert, dict), f"Zählerzeile für {name} fehlt oder ist ungültig")
        return wert

    def zahl(daten, feld, gruppe):
        wert = daten.get(feld)
        require(type(wert) is int and wert >= 0,
                f"{feld} in {gruppe} muss eine nichtnegative ganze Zahl sein")
        return wert

    name = "ja2_platform_panel_paint"
    panel = zeile(name)
    aufrufe = zahl(panel, "aufrufe", name)
    require(zahl(panel, "status_abweichend", name) == 0, "Abweichender Panelstatus")
    werte = {feld: zahl(panel, feld, name) for feld in ereignisse}
    require(sum(werte.values()) == aufrufe, "Panelereignisse ergeben nicht die Aufrufzahl")

    for feld in ("hell", "dunkel", "mitte", "hintergrund", "titel", "meldung",
                 "wiederherstellen", "rand", "innen", "innenfuellung"):
        require(werte[feld] == 0, f"{feld} ist bei rahmenlosen Ladebalken nicht zulässig")

    fuellungen = zahl(summary, "zeichnen", "Zeichenübersicht")
    for feld in ("fuellen", "bereich", "warteschlange", "ende", "ausgabe"):
        require(werte[feld] == fuellungen, f"{feld} passt nicht zur Zahl der Füllaufrufe")

    name = "ja2_platform_progress_range"
    bereichsaufrufe = zahl(zeile(name), "aufrufe", name)
    require(werte["stopp"] + werte["hinweis"] == bereichsaufrufe,
            "Stopps und Hinweise ergeben nicht die Zahl der Bereichsaufrufe")
    if hints is not None:
        require(type(hints) is int and hints > 0, "Hinweisnachweis muss eine positive Zeilenzahl sein")
        require(werte["hinweis"] == hints, "Hinweiszahl weicht vom unabhängigen Nachweis ab")

    name = "ja2_platform_panel_shades"
    schatten = zeile(name)
    for feld in ("status_abweichend", "aufrufe"):
        require(zahl(schatten, feld, name) == 0, f"{feld} in {name} muss null sein")
