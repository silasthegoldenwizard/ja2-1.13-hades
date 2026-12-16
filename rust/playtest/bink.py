"""Bink-Dienst mit eigens erzeugten AVI-Bildern und regulärer SMK-Ausweichfolge."""
from parity_cache import require
from .calls import ACTION_FIELDS

_PRAEFIX = "ja2_platform_bink_"
_DIENSTE = ("slot", "read", "start", "poll")


def verify(rows, player_rows, state, *, mod=False):
    folgen, versuche, abfragen = (state.get(k) for k in ("folgen", "videos", "abfragen"))
    require(type(folgen) is int and folgen in (1, 2), "Ungültige Folgenzahl")
    require(type(versuche) is int and versuche in (0, folgen, folgen + 1),
            "Ungültige Zahl der Videoversuche")
    require(type(abfragen) is int and abfragen >= 0, "Ungültige Abfragezahl")
    require(not mod or versuche == folgen + 1, "Videoversuch im Modus fehlt")
    videos = versuche if mod else 0
    require(isinstance(rows, list) and len(rows) == videos, "Falsche Zahl erfolgreicher Bink-Videos")

    bilder = ende = wahr_gesamt = 0
    erwartet = []
    for nummer, zeile in enumerate(rows):
        require(isinstance(zeile, list) and len(zeile) == 4 and all(type(wert) is int and 0 <= wert < 2**32
                                      for wert in zeile), "Ungültige Videozähler")
        gezeigt, automatisch, wahr, falsch = zeile
        require(automatisch == int(nummer < 2), "Falsche Art des Videoendes")
        require(1 <= gezeigt <= 3 and (not automatisch or gezeigt == 3),
                "Falsche Zahl gezeichneter Bilder")
        require(falsch == automatisch and wahr >= gezeigt + automatisch,
                "Unplausible Abfragezahlen")
        erwartet.append([3, 2, 1, 0, 0, 0, wahr])
        if automatisch:
            erwartet.append([3, 2, 0, 0, 0, 0, 1])
        bilder += gezeigt
        ende += automatisch
        wahr_gesamt += wahr

    gefunden = [list(zeile) for zeile in player_rows if zeile[:2] == [3, 2]]
    require(gefunden == erwartet, "Spielerabfragen stimmen nicht je Video und Reihenfolge")
    require(not mod or abfragen == wahr_gesamt, "Summe der wahren Abfragen stimmt nicht")
    return dict(versuche=versuche, videos=videos, bilder=bilder, abfragen=wahr_gesamt, ende=ende)


def verify_audio(rows, movies, summary, *, enabled=False):
    """Prüft die echten Rückgaben des Audiomanagers für jede laufende Filmkennung."""
    require(isinstance(rows, list) and len(rows) == len(movies) == summary["videos"], "Fehlende Filmtonspur")
    inspected = finished = 0
    for i, (row, movie) in enumerate(zip(rows, movies)):
        require(isinstance(row, list) and len(row) == 2 and
                all(type(n) is int and 0 <= n < 2**32 for n in row), "Ungültige Filmtonzählung")
        live, end = row
        if enabled:
            require(end in (0, 1) and 0 < live + end <= movie[2] and
                    (end == 1 or i == 2 and live == movie[2]), "Unvollständige Tonabfrage im Film")
        else:
            require(not live and not end, "Tonabfrage bei stummem Testfilm")
        inspected += live + end
        finished += end
    if enabled:
        require(finished >= 2, "Beide Startfilme müssen das Ende ihrer Tonspur erreichen")
        summary.update(tonabfragen=inspected, tonenden=finished)


