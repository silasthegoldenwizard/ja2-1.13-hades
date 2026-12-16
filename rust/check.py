"""Ohne Unterbefehl laufen rustfmt, Cargo-Tests, Clippy und git diff --check."""

import argparse
import json
import re
import subprocess as sp
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / ".local-build/aktuell"
BUILD = BASE / "build"
SOURCE = BASE / "engine-source"
MANIFEST = ["--manifest-path", "rust/Cargo.toml"]
WORKSPACE = [*MANIFEST, "--workspace", "--locked", "--offline"]


def cargo_log(*args):
    # Beide Kanäle gemeinsam erfassen, damit die Diagnose in Reihenfolge bleibt.
    result = sp.run(["cargo", *args], cwd=ROOT, stdout=sp.PIPE, stderr=sp.STDOUT)
    if result.returncode:
        sys.stdout.buffer.write(result.stdout)
        result.check_returncode()
    return result.stdout


def cargo_test():
    log = cargo_log("test", *WORKSPACE)
    counts = re.findall(rb"^running (\d+) tests?$", log, re.M)
    skipped = re.findall(rb"^test .* \.\.\. ignored.*$", log, re.M)
    rows = re.findall(
        rb"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; "
        rb"0 measured; 0 filtered out; finished in .+$", log, re.M
    )
    # Nur die bekannten Fortschritts- und Ergebniszeilen von Cargo ausblenden.
    routine = (b"Compiling ", b"Finished ", b"Running ", b"Doc-tests ", b"running ", b"test ")
    unexpected = any(line.strip() and not line.lstrip().startswith(routine)
                     for line in log.splitlines())
    passed = sum(int(p) for p, _ in rows)
    ignored = sum(int(i) for _, i in rows)
    complete = bool(rows) and list(map(int, counts)) == [int(p) + int(i) for p, i in rows]
    if unexpected or not complete or len(skipped) != ignored:
        sys.stdout.buffer.write(log)
        return
    print(f"Cargo  {passed} bestanden, {ignored} ignoriert ({len(rows)} Testgruppen)", flush=True)
    for line in skipped:
        sys.stdout.buffer.write(line + b"\n")


def call_sites():
    # Exakte Linux-x86-64-Symbole, damit z. B. CopyBackgroundBuffers herausfällt.
    exe = BUILD / "p710_native_game"
    native = "_Z15Blt16BPPTo16BPPPtjS_jiiiijj"
    rust = "ja2_blt16_to_16"
    pattern = rf"\s(?:callq?|jmpq?)\s+[a-f0-9]+ <({native}|{rust})>$"
    with sp.Popen(["objdump", "-d", "--no-show-raw-insn", exe], stdout=sp.PIPE) as obj:
        hits = sp.run(["rg", "--no-config", pattern], stdin=obj.stdout, stdout=sp.PIPE, text=True)
    if obj.returncode:
        raise SystemExit("Das Spielprogramm konnte nicht disassembliert werden.")
    if hits.returncode == 1:
        raise SystemExit("Keine direkten Blitter-Aufrufe im Spielprogramm gefunden.")
    hits.check_returncode()
    calls = hits.stdout.splitlines()
    for symbol in (native, rust):
        if not any(line.endswith(f"<{symbol}>") for line in calls):
            raise SystemExit(f"Kein direkter Aufruf von {symbol}. Debug-Build und BLIT prüfen.")

    addresses = [line.split(":")[0].strip() for line in calls]
    data = sp.check_output(["addr2line", "-C", "-f", "-e", exe, *addresses], text=True)
    locations = data.splitlines()
    if len(locations) != 2 * len(calls):
        raise SystemExit("Unvollständige Debug-Informationen für die Blitter-Aufrufe.")
    for call, name, location in zip(calls, locations[::2], locations[1::2]):
        if name == "??" or not Path(location).is_relative_to(SOURCE) or location.endswith(":0"):
            raise SystemExit(f"Keine eindeutige Debug-Position für {location}")
        name = name.removeprefix("(anonymous namespace)::").split("(")[0]
        suffix = " -> " + rust if call.endswith(f"<{rust}>") else ""
        yield f"{Path(location).relative_to(SOURCE)} {name}{suffix}"


def blitter_tests():
    found = sp.run(
        ["rg", "--no-config", "--no-ignore", "-l", "-w", "-g", "**/tests/**/*.cpp",
         "-g", "!**/target/**", "Blt16BPPTo16BPP", SOURCE, ROOT / "rust"],
        stdout=sp.PIPE, text=True,
    )
    if found.returncode == 1:
        raise SystemExit("Keine C++-Testquellen für Blt16BPPTo16BPP gefunden.")
    found.check_returncode()
    paths = set(found.stdout.splitlines())
    targets = {}
    for item in json.loads((BUILD / "compile_commands.json").read_bytes()):
        if item["file"] in paths:
            match = re.search(r"CMakeFiles/([^/]+)\.dir/", item["output"])
            if match:
                targets.setdefault(match[1], set()).add(item["file"])

    listing = sp.check_output(["ctest", "--test-dir", BUILD, "--show-only=json-v1"])
    tests = {}
    for test in json.loads(listing)["tests"]:
        disabled = any(p["name"] == "DISABLED" and p["value"] for p in test.get("properties", []))
        if not disabled and test.get("command"):
            target = Path(test["command"][0]).name
            if target in targets:
                tests[test["name"]] = targets[target]
    missing = paths.difference(*tests.values())
    if missing or not tests:
        raise SystemExit("Fehlende CTest-Zuordnung für " + ", ".join(sorted(missing)))
    return tests


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command")
    commands.add_parser("test", help="Nur Cargo-Tests mit kompakter Erfolgsmeldung")
    blit = commands.add_parser("blitter", help="Direkte RGB565-Aufrufe und Testziele anzeigen")
    blit.add_argument("--ctest", action="store_true", help="Die zugeordneten CTests ausführen")
    args = parser.parse_args()
    if args.command == "blitter":
        if not (BUILD / "p710_native_game").is_file():
            raise SystemExit(f"Gemeinsamer Debug-Build fehlt. Siehe {BASE / 'README.md'}")
        tests = blitter_tests()
        print(*call_sites(), sep="\n")
        for name, paths in tests.items():
            print(name, *(Path(p).name for p in sorted(paths)), flush=True)
        if args.ctest:
            pattern = "^(" + "|".join(map(re.escape, tests)) + ")$"
            sp.run(["ctest", "--test-dir", BUILD, "-R", pattern, "--no-tests=error",
                    "--output-on-failure"], check=True)
    elif args.command == "test":
        cargo_test()
    else:
        sp.run(["cargo", "fmt", *MANIFEST, "--all", "--", "--check"], cwd=ROOT, check=True)
        cargo_test()
        sys.stdout.flush()
        log = cargo_log("clippy", *WORKSPACE, "--all-targets", "--", "-D", "warnings")
        if any(not line.lstrip().startswith((b"Checking ", b"Compiling ", b"Finished "))
               for line in log.splitlines()):
            sys.stdout.buffer.write(log)
            sys.stdout.flush()
        sp.run(["git", "diff", "--check"], cwd=ROOT, check=True)
        print("rustfmt, Clippy und git diff --check bestanden")


if __name__ == "__main__":
    try:
        main()
    except sp.CalledProcessError as error:
        sys.exit(error.returncode if error.returncode > 0 else 128 - error.returncode)
    except (OSError, ValueError) as error:
        sys.exit(str(error))
