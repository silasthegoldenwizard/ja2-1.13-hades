"""Frühe Ausstiege von RunNativeMain mit den regulären Spiellinks prüfen."""

import hashlib
import tempfile
from pathlib import Path

from game_probe import GameLink
from parity_cache import CACHE, require


def cases(profile, assets):
    roots = ["--profile", profile, "--settings", profile, "--temp", profile / "Maps/Temp", "--assets", assets]
    validate = (0, 0, 0, 2, 0)
    failed = (4, 0, 1, 11, 1)
    partial = (validate, (1, 0, 0, 4, 0), (4, 3, 1, 9, 1), (5, 0, 1, 10, 1), (6, 0, 1, 11, 1))
    yield "hilfe", ["--help", "--check-profile"], None, ((0, 1, 0, 1, 0),)
    yield "profil", roots + ["--check-profile"], None, (validate, (1, 1, 0, 3, 0))
    yield "argument", ["--help", "--profile"], "Missing root for --profile", (failed,)
    yield "ohne-pfad", ["--check-profile"], "Every native root must be an explicit absolute directory: ", (validate, failed)
    yield "faktor", roots + ["--NATIVE_UI_SCALE=0"], "NATIVE_UI_SCALE must be between1 and4", partial
    yield "anzeige", roots + ["--NATIVE_DISPLAY=lower"], "NATIVE_DISPLAY must be primary or upper", partial


def counters(steps, partial):
    rows = (*steps, (int(partial),) * 6)
    return "".join(" ".join(map(str, row)) + "\n" for row in rows).encode()


def verify_case(root, error, partial, output, expected, stderr):
    file = root / "CrashReports/crash_report_001.txt"
    diagnostic = b""
    if partial:
        diagnostic = b"P710 crash report written: CrashReports/crash_report_001.txt\n"
        require(file.is_file() and b"detail " + error.encode() in file.read_bytes().splitlines(),
                "Erste Diagnose fehlt im privaten Fehlerbericht")
    else:
        require(not file.parent.exists(), "Fehlerbericht vor Installation")
    if error:
        diagnostic += f"Native startup/runtime failure: {error}\n".encode()
    require(output == expected and stderr == diagnostic, "Falscher Ausstieg, Status oder Diagnose des Hauptprogramms")


def main_probe(run):
    with tempfile.TemporaryDirectory(dir=CACHE) as temporary:
        for side in ("cpp", "rust"):
            link = GameLink(run, CACHE / side, Path(temporary), tag="hauptprogramm")
            main = link.one("/p710_native_game.dir/NativeMain.cpp.o")
            flags, wrappers = [], ["main"]
            if side == "rust":
                flags.extend(["-DJA2_PROBE_PLATFORM", "-iquote", link.build / "generated"])
                wrappers.extend(["ja2_platform_main", "ja2_platform_step"])
            link.inputs.insert(0, link.compile(main, "platform/linux/NativeMain.cpp", "main_probe", flags))
            game = link.link(wrappers)
            results = {}
            profile, assets = link.work / "profile", link.work / "assets"
            assets.mkdir()
            for name, args, error, steps in cases(profile, assets):
                label = f"{side}-hauptprogramm-{name}"
                partial = name in ("faktor", "anzeige")
                for path in ("Temp", "Maps/Temp", "ShadeTables"):
                    (profile / path).mkdir(parents=True)
                if partial:
                    (profile / "Ja2.ini").write_text("[Ja2 Settings]\nLANGUAGE=ENGLISH\nSCREEN_RESOLUTION=4\n")
                    (profile / "vfs_config.ini").write_text("[vfs]\n")
                data = run(label, [game, *args], expected=int(error is not None), separate=True)
                err = (run.path / (label + ".stderr.log")).read_bytes()
                text = (run.path / f"{side}-{name}.log").read_bytes() if not error else b""
                expected = text + (counters(steps, partial) if side == "rust" else b"")
                verify_case(profile, error, partial, data, expected, err)
                results[name] = dict(aufrufe=len(steps) if side == "rust" else 0,
                                     diagnose=hashlib.sha256(err).hexdigest(), teilstart=partial)
                profile.rename(link.work / name)
            run.info.setdefault("hauptprogramm", {})[side] = results
        cpp, rust = (run.info["hauptprogramm"][side] for side in ("cpp", "rust"))
        require(all(cpp[name]["diagnose"] == rust[name]["diagnose"] for name in cpp),
                "Die Hauptprogramme melden unterschiedliche Fehler")
