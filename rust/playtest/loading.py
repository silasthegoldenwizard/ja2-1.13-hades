"""Vergleicht Ladebildaufrufe und Bildflächen ausschließlich im Arbeitsspeicher."""
from struct import Struct

from parity_cache import require

from . import smkaudio, splash

LIMIT = splash.TRACE_LIMIT
_SICHTBAR = 1280 * 720 * 2
_GET = Struct("<hhhB")
_U16 = Struct("<H")
_SMK_BILD = Struct("<BHHI")
_SUFFIX = (
    b"", b"_960x540", b"_800x600", b"_1024x600", b"_1280x720",
    b"_1024x768", b"_1280x768", b"_1360x768", b"_1366x768", b"_1280x800",
    b"_1440x900", b"_1600x900", b"_1280x960", b"_1440x960", b"_1770x1000",
    b"_1280x1024", b"_1360x1024", b"_1600x1024", b"_1440x1050", b"_1680x1050",
    b"_1920x1080", b"_1600x1200", b"_1920x1200", b"_2560x1440", b"_2560x1600",
)
_EXTERN = {
    43: ("xml", "tag"), 44: ("xml", "nacht"), 45: ("heli", None),
    46: ("xml", "tag"), 47: ("xml", "nacht"), 48: ("lua", None),
}
_FELDER = {
    "id": "fertig start nochmal a9 terrain zufall gelandefehler tiefenfehler",
    "source": "fest heli lua xml",
    "field": "leer tag alternativ nacht",
    "candidate": "png sti",
}


_RECT = Struct("<HHIBiiii")
_F32 = Struct("<f")
_U32 = Struct("<I")


def _f32(x):
    return _F32.unpack(_F32.pack(x))[0]


def check_rect(data, expected_mode=None):
    require(type(data) in (bytes, bytearray) and len(data) == _RECT.size,
            "Ungültiger Rechteckdatensatz")
    w, h, bits, mode, left, top, right, bottom = _RECT.unpack(data)
    require(1 <= w <= 65535 and 1 <= h <= 65535, "Ungültige Bildgröße")
    require(mode in (0, 1, 2), "Ungültiger Modus")
    if expected_mode is not None:
        require(type(expected_mode) is int and mode == expected_mode,
                "Unerwarteter Modus")

    # Beide u16-Operanden sind exakt als f32 darstellbar.
    aspect = _f32(w / h)
    require(bits == _U32.unpack(_F32.pack(aspect))[0], "Falsches Aspektbitmuster")
    want_left = 0
    if mode == 1 or (mode == 2 and aspect > _f32(1280 / 720)):
        width = int(_f32(_f32(720 * aspect) + 0.5))
        delta = 1280 - width
        want_left = delta // 2 if delta >= 0 else -((-delta) // 2)
    require((left, top, right, bottom) == (want_left, 0, 1280 - want_left, 720),
            "Falsches Zielrechteck")
    return mode, left


def check_render(counts, n, modes):
    require(type(n) is int and n >= 0 and isinstance(modes, list)
            and len(modes) == n, "Ungültige Bildanzahl oder Modusliste")
    require(all(type(m) is int and m in (0, 1, 2) for m in modes),
            "Ungültiger Bildmodus")
    require(isinstance(counts, dict), "Ungültige Zählerdaten")
    expected = {
        "render": dict(aufrufe=6 * n, status_abweichend=0, ende=n, datei=n,
                       anlegen=n, reparatur=0, fehlt=0, bild=n, freigabe=n, ausgabe=n),
        "aspect": dict(aufrufe=n, status_abweichend=0),
        "rect": dict(aufrufe=n, status_abweichend=0, voll=modes.count(0),
                     hoehe=modes.count(1), breit=modes.count(2)),
    }
    for name, fields in expected.items():
        require(counts.get("ja2_platform_loading_" + name) == fields,
                f"Abweichende Ladebildzähler für {name}")


def _candidate(resolution, attempt):
    # Suffixfeld, Nutzlänge, Format, Suchprüfung.
    paare = 25 - resolution if resolution < 25 else 0
    paar, fmt = divmod(attempt, 2)
    if paar > paare:
        return bytes(10), 0, 0, 0
    probe = int(paar < paare or fmt == 0)
    suffix = _SUFFIX[resolution + paar] if paar < paare else b""
    return suffix.ljust(10, b"\0"), len(suffix), fmt + 1, probe


