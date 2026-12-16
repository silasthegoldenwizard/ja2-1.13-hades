"""SMK-Lebensdauer bei den englischen Intro-Videos."""
from parity_cache import require

from .calls import ACTION_FIELDS


def verify(rows, player_rows, state, *, sound, natural=False, bink=False):
    """Prüft die SMK-Ereignisse und fasst sie für check_calls zusammen."""
    n, v, p = (state[k] for k in ("folgen", "videos", "abfragen"))
    if bink:
        require(rows == [] and natural and v == n + 1, "SMK-Aufrufe beim Bink-Mod")
        return dict(folgen=n, videos=0, abfragen=0, weiter=0, stopps=0, ende=0)
    require(isinstance(rows, list) and len(rows) == v,
            "Falsche Anzahl SMK-Zeilen")

    require(n in (1, 2) and v in (0, n + int(natural)) and (not natural or v), "Ungültige Videofolge")
    e = 2 * int(natural)
    aktiv = []
    zusaetzlich = []
    for zeile in player_rows:
        if zeile[0] == 3:
            if zeile[2] == 1:
                aktiv.append(zeile[-1])
            else:
                zusaetzlich.append(zeile)

    require(len(aktiv) == v and all(a > 0 for a in aktiv),
            "Je Video ist genau eine aktive Pollzeile nötig")
    require(sum(aktiv) == p, "Falsche Summe erfolgreicher Polls")
    require(zusaetzlich == [[3, 1, 0, 0, 0, 0, 1]] * e,
            "Falsche Zusatzzeile für das natürliche Ende")

    w = s = 0
    for i, (zeile, erfolgreich) in enumerate(zip(rows, aktiv)):
        film = f"Video {i + 1}"
        require(isinstance(zeile, list) and len(zeile) == 7
                and all(type(x) is int and 0 <= x < 2**32 for x in zeile),
                f"{film} · sieben uint32-Zähler erwartet")
        polls, bilder, weiter, ende, stopp, geschlossen, geoeffnet = zeile
        zusatzpoll = int(i < e)
        require((polls, bilder, ende) ==
                (erfolgreich + zusatzpoll, erfolgreich, zusatzpoll),
                f"{film} · Pollzeilen stimmen nicht überein")
        if zusatzpoll:
            require(weiter == (486, 109)[i], f"{film} · Unvollständige Decoderfolge")
        else:
            grenze = 485 if i == 0 else 186
            require(weiter <= grenze, f"{film} · zu viele smk_next-Aufrufe")
        require((stopp, geschlossen, geoeffnet) == (int(sound), 1, 1),
                f"{film} · falsche SoundStop-, Close- oder Open-Zähler")
        w += weiter
        s += stopp

    return dict(folgen=n, videos=v, abfragen=p + e, weiter=w, stopps=s, ende=e)


def check_calls(counts, summary, *, bink=False):
    """Prüft die vier SMK-Zählerzeilen."""
    n, v, p, w, s, e = (
        summary[k] for k in ("folgen", "videos", "abfragen", "weiter", "stopps", "ende")
    )
    erwartet = {
        "open": dict.fromkeys(
            "platz lesen oeffnen zeit dekodieren aktivieren erstes uhr ton erfolg ende".split(),
            v,
        ),
        "slots": dict(pruefen=4 * p, fortschritt=p, bild=p - e, schliessen=e,
                      zuruecksetzen=4 * n if v or bink else 0, freigeben=4 * n,
                      ende=n + (n if v or bink else 0) + p),
        "close": dict(pruefen=7 * v, leeren=7 * v, anhalten=s, decoder=v, ende=4 * n + v + e),
        "frame": dict(uhr=p, weiter=w, ende=p),
    }
    for kurz, aktionen in erwartet.items():
        name = f"ja2_platform_smk_{kurz}"
        felder = {feld: aktionen.get(feld, 0) for feld in ACTION_FIELDS[name]}
        felder.update(aufrufe=sum(aktionen.values()), status_abweichend=0)
        require(name in counts, f"{name} · Zählerzeile fehlt")
        zeile = counts[name]
        require(isinstance(zeile, dict) and zeile.keys() == felder.keys(), f"{name} · falsche Zählerfelder")
        for feld, soll in felder.items():
            ist = zeile[feld]
            require(type(ist) is int and ist == soll,
                    f"{name}.{feld} · erwartet {soll}, erhalten {ist!r}")


def check_blits(counts, summary):
    zeile = counts.get("ja2_blt_surface_smk")
    bilder = summary["abfragen"] - summary["ende"]
    require(isinstance(zeile, dict) and zeile == dict(aufrufe=bilder, status_abweichend=0)
            and all(type(n) is int for n in zeile.values()),
            "SMK-Bildaufrufe stimmen nicht mit den erfolgreichen Abfragen überein")
