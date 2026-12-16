"""Synthetische VFS-Profile und unabhängige Sollbytes für CIniReader unter Linux x86-64.

Mit rust/ im Python-Suchpfad erzeugt fixtures(root, name) die Eingaben.
verify(name, data) prüft den vollständigen Inhalt von profile/Temp/ini.bin.
"""

import hashlib
import struct
import tempfile
from pathlib import Path

from playtest.vfs import archive


# Von unten nach oben. Der zweite Wert bezeichnet die höchste vorhandene Override-Datei.
CASES = {
    "mod": (("base", "mod"), "mod"),
    "basis": (("mod", "base"), "base"),
    "archiv": (("base", "mod", "archive"), "archive"),
    "lose": (("archive", "base", "mod"), "mod"),
    "profil": (("base", "mod", "archive", "user"), "user"),
    "geteilt": (("base", "mod", "archive", "user"), "archive"),
}
SOURCES = {"base": 17, "mod": 29, "archive": 43, "user": 61}
SLF = {"ja2_slf_decode_header", "ja2_slf_decode_entry"}


def files(source, override=True):
    number = SOURCES[source]
    choice = (f"[Scope]\norigin = {source}\nwinner = {source}.ini\n"
              f"chain += {source}\n{source} = {number}\n")
    yield "Config.dir/Choice.part.ini", choice.encode()
    if override:
        yield "Config.dir/Choice.part.Override", (
            f"[Scope]\nwinner = {source}.override\nov_{source} = {number + 100}\n").encode()
    for path, offset in (("NoSuffix", 0), ("NoSuffix.Override", 100), ("Final.", 200),
                         ("Final.Override", 300), ("Only.Override", 400)):
        yield "Config.dir/" + path, f"[Scope]\nvalue = {number + offset}\n".encode()
    values = (
        f"[Numbers]\nsource = {number}\nprefix = 18tail\nbad = invalid\n"
        "minimum = -2147483648\nmaximum = 2147483647\nu8 = 255\nu16 = 65535\nu32 = 4294967295\n"
        "zero = 0\nlow = -3.125\nhigh = 7.5\nround = 1.000000059604644775390625\n"
        "[Flags]\non = TrUe\noff = fAlSe\nnumeric = 1\nunknown = vielleicht\n"
        "[Text]\nword = abcdefgh\nutf8 = Aä🌍B\nempty = \nliteral = 100% %s%n\n"
        "long = " + "x" * 300 + "\n"
        "[Arrays]\nmixed = 1.5, -2.25, 3e1, +4tail\nspaces = 1 2, - 3, 0x10, 4e+1\n"
        "partial = 3, -5, bad, 9\ndoubleComma = 4,,9\ntrailing = 8,\n"
        "overflow = 7, 2147483648, 8\nfloatOverflow = 6, 9e99, 8\n"
        "cut = 7," + "1," * 254 + "2,9\n")
    yield "Config.dir/Values.ini", values.replace("\n", "\r\n").encode()


def fixtures(root, name):
    """Ein frisches Dateisystem je Prozess isoliert die globale Merge-Registrierung."""
    root = Path(root).absolute()
    order, overlay = CASES[name]
    profile, assets = root / "profile", root / "assets"
    for subdir in ("Maps/Temp", "Temp", "ShadeTables"):
        (profile / subdir).mkdir(parents=True)
    for source in order:
        if source == "archive":
            continue
        folder = profile if source == "user" else assets / source
        (folder / "Config.dir").mkdir(parents=True)
        for path, payload in files(source, source != "user" or overlay == "user"):
            (folder / path).write_bytes(payload)
    layers = [s for s in order if s != "user"]
    if name != "basis":
        layers.append("user")
    config = (f"[vfs_config]\nPROFILES = {','.join(layers)}\n"
              "[PROFILE_user]\nNAME = user\nWRITE = true\n[LOC_files]\nTYPE = DIRECTORY\nPATH = \n")
    for source in ("base", "mod"):
        config += (f"[PROFILE_{source}]\nNAME = {source}\nPROFILE_ROOT = {assets / source}\n"
                   "LOCATIONS = files\n")
    if "archive" in order:
        (assets / "settings.slf").write_bytes(archive(b"INI fixture", list(files("archive"))))
        config += (f"[PROFILE_archive]\nNAME = archive\nPROFILE_ROOT = {assets}\nLOCATIONS = settings\n"
                   "[LOC_settings]\nTYPE = LIBRARY\nPATH = settings.slf\n"
                   "VFS_PATH = settings.slf\nMOUNT_POINT = \n")
    (profile / "vfs_config.ini").write_text(config, encoding="utf-8")
    return ["--profile", profile, "--settings", profile, "--temp", profile / "Maps/Temp", "--assets", assets]


