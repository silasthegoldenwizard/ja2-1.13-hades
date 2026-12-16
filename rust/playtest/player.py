"""Videodienste des englischen Testprofils mit und ohne Intro."""
from parity_cache import require

from .calls import ACTION_FIELDS


def verify(rows, startspur, state, *, natural=False, bink=False) -> dict:
    n, aktiv = state["folgen"], state["aktiv"]
    require(type(n) is int and n in (1, 2), "Falsche Folgenzahl")
    require(type(aktiv) is int and aktiv in (0, 1), "Falscher Aktivstatus")

    require(not bink or natural, "Bink-Mod erfordert zwei vollständige Startvideos")
    require(not natural or aktiv, "Filmende ohne aktiviertes Intro")
    videos = n * aktiv + int(natural)
    abfragen = []
    if aktiv:
        wiederholungen = [r[-1] for r in startspur if r[0] == 4 and r[1] == 23]
        require(len(wiederholungen) == videos, "Falsche Folgenzahl in der Startspur")
        require(all(type(v) is int and 0 <= v < 0xffffffff for v in wiederholungen),
                "Falsche Wiederholungen in der Startspur")
        abfragen = [1 + v for v in wiederholungen]
        if natural:
            # Das erste Bild des zweiten Logos beendet die Abfrage des Vorgängers.
            abfragen[1] -= 1
            require(abfragen[1] > 0, "Keine Abfrage des zweiten Startvideos")

    soll = []
    index = 0
    for i in range(n):
        if aktiv:
            soll.extend([
                [1, 1, 0, 0, 0, 0, 1],
                [1, 2, 0, 1280, 720, 0, 1],
            ])
            vollstaendig = natural and i == 0
            for _ in range(2 if vollstaendig else 1):
                dienst = 2 if bink else 1
                soll.append([2, 2, int(bink), 320, 120, 24, 1])
                if not bink:
                    soll.append([2, 1, 1, 320, 120, 1, 1])
                soll.append([3, dienst, 1, 0, 0, 0, abfragen[index]])
                index += 1
                if vollstaendig:
                    soll.append([3, dienst, 0, 0, 0, 0, 1])
                soll.append([4, dienst, 1, 0, 0, 0, 1])
        soll.extend([[5, 1, 0, 0, 0, 0, 1], [5, 2, 0, 0, 0, 0, 1]])

    require(isinstance(rows, list) and len(rows) == len(soll),
            "Falsche Länge der Videospur")
    for i, (zeile, erwartet) in enumerate(zip(rows, soll), 1):
        require(isinstance(zeile, list) and zeile == erwartet
                and all(type(v) is int for v in zeile),
                f"Abweichung in der Videospur in Zeile {i}")
    return dict(folgen=n, videos=videos, abfragen=sum(abfragen))


def check_calls(counts, summary, *, natural=False, bink=False):
    n, v, p = (summary[k] for k in ("folgen", "videos", "abfragen"))
    require(all(type(wert) is int for wert in (n, v, p)), "Falsche Videozusammenfassung")
    soll = {
        "service": dict(stopp=n, smk=n + v - natural, bink=n + v - natural, ende=n + v - natural),
        "state": dict(leer=2 * n + v, smk=p + 2 * v + 2 * natural),
        "open": dict.fromkeys(
            ("status", "stopp", "leer", "endung", "pruefe_smk", "pruefe_bink",
             "ohne_endung", "erst_bink", "dann_smk", "erfolg"), v),
    }
    if bink:
        soll["state"]["bink"] = soll["state"].pop("smk")
        del soll["open"]["dann_smk"]
    for dienst, werte in soll.items():
        name = "ja2_platform_player_" + dienst
        ist = counts.get(name)
        erwartet = {feld: werte.get(feld, 0) for feld in ACTION_FIELDS[name]}
        erwartet.update(aufrufe=sum(werte.values()), status_abweichend=0)
        require(isinstance(ist, dict) and all(type(ist.get(k)) is int and ist[k] == wert
                                              for k, wert in erwartet.items()),
                f"Falsche Rust-Aufrufe für {name}")
