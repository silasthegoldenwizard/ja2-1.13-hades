"""Gemeinsamer, bytegeprüfter Enginebaum für die lokalen P710-Builds."""

import fcntl
import hashlib
import json
import os
import re
import runpy
import shutil
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
RUST = ROOT / "rust"
CACHE = ROOT / ".local-build/current-dev"
PREPARE = RUST / "prepare-current-engine.py"
BASE = Path.home() / "workspace/ja2-native-core"
DEPS = Path.home() / "workspace/ja2-build-deps"
ENGINE = runpy.run_path(str(PREPARE))
EXPECTED = ENGINE["EXPECTED_FILE_COUNT"], ENGINE["EXPECTED_TREE_SHA256"]
FOUNDATION_SWITCHES = ("SLF", "STCI", "BLIT", "ETRLE_BLIT", "CLOCK", "GAME_TIMER", "ENCRYPTED_TEXT",
                       "PALETTE", "XML_TEXT", "NATIVE_TEXT", "NATIVE_FORMAT", "SURFACE", "PCX_TGA", "PNG", "INI", "SCROLL", "FONT", "VIEWPORT", "INPUT", "AUDIO", "FILEMAN")
SWITCHES = (*FOUNDATION_SWITCHES, "KIT", "CAPABLE_ENEMY", "RECOIL", "SAVE", "EVENTS", "LAPTOP", "MAP", "PLATFORM")


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def directory(path):
    require(not path.is_symlink(), f"Kein Symlink als Arbeitsverzeichnis erlaubt {path}")
    path.mkdir(exist_ok=True)
    return path


@contextmanager
def locked(cache):
    directory(cache.parent)
    directory(cache)
    with open(cache / "lauf.lock", "a", opener=no_follow) as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise RuntimeError(f"Ein anderer Prüflauf nutzt bereits {cache}") from None
        yield


def no_follow(path, flags):
    return os.open(path, flags | os.O_NOFOLLOW, 0o600)


def write_atomic(path, text):
    with tempfile.NamedTemporaryFile("w", dir=path.parent, delete=False) as handle:
        handle.write(text)
    os.replace(handle.name, path)


def input_hash():
    digest = hashlib.sha256()
    for folder, dirs, files in os.walk(RUST):
        dirs[:] = sorted(set(dirs) - {"target", "__pycache__"})
        for name in sorted(files):
            path = Path(folder) / name
            if name == "CMakeLists.txt" or path.suffix in (
                ".cmake", ".py", ".sh", ".rs", ".toml", ".lock", ".c", ".cpp", ".h"
            ):
                digest.update(os.fsencode(path.relative_to(RUST)) + b"\0")
                digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def checked_tree(path):
    require(path.is_dir() and not path.is_symlink(), f"Unbekannter Quellpfad {path}")
    for entry in path.rglob("*"):
        require(not entry.is_symlink() and (entry.is_dir() or entry.is_file()),
                f"Unzulässiger Eintrag im Quellbaum {entry}")
    return ENGINE["tree_state"](path)


def keep_times(new, current):
    kept = 0
    for path in new.rglob("*"):
        old = current / path.relative_to(new)
        if (path.is_file() and old.is_file() and path.stat().st_mode == old.stat().st_mode
                and path.read_bytes() == old.read_bytes()):
            stat = old.stat()
            os.utime(path, ns=(stat.st_atime_ns, stat.st_mtime_ns))
            kept += 1
    return kept


def sync_source(cache, expected, reconstruct, fresh):
    current = cache / "source"
    stamp = cache / "source.sha256"
    backup = cache / "source.previous"
    require(not os.path.lexists(backup), f"Vorheriger Quellbaum noch vorhanden {backup}")
    prior = None
    if os.path.lexists(current):
        require(stamp.is_file() and not stamp.is_symlink(), f"Unbekannter Quellbaum {current}")
        prior = checked_tree(current)
        require(prior[1] == stamp.read_text().strip(),
                f"Lokale Änderungen bleiben erhalten. Prüfe {current}")
        if prior == expected and not fresh:
            return "wiederverwendet", prior[0]
    with tempfile.TemporaryDirectory(dir=cache) as tmp:
        new = Path(tmp) / "new"
        reconstruct(new)
        require(checked_tree(new) == expected, "Falscher Baum nach Rekonstruktion")
        if prior == expected:
            return "frisch rekonstruiert und identisch", prior[0]
        kept = 0
        # Nur einen selbst erzeugten und unveränderten Baum ersetzen.
        publish = ENGINE["publish"]
        if prior:
            kept = keep_times(new, current)
            require(checked_tree(current) == prior, "Quellbaum während des Abgleichs geändert")
            publish(current, backup)
        try:
            publish(new, current)
        except BaseException:
            if prior and not os.path.lexists(current):
                publish(backup, current)
            raise
        write_atomic(stamp, expected[1] + "\n")
        if prior:
            shutil.rmtree(backup)
    return "aktualisiert" if prior else "erstellt", kept