def expected(name):
    """Feste Ergebnisse ohne INI-Parser, VFS-Anfragen oder Daten aus dem Vergleichslauf."""
    order, overlay = CASES[name]
    winner = order[-1]
    source = SOURCES[winner]
    lines, errors = [], []

    def emit(key, data):
        lines.append(f"{key} {len(errors)} {data.hex()}\n".encode())

    def scalar(key, fmt, value):
        emit(key, struct.pack("<" + fmt, value))

    for label, merge, override in (("plain", False, True), ("yes", False, False), ("no", False, False),
                                   ("merged", True, True), ("mergedYes", True, False), ("mergedNo", True, False)):
        active = order if merge else (winner,)
        scalar(label + ".found", "B", 1)
        values = {"origin": winner, "winner": overlay + ".override" if override else winner + ".ini",
                  "chain": ", ".join(active)}
        for layer, number in SOURCES.items():
            values[layer] = str(number) if layer in active else "-"
        for layer, number in SOURCES.items():
            values["ov_" + layer] = str(number + 100) if override and layer == overlay else "-"
        for key, text in values.items():
            emit(label + "." + key, text.encode().ljust(48, b"\0"))

    for path, normal, forced in (("Config.dir/NoSuffix", source + 100, source),
                                 ("Config.dir\\NoSuffix", source + 100, source),
                                 ("Config.dir/Final.", source + 300, source + 200),
                                 ("Config.dir/Only.ini", source + 400, -1),
                                 ("Config.dir/Missing.ini", -1, -1)):
        for suffix, value in (("plain", normal), ("forced", forced)):
            key = path + "." + suffix
            scalar(key + ".found", "B", forced != -1)
            scalar(key + ".value", "i", value)
    scalar("missingMerge.found", "B", 1)
    scalar("values.found", "B", 1)
    scalar("source", "i", source)
    scalar("prefix", "i", 18)
    scalar("minimum", "i", -2147483648)
    scalar("maximum", "i", 2147483647)

    def bounded(label, fmt, key, read, low, high, used):
        errors.append(f'The value [Numbers][{key}] = "{read}" in file [Config.dir/Values.ini] '
                      f'is outside the valid range [{low} , {high}].  {used} will be used.')
        scalar(label, fmt, used)

    bounded("negative", "i", "minimum", -2147483648, -11, 12, -11)
    bounded("positive", "i", "maximum", 2147483647, -11, 12, 12)
    bounded("missing", "i", "absent", 33, -11, 12, 12)
    bounded("reversed", "i", "bad", 5, 9, -3, 9)
    scalar("u8", "B", 255)
    scalar("u16", "H", 65535)
    scalar("u32", "I", 4294967295)
    bounded("u8.high", "B", "u16", 65535, 10, 200, 200)
    bounded("u16.high", "H", "u32", 4294967295, 10, 60000, 60000)
    bounded("u32.high", "I", "u32", 4294967295, 10, 3000000000, 3000000000)
    bounded("u8.low", "B", "zero", 0, 10, 200, 10)
    bounded("u16.low", "H", "zero", 0, 10, 60000, 10)
    bounded("u32.low", "I", "bad", 3, 10, 3000000000, 10)
    for kind, fmt in (("float", "f"), ("double", "d")):
        bounded(kind + ".low", fmt, "low", -3.125, -2, 2, -2)
        bounded(kind + ".high", fmt, "high", 7.5, -2, 2, 2)
    scalar("float.round", "f", 1.0)
    scalar("double.round", "d", 1 + 2**-24)
    scalar("float.default", "f", -0.0)
    scalar("double.default", "d", 1.25)
    scalar("double.nan", "Q", 0x7ff8000000000000)
    scalar("true", "B", 1)
    scalar("false", "B", 0)
    scalar("silent", "B", 1)
    for key, text, fallback in (("numeric", "1", False), ("unknown", "vielleicht", True), ("absent", "", False)):
        errors.append(f'The value [Flags][{key}] = "{text}" in file [Config.dir/Values.ini] '
                      f'is neither TRUE nor FALSE.  The value {str(fallback).upper()} will be used.')
        scalar("missing.flag" if key == "absent" else key, "B", fallback)

    utf8 = b"A\xc3\xa4\xf0\x9f\x8c\x8dB"
    for key, data in (("word", b"abcdefgh"), ("utf8", utf8), ("empty", b""),
                      ("literal", b"100% %s%n"), ("absent", b"fallback")):
        for capacity in (0, 1, 3, 6, 9, 18):
            payload = data[:capacity - 1] + b"\0" if capacity else b""
            emit(f"{key}.{capacity}", b"<" + payload.ljust(18, b"Z") + b">")
    emit("legacy.long", b"x" * 254 + b"\0")
    emit("legacy.utf8", utf8.ljust(255, b"\0"))

    # Die 511 Nutzbytes des Eingabepuffers enden direkt nach der 2.
    cut = [7] + [1] * 254 + [2]
    arrays = [
        ("mixed", [1, -2, 3, 4], [1.5, -2.25, 30, 4], ""),
        ("spaces", [12, -3, 0, 4], [12, -3, 16, 40], ""),
        ("partial", [3, -5, 0], [3, -5, 0], "if"),
        ("doubleComma", [4, 0], [4, 0], "if"),
        ("trailing", [8, 0], [8, 0], "if"),
        ("overflow", [7, 0], [7, 2147483648, 8], "i"),
        ("floatOverflow", [6, 9, 8], [6, 0], "f"),
        ("absent", [0], [0], "if"),
        ("cut", cut, cut, ""),
    ]
    for key, integers, floats, invalid in arrays:
        for fmt, values in (("i", integers), ("f", floats)):
            if fmt in invalid:
                errors.append(f"There was an error reading array [Arrays][{key}] in file "
                              "[Config.dir/Values.ini]. Defaulting to [0].")
            emit(fmt + "." + key, struct.pack(f"<{len(values)}{fmt}", *values))
    scalar("cleared", "i", 73)
    while errors:
        emit("diagnostic", errors[-1].encode())
        errors.pop()
    return b"".join(lines)