def check_calls(counts, summary):
    versuche, videos, bilder, wahr, ende = (
        summary[k] for k in ("versuche", "videos", "bilder", "abfragen", "ende")
    )
    # Jeder Durchlauf fragt vier Plätze ab. Höchstens einer ist aktiv.
    # Auch die schließende Abfrage meldet noch wahr, die nächste meldet falsch.
    aktionen = {
        "slot": dict(platz0=versuche),
        "read": dict(bereit=videos + bilder),
        "start": {},
        "poll": dict(leer=3 * wahr + 4 * ende, aktiv=wahr, uhr=wahr,
                     warten=wahr - ende, schliessen=ende, bild=bilder,
                     fortschritt=bilder, lesen=bilder),
    }
    if "tonabfragen" in summary:
        aktionen["poll"].update(ton=summary["tonabfragen"], vergessen=summary["tonenden"])
        history = counts["ja2_audio_history"]
        # Der Ergebnishelfer läuft einmal beim Austragen und einmal je noch lebender Stimme.
        live = counts["ja2_audio_outcome"]["aufrufe"] - history["speichern"]
        require(history["speichern"] >= summary["tonenden"] and history["lesen"] <= summary["tonenden"]
                and live >= 0 and live + history["lesen"] == summary["tonabfragen"],
                "Fehlerhafte Zahl gespeicherter oder abgefragter Tonenden")
    erwartet = {}
    for dienst in _DIENSTE:
        name = _PRAEFIX + dienst
        zeile = dict.fromkeys(ACTION_FIELDS.get(name, ()), 0)
        require(aktionen[dienst].keys() <= zeile.keys(), f"Fehlendes Aktionsfeld bei {name}")
        zeile.update(aktionen[dienst])
        aufrufe = videos if dienst == "start" else sum(zeile.values())
        erwartet[name] = dict(zeile, aufrufe=aufrufe, status_abweichend=0)
    require({name for name in counts if name.startswith(_PRAEFIX)} == erwartet.keys(), "Falsche Menge von Dienstzählerzeilen")
    for name, zeile in erwartet.items():
        ist = counts[name]
        require(ist == zeile and all(type(wert) is int for wert in ist.values()),
                f"Falsche Dienstzähler bei {name} · {ist!r} statt {zeile!r}")



def check_blits(counts, summary):
    zeile = counts.get("ja2_blt_surface_movie")
    require(isinstance(zeile, dict) and zeile == dict(aufrufe=summary["bilder"], status_abweichend=0)
            and all(type(n) is int for n in zeile.values()),
            "Die Rust-Kopien stimmen nicht mit den gezeichneten Videobildern überein")


def check_decoder(counts, summary):
    """Prüft die drei Bilder je Testfilm und das jeweils bereits vorgeladene Bild."""
    videos, bilder = summary["videos"], summary["bilder"]
    # Bei Escape nach Bild drei hat der Decoder das Dateiende bereits gemeldet.
    ende = videos if bilder == 3 * videos else summary["ende"]
    frames = videos + bilder - ende
    # Pro Bild ein Paket, bei Dateiende je ein weiterer Leseversuch und ein Nullpaket.
    ton = videos if "tonabfragen" in summary else 0
    erwartet = {
        "layout": {},
        "cadence": {},
        "time": dict(zeit=frames, dauer=frames, bereit=frames),
        "step": dict(empfangen=2 * frames + 3 * ende + ton, wandeln=frames, ende=ende, leeren=ende,
                     lesen=frames + ende + ton, ueberspringen=ton, dateiende=ende, senden=frames),
    }
    prefix = "ja2_audio_movie_"
    require({k for k in counts if k.startswith(prefix)} == {prefix + k for k in erwartet},
            "Unvollständige Videodecoder-Zähler")
    for dienst, aktionen in erwartet.items():
        name = prefix + dienst
        soll = dict.fromkeys(ACTION_FIELDS.get(name, ()), 0)
        require(aktionen.keys() <= soll.keys(), f"Fehlende Videodecoder-Aktion bei {dienst}")
        soll.update(aktionen)
        soll.update(aufrufe=sum(soll.values()) if aktionen else videos, status_abweichend=0)
        ist = counts[name]
        require(soll == ist and all(type(n) is int for n in ist.values()),
                f"Videodecoder {dienst} lieferte {ist!r} statt {soll!r}")