def _dateien(dateien, bild, fixed, s):
    require(bool(dateien) and dateien[-1][0] == 1, "Dateiprüfung fehlt")
    if len(dateien) == 1:
        require(dateien[0][1].endswith(b".sti"), "Falsches Festformat")
        s["fest"] += 1
        return
    require(not fixed and bild in _EXTERN, "Externe Auswahl unzulässig")
    ende = b"_1280x720.png"
    erster = dateien[0][1]
    require(erster.endswith(ende), "Falscher Suchbeginn")
    basis = erster[:-len(ende)]
    for a, (ok, name) in enumerate(dateien[:-1]):
        suffix, n, fmt, probe = _candidate(4, a)
        require(probe, "Suche zu lang")
        ext = b".png" if fmt == 1 else b".sti"
        require(name == basis + suffix[:n] + ext, "Falsche Suchreihenfolge")
        require(not ok or a == len(dateien) - 2, "Suche nach Treffer")
        s["png" if fmt == 1 else "sti"] += 1
    ok, name = dateien[-2]
    ziel = name if ok else basis + b".sti"
    if not ok:
        require(_candidate(4, len(dateien) - 1)[2:] == (2, 0), "Suche vorzeitig beendet")
        # Die letzte STI-Rückgabe überspringt FileExists im Suchhelfer.
        s["sti"] += 1
    require(dateien[-1][1] == ziel, "Falsche Abschlussprüfung")
    quelle, feld = _EXTERN[bild]
    s[quelle] += 1
    if feld is not None:
        s[feld] += 1


_HINWEIS = Struct("<HHHBIBBBIHB")
_STREIFEN = 1280 * 32 * 2