def verify(name, data):
    wanted = expected(name)
    if data != wanted:
        offset = next((i for i, (a, b) in enumerate(zip(data, wanted)) if a != b),
                      min(len(data), len(wanted)))
        line = wanted.count(b"\n", 0, offset)
        actual = data.splitlines(keepends=True)
        target = wanted.splitlines(keepends=True)
        raise RuntimeError(f"INI-Abweichung in {name}, Byte {offset}, Zeile {line + 1}, "
                           f"Soll {target[line:line+1]!r}, Ist {actual[line:line+1]!r}")
    return hashlib.sha256(data).hexdigest()


def fixture_hashes(root):
    return {p.relative_to(root): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in root.rglob("*") if p.is_file()
            and (p.is_relative_to(root / "assets") or p.is_relative_to(root / "profile/Config.dir")
                 or p == root / "profile/vfs_config.ini")}


INI = {"ja2_ini_" + key: n for key, n in (
    ("boolean", 6), ("f32", 4), ("f64", 5), ("i32", 6), ("override_prefix", 8),
    ("split_array", 18), ("numbers", 18), ("text_len", 111), ("u32", 9))}


INI_SYMBOLS = set(INI) | {"ja2_ini_layer"}
MOUNT = {"ja2_ini_mount", "ja2_ini_virtual_path"}


