"""Prüft Titelsuche und veröffentlichte Listen im anonymen Spielpuffer."""

from parity_cache import require

_ORIGINAL = (
    (0, "menumix1"), (1, "marimbad 2"), (2, "nothing A"), (2, "nothing B"),
    (2, "nothing C"), (2, "nothing D"), (3, "tensor A"), (3, "tensor B"),
    (3, "tensor C"), (4, "battle A"), (None, "battle B"), (4, "battle B"),
    (7, "triumph"), (8, "death"), (9, "creepy"), (10, "creature battle"),
)
_FOLDERS = ("Mainmenu", "Laptop", "Tactical", "Enemy", "Battle", "EnemyNight",
            "BattleNight", "Victory", "Death", "Creepy", "CreepyBattle")


def verify(data, *, mod=False):
    require(len(data) > 8 and data[-4:] == b"MUS1", "Musiklisten fehlen")
    size = int.from_bytes(data[-8:-4], "little")
    require(0 < size < min(len(data) - 8, 256 * 1024), "Ungültige Größe der Musiklisten")
    offset = pos = len(data) - 8 - size
    tracks = [[] for _ in _FOLDERS]
    stats = dict(suchen=0, vorgaben=0, nummeriert=0, mp3=0, ogg=0, wav=0)

    def take(n):
        nonlocal pos
        pos += n
        require(pos <= len(data) - 8, "Musikliste abgeschnitten")
        return data[pos - n:pos]

    def name():
        n = take(1)[0]
        require(0 < n < 64, "Ungültige Länge des Musiknamens")
        return take(n)

    def search(group, stem, kind):
        stats["suchen"] += 1
        base = b"MUSIC\\" + stem.encode("ascii")
        require(name() == base, "Falscher Musikname oder abweichende Suchfolge")
        hit = take(1)[0]
        require(hit in (0, 1), "Ungültiger Musiktreffer")
        if hit:
            path = name()
            ext = path[-3:]
            require(ext in (b"mp3", b"ogg", b"wav") and path == base + b"." + ext, "Falsche Musikdatei")
            if group is not None:
                tracks[group].append(path.ljust(64, b"\0"))
                stats[ext.decode("ascii")] += 1
                stats[kind] += 1
        return hit

    for idx, (group, stem) in enumerate(_ORIGINAL):
        if idx == 11 and not stats["vorpruefung"]:
            stem = "tensor B"
        ok = search(group, stem, "vorgaben")
        if group is None:
            stats["vorpruefung"] = ok
    for group, prefix in enumerate(_FOLDERS):
        for number in range(100):
            search(group, f"{prefix}_{number:02d}", "nummeriert")
    for group in tracks:
        n = int.from_bytes(take(2), "little")
        require(n == len(group) and take(n * 64) == b"".join(group), "Abweichende Titelliste oder Füllbytes")
    require(pos == len(data) - 8 and tracks[0], "Zusatzdaten oder leere Menüliste")
    if mod:
        for index, stem in ((5, b"EnemyNight"), (10, b"CreepyBattle")):
            for number in (b"00", b"09", b"10", b"99"):
                wanted = b"MUSIC\\" + stem + b"_" + number + b".wav"
                require(wanted.ljust(64, b"\0") in tracks[index], "Nummerierter Mod-Titel fehlt")
    stats["listen"] = list(map(len, tracks))
    stats["listenbytes"] = 64 * sum(stats["listen"])
    return data[:offset], stats


def check_calls(counts):
    row = counts["ja2_audio_catalog"]
    require(row == dict(aufrufe=1117, status_abweichend=0, ende=1, vorher=1, vorgabe=15, nummeriert=1100),
            "Falsche Anzahl oder Reihenfolge der Musikabfragen")