def verify(data, prior=None, *, sector=False, cold=False, fixed=False, stretch=None, hint_mod=False, intro=None,
           natural=False, bink=False):
    require(isinstance(data, bytes), "Trace muss aus Bytes bestehen")
    require(1 <= len(data) <= LIMIT, "Ungültige Tracegröße")
    require(data[0] == (2 if intro is None else 3), "Falsche Version")
    if prior is not None:
        require(data == prior, "Die Ladebildsuche, die ausgegebenen Bildbytes oder die Tonspuren weichen ab")
    s = dict.fromkeys(
        "abfragen bilder dateien sichtbar fest heli lua xml tag nacht png sti start nochmal a9".split(), 0
    )
    s["modi"] = []
    s["links"] = []
    hinweis = None
    if hint_mod:
        s["hinweise"] = 0
    pos = 1
    if intro is not None:
        s["startbilder"], pos = splash.verify(data, enabled=intro)

    def nehmen(n):
        nonlocal pos
        ende = pos + n
        require(ende <= len(data), "Paket abgeschnitten")
        teil = data[pos:ende]
        pos = ende
        return teil

    def bild_id(wert):
        require(wert <= 48, "Ungültige Bild-ID")
        if sector:
            require(wert in ((17, 35, 36) if fixed else (43, 44, 45)), "Falsche A9-ID")

    videos = []
    decoded = []
    frames = []
    require(not bink or (intro and natural), "Bink-Mod ohne Startfilme")
    movies = []
    video_count = (1 + int(not cold) + int(natural)) if intro and not bink else 0
    while pos < len(data):
        art = nehmen(1)[0]
        if art == 8:
            require(bink and len(movies) < 3 - int(cold), "Unerwartetes Bink-Bildpaket")
            platz = nehmen(1)[0]
            pitch = int.from_bytes(nehmen(4), "little")
            require(platz == len(movies) and pitch == 2568, "Bink-Bildgeometrie oder Reihenfolge weicht ab")
            bild = nehmen(pitch * 720)
            for y in (359, 360):
                x = y * pitch + 320 * 2
                require(bild[x:x + 6] == b"\x00\xf8" * 3, "Rotes Bink-Erstbild fehlt")
            movies.append(dict(breite=3, hoehe=2, bytes=len(bild), padding=8 * 720))
            continue
        require(not movies, "Daten nach dem Bink-Bildabschnitt")
        if art == 6:
            require(intro and len(videos) < video_count, "Unerwartetes SMK-Tonpaket")
            videos.append(smkaudio.read(nehmen))
            continue
        if art == 9:
            require(intro and not bink and len(videos) == video_count and not frames,
                    "Unerwartete dekodierte Tonspur")
            decoded.append(smkaudio.decoded_track(nehmen, videos, len(decoded)))
            continue
        if art == 7:
            require(intro and len(videos) == video_count and len(frames) < video_count,
                    "Unerwartetes SMK-Bildpaket")
            platz, breite, hoehe, pitch = _SMK_BILD.unpack(nehmen(_SMK_BILD.size))
            masse = (620, 336) if natural and platz == 1 else (640, 480)
            require(platz == len(frames) and (breite, hoehe) == masse and pitch == 2568,
                    "Ungültige SMK-Bildgeometrie oder Reihenfolge")
            bild = nehmen(pitch * 720)
            frames.append(dict(breite=breite, hoehe=hoehe, bytes=len(bild), padding=8 * 720))
            continue
        require(not videos, "Bilddaten nach dem SMK-Tonabschnitt")
        if art == 1:
            x, y, z, bild = _GET.unpack(nehmen(_GET.size))
            require(z == 0 and 1 <= x <= 16 and 1 <= y <= 16, "Ungültiger Sektor")
            require(not sector or (x, y) == (9, 1), "A9 erwartet")
            bild_id(bild)
            s["abfragen"] += 1
            if bild >= 43:
                s["start"] += 1
                s["nochmal"] += int(bild == 45)
            elif (x, y) == (9, 1):
                s["a9"] += 1
        elif art == 3:
            require(hint_mod, "Hinweis ohne aktivierte Mod-Probe")
            werte = _HINWEIS.unpack(nehmen(_HINWEIS.size))
            x, y, breite, abstand, font, fg, bg, dirty, ausrichtung, hoehe, bild = werte
            require((x, y, breite, abstand) == (0, 570, 1280, 2) and
                    (fg, bg, dirty, ausrichtung) == (134, 0, 1, 2) and 0 < hoehe <= 32,
                    "Unerwartete Ausgabe des Ladehinweises")
            require(bild == int(hinweis is None), "Bildvergleich des ersten Hinweises fehlt oder ist doppelt")
            if bild:
                hinweis = werte[:-1]
                vorher, danach = nehmen(_STREIFEN), nehmen(_STREIFEN)
                s["hinweispixel"] = sum(vorher[i:i + 2] != danach[i:i + 2] for i in range(0, _STREIFEN, 2))
                require(s["hinweispixel"] > 0, "Ladehinweis hat keine Pixel verändert")
            require(werte[:-1] == hinweis, "Unterschiedliche Darstellung der identischen Hinweise")
            s["hinweise"] += 1
        else:
            require(art == 2, "Unbekanntes Paket")
            bild, last = nehmen(2)
            bild_id(bild)
            require(last == bild, "Letzte Bild-ID weicht ab")
            anzahl, = _U16.unpack(nehmen(2))
            require(1 <= anzahl <= 64, "Ungültige Dateianzahl")
            dateien = []
            for _ in range(anzahl):
                ok = nehmen(1)[0]
                n, = _U16.unpack(nehmen(2))
                require(ok <= 1 and 0 < n <= 4096, "Ungültige Dateiprüfung")
                name = nehmen(n)
                require(b"\0" not in name, "NUL in Dateiname")
                dateien.append((ok, name))
            _dateien(dateien, bild, fixed, s)
            mode, left = check_rect(nehmen(_RECT.size), stretch)
            s["modi"].append(mode)
            s["links"].append(left)
            pixel = nehmen(_SICHTBAR)
            require(pixel != pixel[:2] * (_SICHTBAR // 2), "Homogene Bildfläche")
            s["bilder"] += 1
            s["dateien"] += anzahl
            s["sichtbar"] += _SICHTBAR
    if intro is not None:
        require(len(videos) == video_count, "SMK-Tonpaket fehlt")
        require(len(frames) == video_count, "SMK-Bildpaket fehlt")
        require(len(decoded) == sum(t["gestartet"] for v in videos for t in v["spuren"]),
                "Fehlende dekodierte Tonspur")
        s["smk_pcm"] = decoded
        s["smk_ton"] = videos
        s["smk_bilder"] = frames
        if bink:
            require(len(movies) == 3 - int(cold), "Bink-Bildpaket fehlt")
            s["bink_bilder"] = movies
    if hint_mod:
        require(s["hinweise"] > 0, "Der Ladehinweis aus dem privaten Profil fehlt")
    if sector:
        require(s["bilder"] > 0, "Sektorbild fehlt")
        require(cold or s["abfragen"] > 0, "Sektorabfrage fehlt")
    return s


def check_calls(counts, summary):
    check_render(counts, summary["bilder"], summary["modi"])
    zeilen = {}
    for name, namen in _FELDER.items():
        zeile = counts.get("ja2_platform_loading_" + name)
        require(isinstance(zeile, dict), "Zählerzeile fehlt")
        felder = namen.split()
        for feld in [*felder, "aufrufe", "status_abweichend"]:
            wert = zeile.get(feld)
            require(type(wert) is int and wert >= 0, "Ungültiger Zähler")
        require(zeile["status_abweichend"] == 0, "Status weicht ab")
        require(sum(zeile[f] for f in felder) == zeile["aufrufe"], "Zählersumme falsch")
        zeilen[name] = zeile
    ids = zeilen["id"]
    require(ids["fertig"] == summary["abfragen"], "Getter-Zähler weicht ab")
    require(not any(ids[f] for f in ("gelandefehler", "tiefenfehler", "zufall")),
            "Unzulässiger ID-Auftrag")
    for feld in ("start", "nochmal", "a9"):
        require(ids[feld] == summary[feld], "Falsche Startabfrage beim Laden")
    require(ids["terrain"] <= ids["fertig"] - ids["start"] - ids["a9"], "Zusätzliche Geländeabfrage")
    for name in ("source", "field", "candidate"):
        for feld in _FELDER[name].split():
            require(zeilen[name][feld] == summary.get(feld, 0), "Auswahlzähler weicht ab")
