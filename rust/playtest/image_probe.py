"""Gemeinsamer Spielvergleich für Bildlader mit konkurrierenden VFS-Quellen."""

import tempfile
from pathlib import Path

from game_probe import GameLink, digest
from parity_cache import CACHE, require
from playtest import png_vfs, raster_vfs
from playtest.calls import compile_counters


def fixture_hashes(root):
    return {p.relative_to(root): digest(p) for p in root.rglob("*")
            if p.is_file() and p.suffix.lower() in (".slf", ".pcx", ".tga", ".ini", ".sti", ".png", ".7z")}


def image_probe(run, reference=False):
    kind = run.args.profile
    cases = {"png": png_vfs, "raster": raster_vfs}[kind]
    with tempfile.TemporaryDirectory(dir=CACHE) as temporary:
        results = {}
        hashes = {}
        for side in (("reference", "cpp", "rust") if reference else ("cpp", "rust")):
            link = GameLink(run, CACHE / side, Path(temporary))
            cases.check_backend(link, side)
            main = link.one("/p710_native_game.dir/NativeMain.cpp.o")
            flags = ["-iquote", CACHE / "source/platform/linux", "-iquote", CACHE / "source/sgp"]
            names = set(cases.expected_calls(side))
            if names:
                flags.append("-DP710_COUNT_IMAGE")
                compile_counters(link, names, subset=True)
            probe = link.compile(main, "platform/linux/NativeMain.cpp", kind + "_vfs", flags)
            link.inputs[link.inputs.index(main)] = probe
            game = link.link(sorted(names), adapters={} if side == "reference" else None)
            for name, order in cases.CASES.items():
                root = link.work / name
                args = cases.fixtures(root, order)
                before = fixture_hashes(root)
                label = side + f"-{kind}-" + name
                result = run(label, [game, *args])
                if kind == "png":
                    require(result == cases.OUTPUT, "Unerwartete Anzahl von PNG- und JPC-Prüfungen")
                require(fixture_hashes(root) == before, "Geänderte VFS-Eingaben")
                counters = root / "profile/rust-calls.dat"
                require(counters.exists() == bool(names), "Unerwartete Zählerdatei im Bildvergleich")
                counts = cases.verify_calls(side, counters.read_text() if names else "")
                run.info.setdefault(f"{kind}_abi", {})[label] = counts
                data = (root / f"profile/Temp/{kind}.bin").read_bytes()
                hashes[name] = cases.verify(name, data)
                require(results.setdefault(name, data) == data, f"Abweichende VFS-Ausgabe bei {name}")
        run.info[f"{kind}_sha256"] = hashes
        run.info[f"{kind}_bytes"] = {name: len(blob) for name, blob in results.items()}
        run.info[f"{kind}_reference"] = reference
