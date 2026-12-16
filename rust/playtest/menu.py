"""Hauptmenü vom Startbild bis zur Übergabe an Spieloptionen oder Laden."""
from parity_cache import require

from .calls import ACTION_FIELDS


_FIELDS = (
    "gesamt warten schatten schwarz musik offen eintritt zeichnen zielwechsel "
    "bildschirm entry exit initial wahl speichern taste_neu_x taste_neu_y "
    "taste_laden_x taste_laden_y aktiv"
).split()


def _zahl(wert):
    return type(wert) is int and wert >= 0


def verify(trace, *, cold, click):
    require(isinstance(trace, list) and len(trace) == len(_FIELDS),
            "Falsche Spurlänge")
    require(all(_zahl(wert) for wert in trace), "Ungültiger Spurwert")
    r = dict(zip(_FIELDS, trace))

    require(r["gesamt"] == r["warten"] + 10 + r["offen"], "Falsche Framezahl")
    require((r["schatten"], r["schwarz"], r["musik"]) == (8, 1, 1),
            "Falsche Übergangsframes")
    require(r["offen"] > 1, "Menü zu kurz offen")
    for feld in ("zeichnen", "zielwechsel", "entry"):
        require(r[feld] == 1, f"Menü erwartet einen Übergang bei {feld}")
    # Der erste Menüaufbau erfolgt bereits in jascreens.cpp vor dem Bildschirmwechsel.
    for feld in ("eintritt", "exit", "initial", "wahl"):
        require(r[feld] == 0, f"Unerwarteter Menüzustand bei {feld}")
    require(r["speichern"] == int(not cold), "Speichermodus nach Menüauswahl falsch")
    require(r["bildschirm"] == (17 if cold else 21), "Falscher Zielbildschirm")

    neu = r["taste_neu_x"], r["taste_neu_y"]
    laden = r["taste_laden_x"], r["taste_laden_y"]
    require(all(x < 1280 and y < 720 for x, y in (neu, laden)),
            "Knopf außerhalb des Bilds")
    require(neu != laden, "Gleiche Knopfzentren")
    require(r["aktiv"] == (0b111101 if cold else 0b111001), "Falsche Aktivmaske")

    return dict(r, kalt=int(cold), maus=int(click))


def stable(record):
    return {k: v for k, v in record.items() if k not in ("gesamt", "warten", "offen")}


def check_calls(counts, record):
    cold, click, offen = (record[k] for k in ("kalt", "maus", "offen"))
    erwartet = {
        "frame": dict(
            warten=record["warten"], takt=10, schatten=8, schwarz=1, musik=1,
            splash=10, cursor=offen, eintritt=0, zeichnen=1, knoepfe=offen,
            tasten=offen, auswahl=offen, verlassen=1, bereit=1, rueckgabe=offen,
        ),
        "key": {"ignoriert": None, "laden" if cold else "neu": int(not click)},
        "button": dict(druck=click, los=click),
        "choice": dict(
            stopp=offen + 1, einstellungen=1, neu_plaetze=int(not cold),
            neu_start=int(not cold), lade_plaetze=cold, spielstand=cold,
        ),
        "style": {"erweiterung": 0},
    }
    for name, soll in erwartet.items():
        dienst = "ja2_platform_menu_" + name
        felder = ACTION_FIELDS[dienst]

        werte = counts.get(dienst)
        require(isinstance(werte, dict), f"Menüdienst {name} fehlt")
        for feld in ("aufrufe", "status_abweichend", *felder):
            require(_zahl(werte.get(feld)), f"Ungültiger Menüzähler {name}.{feld}")
        require(werte["status_abweichend"] == 0, f"Falscher Status des Menüdienstes {name}")
        require(werte["aufrufe"] == sum(werte[feld] for feld in felder),
                f"Falsche Summe für Menüdienst {name}")

        for feld in felder:
            wert = soll.get(feld, int(name == "style"))
            if wert is not None:
                require(werte[feld] == wert, f"Menü {name}.{feld} erwartet {wert}, erhalten {werte[feld]}")


def verify_widgets(trace, record, *, changed):
    require(isinstance(trace, list) and len(trace) == 7
            and all(isinstance(row, list) and len(row) == (12 if i == 0 else 6)
                    and all(_zahl(v) for v in row) for i, row in enumerate(trace)),
            "Ungültige Aufzeichnung der Menüschaltflächen")
    head, *buttons = trace
    frames = record["offen"]
    origin = [526, 229, 49] if changed else [640, 315, 37]
    require(head == [1, 1, 1, 6, 6, frames, 6 * frames, 6 * frames, *origin, 0],
            f"Abweichender Menüaufbau, Abbau oder Hintergrund {head}")
    for i, (width, x, y, right, bottom, enabled) in enumerate(buttons):
        require(0 < width < 1280 and x == origin[0] - width // 2 and y == origin[1] + i * origin[2]
                and x < right <= 1280 and y < bottom <= 720 and enabled == (record["aktiv"] >> i) & 1,
                f"Ungültige Schaltfläche {i} im Menü")
        if i in (0, 2):
            name = "neu" if i == 0 else "laden"
            require((x + right) // 2 == record[f"taste_{name}_x"] and
                    (y + bottom) // 2 == record[f"taste_{name}_y"],
                    "Menüschaltfläche änderte sich vor der ersten Ausgabe")
    return buttons


def check_widgets(counts, record):
    frames = record["offen"]
    geometry = frames + 1
    # Beim Spielstart wird die Maske vor ExitMainMenu schon einmal entfernt.
    extra = int(not record["kalt"])
    for name, calls, actions in (
        ("toggle", 4 + extra, (extra, 2, 2)),
        ("origin", frames + 2, ()),
        ("pictures", 1, (1, 0)),
        ("geometry", 6 * geometry, (geometry,) * 6),
    ):
        symbol = "ja2_platform_menu_" + name
        row = counts.get(symbol, {})
        observed = tuple(row.get(k) for k in ACTION_FIELDS.get(symbol, ()))
        require(row.get("status_abweichend") == 0 and row.get("aufrufe") == calls and observed == actions,
                f"Menüschaltflächen erwarten bei {symbol} {calls} Aufrufe und {actions}, erhalten {row}")
