"""Start- und Lua-Übergänge des englischen Spielprofils."""
from parity_cache import require

from .calls import ACTION_FIELDS

INIT, INTRO, NONE = 4, 23, 0xffffffff


def _reference(enabled, cold, natural=False):
    rows = []
    playing = set()
    done, entry, leave = 0, 1, 0
    mode, target, video = -1, INTRO, NONE

    def snapshot(tag, rc=0, operation=0, previous=0, select=0):
        rows.append([tag, rc, operation, previous, select, 0, done, entry, leave,
                     int(enabled), mode, target, video])

    def init(result):
        snapshot(1)
        snapshot(2, result)

    def prepare():
        nonlocal done, leave, target
        snapshot(5)
        done, leave, target = 1, 1, INIT
        snapshot(6, 1)

    for selected in ([2] if cold else [2, 0]):
        snapshot(5, 0, 2, 0, selected)
        mode = selected
        snapshot(6, 1, 2, 0, selected)
        if mode == 2:
            init(INTRO)
        snapshot(3)
        if enabled:
            snapshot(5, 0, 1, 255)
            video = 9 if mode == 2 else 0
            snapshot(6, 1, 1, 255)
            entry, target = 0, INTRO
            playing.add(len(rows))
            snapshot(4, INTRO)
            snapshot(3)
            if natural and mode == 2:
                snapshot(5, 0, 1, 9)
                video = 10
                snapshot(6, 1, 1, 9)
                playing.add(len(rows))
                snapshot(4, INTRO)
                snapshot(3)
        else:
            # Der Aufrufer löscht nach dem Eintritt auch das von Lua gesetzte Exit.
            prepare()
            entry, leave = 0, 0
            snapshot(5, 0, 1, NONE)
            snapshot(6, 1, 1, NONE)
        prepare()
        entry, leave = 1, 0
        snapshot(4, INIT)
        for _ in range(3 if mode == 2 else 2):
            init(INIT)
    return rows, playing


def verify(rows, events, *, enabled, cold, natural=False):
    require(not natural or enabled, "Filmende ohne aktiviertes Intro")
    expected, playing = _reference(enabled, cold, natural)
    require(isinstance(rows, list) and len(rows) == len(expected), "Falsche Länge der Intro-Spur")
    repeats = 0
    for i, (row, want) in enumerate(zip(rows, expected)):
        require(isinstance(row, list) and len(row) == 14 and all(type(v) is int for v in row)
                and row[:-1] == want, f"Abweichung beim Spielstart in Zeile {i + 1}")
        require(0 <= row[-1] <= 0xffffffff and (i in playing or row[-1] == 0),
                "Unerwartete Intro-Wiederholungen")
        repeats += row[-1]
    observed = [(e["screen"], e["slot"]) for e in events if e["name"] == "intro"]
    modes = [2] if cold else [2, 0]
    require(observed == ([(INTRO, mode) for mode in modes] if enabled else []),
            "Falscher Eintritt in die Intro-Wiedergabe")
    return dict(aktiv=int(enabled), folgen=len(modes), wiederholungen=repeats,
                bilder=len(modes) * (1 + int(enabled)) + repeats + int(natural),
                lua=sum(r[0] == 6 for r in rows))


def check_calls(counts, state, *, natural=False):
    n, frames = state["folgen"], state["bilder"]
    video = n * state["aktiv"]
    skip = n - video
    poll = frames - video + int(natural)
    want = {
        "boot": dict(intro=1, kopf=1, initialisieren=1, menue=1, pause=n - 1, neu=n - 1),
        "intro_frame": dict(eintritt=n, eingabe=frames, aktualisieren=frames, schlange=frames,
                            abschluss=frames, verlassen=n, rueckgabe=frames),
        "intro_media": dict(initialisieren=video, erstes=video, erstes_abspielen=video,
                            vorbereiten=skip, status=poll, naechstes=skip + 2 * natural,
                            weiter=int(natural), fertig=skip + natural, bild=poll, oeffnen=video + natural,
                            gueltigkeit=video + natural, ende=n + video + frames + natural),
        "intro_event": dict(ignorieren=video - natural, verlassen=video - natural),
    }
    for key, expected in want.items():
        name = "ja2_platform_" + key
        actual = counts.get(name)
        required = {field: expected.get(field, 0) for field in ACTION_FIELDS[name]}
        required.update(aufrufe=sum(expected.values()), status_abweichend=0)
        require(isinstance(actual, dict) and all(type(actual.get(k)) is int and actual[k] == v
                                                 for k, v in required.items()),
                f"Falsche Rust-Aufrufe beim Start für {name}")
