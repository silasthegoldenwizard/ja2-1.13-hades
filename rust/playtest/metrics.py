"""Auswertung der privaten Spieltests. Zeitstempel sind monotone Nanosekunden."""

import hashlib
import json
import re
from statistics import median

from parity_cache import require


SCENES = ("menu", "map")
SAMPLES = 513


def verify_menu(hashes, cold, name, value):
    scene = "kaltladen" if cold else "frisch"
    require(isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value),
            f"Ungültiger Menü-Hash in {name}")
    if scene in hashes:
        require(hashes[scene] == value, f"Abweichendes Menübild in {name}")
    else:
        require(value not in hashes.values(), "Gleiches Menübild mit und ohne Spielstand")
        hashes[scene] = value


def verify_strip(events, pixels, reference):
    areas = [(e["slot"], e["rc"]) for e in events if e["name"] == "sector_scroll_strip"]
    require(len(areas) == 1, "Fehlender oder mehrfach gemeldeter A9-Scrollstreifen")
    width, height = areas[0]
    require(0 < width < 1280 and 0 < height <= 720 and len(pixels) == 2 * width * height and any(pixels),
            "Ungültige Bilddaten des A9-Scrollstreifens")
    require(reference is None or pixels == reference, "Unterschiedliche Bildbytes beim Scrollen in A9")
    return dict(breite=width, hoehe=height, bytes=len(pixels), sha256=hashlib.sha256(pixels).hexdigest())