def verify_calls(side, name, rows):
    expected_counts = {}
    if side != "reference":
        stored = "archive" in CASES[name][0]
        expected_counts = {"ja2_slf_decode_header": int(stored), "ja2_slf_decode_entry": 8 if stored else 0}
    if side == "rust":
        expected_counts.update(INI)
        layers = len(set(CASES[name][0]) | {"user"})
        expected_counts["ja2_ini_layer"] = 14 * 2 + 4 * (layers + 1)
    wanted = {symbol: {"aufrufe": total, "status_abweichend": 0}
              for symbol, total in expected_counts.items()}
    if side == "rust":
        from playtest.calls import ACTION_FIELDS
        readonly = layers - 1
        writer = int(name != "basis")
        actions = (0, 1, 1, readonly + writer, writer, readonly, readonly, 1 - writer, writer, 1, 0, 0, 0, 0, 0, 0)
        wanted["ja2_ini_mount"] = {"aufrufe": sum(actions), "status_abweichend": 0,
                                   **dict(zip(ACTION_FIELDS["ja2_ini_mount"], actions, strict=True))}
        wanted["ja2_ini_virtual_path"] = {"aufrufe": 3 * readonly, "status_abweichend": 0}
    if rows != wanted:
        raise RuntimeError(f"Falsche Aufrufe bei {side}/{name}. Soll {wanted}, Ist {rows}")


def run_cases(run, game, work, side, names=()):
    """Ein Spielobjekt mit ausgetauschtem Einstieg in sechs getrennten Prozessen prüfen."""
    from playtest.calls import parse

    hashes, counts = {}, {}
    for name in CASES:
        root = work / name
        args = fixtures(root, name)
        before = fixture_hashes(root)
        run(side + "-ini-" + name, [game, *args])
        if fixture_hashes(root) != before:
            raise RuntimeError(f"Veränderte VFS-Eingaben bei {side}/{name}")
        hashes[name] = verify(name, (root / "profile/Temp/ini.bin").read_bytes())
        counter = root / "profile/rust-calls.dat"
        if counter.exists() != bool(names):
            raise RuntimeError(f"Unerwartete Zählerdatei bei {side}/{name}")
        rows = parse(counter.read_text(), set(names)) if names else {}
        verify_calls(side, name, rows)
        counts[name] = rows
    return {"sha256": hashes, "aufrufe": counts}


def ini_probe(run, reference=False, *, ini_symbols):
    """Privater Spielvergleich. ini_symbols benennt die tatsächlich erwarteten Rust-Exporte."""
    from game_probe import GameLink
    from parity_cache import CACHE
    from playtest.calls import compile_counters

    if set(ini_symbols) != INI_SYMBOLS:
        raise RuntimeError("Die INI-Prüfung deckt andere Exporte als das Profil ab")
    results = {}
    with tempfile.TemporaryDirectory(dir=CACHE) as temporary:
        for side in (("reference", "cpp", "rust") if reference else ("cpp", "rust")):
            link = GameLink(run, CACHE / side, Path(temporary))
            main = link.one("/p710_native_game.dir/NativeMain.cpp.o")
            link.one("/Utils/INIReader.cpp.o")
            args = ["-iquote", CACHE / "source/platform/linux"]
            names = set() if side == "reference" else SLF.copy()
            if side == "rust":
                names.update(ini_symbols | MOUNT)
            if names:
                args.append("-DP710_COUNT_INI")
                compile_counters(link, names, subset=True)
            obj = link.compile(main, "platform/linux/NativeMain.cpp", "ini_vfs", args)
            link.inputs[link.inputs.index(main)] = obj
            game = link.link(sorted(names), adapters={} if side == "reference" else None)
            results[side] = run_cases(run, game, link.work, side, names)
    run.info["ini_vfs"] = results
    return results