def prepare(run, fresh):
    ENGINE["verify_inputs"](BASE)

    def reconstruct(new):
        run("rekonstruktion", [sys.executable, "-B", PREPARE, "--base-repo", BASE, "--output", new])

    status, kept = sync_source(CACHE, EXPECTED, reconstruct, fresh)
    return dict(status=status, dateien=EXPECTED[0], sha256=EXPECTED[1], zeitstempel=kept,
                referenz=ENGINE["CPP_COMMIT"], patches=len(ENGINE["PATCHES"]))


def engine_options(switch, variant):
    options = {
        "P710_RUST_WORKSPACE": str(RUST),
        "P710_SANITIZERS": "ON" if variant == "sanitizer" else "OFF",
        "P710_STCI_DEFLATE_COMPARE": "ON",
        "P710_MULTIPLAYER": "OFF", "P710_VFS": "ON", "BFVFS_WITH_SLF": "ON",
        "SDL3_DIR": f"{DEPS}/sdl3-x11-linked/prefix/lib/cmake/SDL3",
        "P710_FFMPEG_ROOT": f"{DEPS}/ffmpeg-7.1.5-movies/prefix",
    }
    require(switch in SWITCHES or switch == "ALL", f"Unbekannter Schalter {switch}")
    require(variant in ("cpp", "rust", "sanitizer"), f"Unbekannte Variante {variant}")
    for name in SWITCHES:
        disabled = variant == "cpp" and switch in (name, "ALL")
        options[f"P710_RUST_{name}"] = "OFF" if disabled else "ON"
    return options


def verify_config(build, expected):
    contents = (build / "CMakeCache.txt").read_text()
    actual = dict(re.findall(r"^([A-Za-z0-9_]+):[^=\n]+=(.*)$", contents, re.M))
    for key, value in expected.items():
        require(actual.get(key) == value, f"Falscher CMake-Cache in {build.name} für {key}")
    extra = {key for key in actual if key.startswith("P710_RUST_")} - expected.keys()
    require(not extra, f"Ungeprüfte Rust-Schalter im CMake-Cache {sorted(extra)}")


def configure(build, source, options, run):
    directory(build)
    options = {
        "CMAKE_BUILD_TYPE": "Debug", "CMAKE_EXPORT_COMPILE_COMMANDS": "ON",
        "CMAKE_C_COMPILER": shutil.which("clang-23"),
        "CMAKE_CXX_COMPILER": shutil.which("clang++-23"),
        "P710_FREETYPE_ROOT": f"{DEPS}/freetype-2.15.0-system-zlib/prefix",
        "P710_LIBPNG_ROOT": f"{DEPS}/libpng-1.6.59-portable/prefix",
        **options,
    }
    require(all(options.values()), "Clang 23 und Clang++ 23 müssen installiert sein")
    command = ["cmake", "-G", "Ninja", "-S", str(source), "-B", str(build)]
    command += [f"-D{key}={value}" for key, value in options.items()]
    expected = dict(options, CMAKE_HOME_DIRECTORY=str(source), CMAKE_GENERATOR="Ninja")
    stamp = build / "konfiguration.sha256"
    key = hashlib.sha256(json.dumps([command, EXPECTED]).encode()).hexdigest()
    if (not (build / "build.ninja").is_file() or not stamp.is_file()
            or stamp.read_text().strip() != key):
        run(f"{build.name}-cmake", command, build)
        verify_config(build, expected)
        write_atomic(stamp, key + "\n")
    verify_config(build, expected)
    return expected