def frames(times):
    intervals = [(b - a) / 1e6 for a, b in zip(times, times[1:])]
    require(len(intervals) == SAMPLES - 1 and min(intervals) > 0, "Ungültige Bildzeitreihe")
    intervals.sort()
    return dict(intervals=len(intervals), fps=len(intervals) * 1e9 / (times[-1] - times[0]),
                median_ms=median(intervals), p95_ms=intervals[(95 * len(intervals) - 1) // 100],
                p99_ms=intervals[(99 * len(intervals) - 1) // 100])


def state_digest(trace):
    fields = ("name", "screen", "town", "mine", "team", "help", "slot", "rc")
    if "ids" in trace[0]:
        fields += ("ids", "read", "fresh")
    values = [[event[key] for key in fields] for event in trace]
    return hashlib.sha256(json.dumps(values, separators=(",", ":")).encode()).hexdigest()


def verify_empty_messages(events, counts, cold):
    loads = 1 if cold else 3
    messages = [e for e in events if e["name"] == "empty_messages"]
    require(len(messages) == loads and all((e["slot"], e["rc"]) == (256, 1) for e in messages),
            "Längenfelder der leeren Kartenmeldungen fehlen")
    for field, total in (("length", 256 * loads), ("decode", 0)):
        row = counts["ja2_save_message_" + field]
        require(row["aufrufe"] == total and row["status_abweichend"] == 0,
                f"Falsche Aufrufe für leere Kartenmeldungen bei {field}")


def verify_flower_gallery(trace):
    observed = [e for e in trace.get("events", []) if e["name"].startswith("flower_")]
    pages = [(0, 3), (3, 3), (6, 3), (9, 1), (6, 3)]
    names = ["browser", "link", "open"]
    for p, (_, count) in enumerate(pages):
        names += ["page"] + ["image"] * count
        if p < 4:
            names.append("turn")
    require([e["name"] for e in observed] == ["flower_" + n for n in names], "Falsche Ereignisfolge der Blumengalerie")
    require(all(e["help"] == 0 and e["presents"] >= 0 for e in observed), "Ungültige Ereignisdaten")
    require(all(0 <= e["slot"] < 1280 and 0 <= e["rc"] < 720 for e, n in zip(observed, names)
                if n in ("browser", "link", "open", "turn")), "Klickziel außerhalb der Anzeige")
    rows = trace.get("flower_images")
    require(isinstance(rows, list) and len(rows) == 13, "Genau dreizehn Bildzeilen erforderlich")
    frames = [e["presents"] for e in observed[:3]]
    k, j = 3, 0
    for p, (start, count) in enumerate(pages):
        group = observed[k:k + 1 + count + (p < 4)]
        page = group[0]
        frames.append(page["presents"])
        require((page["slot"], page["rc"]) == (start, count) and
                all(e["presents"] == frames[-1] for e in group), "Falsche oder unvollständig gezeichnete Seite")
        for i, e in enumerate(group[1:1 + count]):
            row = rows[j + i]
            require(isinstance(row, list) and len(row) == 5 and all(type(v) is int for v in row[:4]) and
                    row[:4] == [e["slot"], e["rc"], 60, 70] and 0 <= row[0] <= 1220 and 0 <= row[1] <= 650 and
                    isinstance(row[4], str) and re.fullmatch(r"[a-f0-9]{64}", row[4]), "Ungültiger Bildausschnitt oder Bildhash")
            require(row[:2] == [rows[0][0], rows[0][1] + 112 * i], "Falscher Abstand im Bildraster")
        k, j = k + len(group), j + count
    require(all(a < b for a, b in zip(frames, frames[1:])), "Frischer Bildwechsel fehlt")
    require(len({r[4] for r in rows[:10]}) == 10 and rows[10:] == rows[6:9], "Doppelte oder veränderte Blumenbilder")
    return rows


def verify_imp_page(trace):
    observed = [e for e in trace["events"] if e["name"].startswith("imp_")]
    names = ["imp_browser", "imp_link", "imp_home", *(["imp_typed"] * 6), "imp_ready", *(["imp_label"] * 4)]
    require([e["name"] for e in observed] == names and
            [e["slot"] for e in observed[2:10]] == [0, 1, 2, 3, 4, 5, 6, 15] and
            observed[2]["rc"] == 1 and observed[9]["rc"] >= 4,
            "Unvollständiger Weg zur I.M.P.-Hauptseite")
    frames = [e["presents"] for e in observed[:10]]
    require(all(a < b for a, b in zip(frames, frames[1:])), "Fehlende Bildwechsel auf der I.M.P.-Seite")
    labels = trace["imp_labels"]
    require(len(labels) == 4, "Vier I.M.P.-Bildausschnitte erforderlich")
    for e, row in zip(observed[10:], labels):
        require(len(row) == 5 and row[:4] == [e["slot"], e["rc"], 95, 18] and
                e["presents"] == frames[-1] and 0 <= row[0] <= 1185 and 0 <= row[1] <= 702 and
                isinstance(row[-1], str) and re.fullmatch(r"[a-f0-9]{64}", row[-1]),
                "Abweichung bei Bild oder Ausschnitt einer I.M.P.-Beschriftung")
    require(len({tuple(label[:2]) for label in labels}) == 4 and len({label[-1] for label in labels}) == 4,
            "I.M.P.-Beschriftungen fehlen oder wurden doppelt erfasst")
    return labels


def verify_mail(events, *, cold, delete=False):
    # Im englischen Referenzprofil sind die Nachrichten 0 bis 3 anfangs gelesen, 4 ungelesen.
    all_ids = 0b11111
    before = (all_ids, 0b01111, all_ids)
    opened = (all_ids, all_ids, all_ids)
    after = (all_ids, all_ids, 0)
    if cold:
        expected = [("load_before", (0, 0, 0)), ("load_return", after),
                    ("map_ready", after), ("post_load", after)]
    else:
        visit = [("inbox", before), ("mail_click", before), ("mail_open", opened),
                 ("mail_closed", opened), ("map_ready", after)]
        later = [(name, after) for name in (
            "save_before", "save_return", "load_before", "load_return", "post_load")]
        first = visit
        pre_load = after
        if delete:
            pre_load = (15, 15, 0)
            first = [*visit[:-1], ("mail_cancelled", opened), ("mail_removed", (15, 15, 15)), ("map_ready", pre_load)]
        expected = [
            ("map_ready", before), ("save_before", before), ("save_return", before), *first,
            ("load_before", pre_load), ("load_return", before), ("post_load", before),
            *visit, *later, *later,
        ]
    observed = {"save_before", "save_return", "load_before", "load_return", "post_load",
                "inbox", "mail_click", "mail_open", "mail_closed", "mail_cancelled", "mail_removed", "map_ready"}
    endpoints = [event for event in events if event["name"] in observed]
    require(len(endpoints) == len(expected), "Unvollständige Postfachprobe")
    for event, (name, state) in zip(endpoints, expected):
        require(event["name"] == name and tuple(event.get(k) for k in ("ids", "read", "fresh")) == state,
                f"Abweichender Postfachzustand bei {name}")
        if name in ("mail_open", "mail_cancelled", "mail_removed"):
            require(event["slot"] == 4, "Unerwartete Nachrichten-ID im Postfach")


def summarize(data, measure, save, *, sector_save=False, late_load=False):
    events = data["events"]
    times = data["frames_ns"]
    require(events[0]["name"] == "start" and events[-1]["name"] == "end" and
            events[-1]["failed"] == events[-1]["rc"] == 0, "Unvollständiger Spieltest")
    require(len(times) == (SAMPLES * len(SCENES) if measure else 0), "Unvollständige Bildmessung")

    def all_events(name):
        return [e for e in events if e["name"] == name]

    def one(name):
        matches = all_events(name)
        require(len(matches) == 1, f"Kein eindeutiges Ereignis {name}")
        return matches[0]

    result = dict(state_sha256=state_digest(events), presents=events[-1]["presents"], external_ms={})
    for i, scene in enumerate(SCENES):
        start, end = one(scene + "_start"), one(scene + "_end")
        require(end["presents"] - start["presents"] == SAMPLES - 1,
                f"Fremde Präsentation in der Szene {scene}")
        result["external_ms"][scene] = (end["received_ns"] - start["received_ns"]) / 1e6
        if measure:
            samples = times[i * SAMPLES:(i + 1) * SAMPLES]
            require(samples[0] == start["ns"] and samples[-1] == end["ns"],
                    f"Zeitfenster für {scene} stimmt nicht")
            result[scene] = frames(samples)
            result[scene]["cpu_ms"] = (end["cpu_ns"] - start["cpu_ns"]) / 1e6
    cycles = 1 if sector_save else 3 if save else 0
    expected = {name: cycles for name in
                ("save_before", "save_return", "quick_load", "load_before", "load_return", "load_fade", "post_load")}
    if late_load:
        require(not save and not sector_save, "Späte Ladeprobe darf keinen regulären Speicherzyklus vortäuschen")
        if late_load == "destructive":
            expected.update(save_before=1, save_return=1, quick_load=1, load_before=1,
                            load_return=1, load_fade=0, post_load=0)
        else:
            expected.update(save_before=1, save_return=1, quick_load=2, load_before=2,
                            load_return=2, load_fade=1, post_load=1)
    for name, count in expected.items():
        require(len(all_events(name)) == count, f"Unerwartete Anzahl {name}")
    if not measure:
        require(all(e["ns"] == e["cpu_ns"] == e["rss_kib"] == 0 for e in events),
                "Abgeschaltete Messung hat Messwerte geliefert")
        return result
    for key in ("ns", "cpu_ns", "presents"):
        require(all(a[key] <= b[key] for a, b in zip(events, events[1:])), f"Rücklauf bei {key}")
    result["peak_rss_kib"] = max(e["rss_kib"] for e in events)
    require(result["peak_rss_kib"] > 0, "RAM-Spitze fehlt")
    result["process_cpu_ms"] = (one("end")["cpu_ns"] - one("start")["cpu_ns"]) / 1e6
    leave = events.index(one("leave"))
    require(events[leave - 1]["name"] == "laptop_escape", "Unbestätigter Laptop-Ausstieg")
    phases = [
        ("menu", one("start"), one("menu")),
        ("options", one("new"), one("options")),
        ("laptop", one("confirm"), one("laptop")),
        ("map", events[leave - 1], one("map")),
    ]
    if cycles:
        for i in range(cycles):
            for name in ("save", "load"):
                phases.append((f"{name}_{i+1}", all_events(name + "_before")[i], all_events(name + "_return")[i]))
            phases.append((f"fade_{i+1}", all_events("load_return")[i], all_events("post_load")[i]))
    result["phases"] = {name: dict(ms=(end["ns"] - start["ns"]) / 1e6,
                                   cpu_ms=(end["cpu_ns"] - start["cpu_ns"]) / 1e6,
                                   loops=end["loop"] - start["loop"],
                                   presents=end["presents"] - start["presents"])
                        for name, start, end in phases}
    require(all(p["ms"] > 0 and p["cpu_ms"] >= 0 for p in result["phases"].values()),
            "Ungültige Phasendauer")
    result["to_map_active_ms"] = sum(result["phases"][name]["ms"] for name, _, _ in phases[:4])
    result["to_map_elapsed_ms"] = (one("map")["ns"] - one("start")["ns"]) / 1e6
    result["to_map_ready_elapsed_ms"] = (one("map_ready")["ns"] - one("start")["ns"]) / 1e6
    return result


def comparable(metrics):
    result = {k: metrics[k] for k in ("peak_rss_kib", "to_map_active_ms")}
    for scene in SCENES:
        result.update({scene + "." + k: v for k, v in metrics[scene].items() if k != "intervals"})
    for key, phase in metrics["phases"].items():
        result["phase." + key + "_ms"] = phase["ms"]
        result["phase." + key + "_cpu_ms"] = phase["cpu_ms"]
    return result


def compare(pairs):
    require(pairs and all(a.keys() == b.keys() == pairs[0][0].keys() for a, b in pairs),
            "Nicht vergleichbare Messpaare")
    values = {}
    for key in pairs[0][0]:
        require(all(a[key] > 0 and b[key] > 0 for a, b in pairs), f"Kennzahl {key} fehlt")
        sign = -1 if key.endswith(".fps") else 1
        worse = [sign * (b[key] - a[key]) * 100 / a[key] for a, b in pairs]
        hits = sum(x > 10 for x in worse)
        values[key] = dict(reference=median(a[key] for a, _ in pairs), candidate=median(b[key] for _, b in pairs),
                           change_pct=sign * median(worse), over_10=hits, warning=hits >= 2)
    return values
