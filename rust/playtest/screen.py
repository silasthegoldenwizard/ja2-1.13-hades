"""Geometrie und Fehlermeldungen aus der echten Spielinitialisierung vergleichen."""

import tempfile
from pathlib import Path

from game_probe import GameLink
from parity_cache import CACHE, require


def screen_cases():
    window, full = "/WINDOW", "/FULLSCREEN"
    default, monitor = (640, 480), (1920, 1080)
    geometry = "Resolution exceeds native input geometry"
    layout = "Cannot derive native layout for the selected display"
    scale_error = "NATIVE_UI_SCALE must be between1 and4"
    target_error = "NATIVE_DISPLAY must be primary or upper"

    for resolution, (name, *values) in enumerate((
        ("vorgabe-null", 640, 480, 0, 0, 0, 0, 640, 480),
        ("vorgabe-eins", 960, 540, 160, 30, 160, 30, 640, 480),
        ("vorgabe-zwei", 800, 600, 80, 60, 0, 0, 800, 600),
        ("vorgabe-drei", 1024, 600, 192, 60, 112, 0, 800, 600),
        ("vorgabe-vier", 1280, 720, 320, 120, 240, 60, 800, 600),
        ("vorgabe-fuenf", 1024, 768, 192, 144, 0, 0, 1024, 768),
        ("vorgabe-sechs", 1280, 768, 320, 144, 128, 0, 1024, 768),
        ("vorgabe-sieben", 1360, 768, 360, 144, 168, 0, 1024, 768),
        ("vorgabe-acht", 1366, 768, 363, 144, 171, 0, 1024, 768),
        ("vorgabe-neun", 1280, 800, 320, 160, 128, 16, 1024, 768),
        ("vorgabe-zehn", 1440, 900, 400, 210, 208, 66, 1024, 768),
        ("vorgabe-elf", 1600, 900, 480, 210, 288, 66, 1024, 768),
        ("vorgabe-zwoelf", 1280, 960, 320, 240, 128, 96, 1024, 768),
        ("vorgabe-dreizehn", 1440, 960, 400, 240, 208, 96, 1024, 768),
        ("vorgabe-vierzehn", 1770, 1000, 565, 260, 373, 116, 1024, 768),
        ("vorgabe-fuenfzehn", 1280, 1024, 320, 272, 128, 128, 1024, 768),
        ("vorgabe-sechzehn", 1360, 1024, 360, 272, 168, 128, 1024, 768),
        ("vorgabe-siebzehn", 1600, 1024, 480, 272, 288, 128, 1024, 768),
        ("vorgabe-achtzehn", 1440, 1050, 400, 285, 208, 141, 1024, 768),
        ("vorgabe-neunzehn", 1680, 1050, 520, 285, 328, 141, 1024, 768),
        ("vorgabe-zwanzig", 1920, 1080, 640, 300, 448, 156, 1024, 768),
        ("vorgabe-einundzwanzig", 1600, 1200, 480, 360, 288, 216, 1024, 768),
        ("vorgabe-zweiundzwanzig", 1920, 1200, 640, 360, 448, 216, 1024, 768),
        ("vorgabe-dreiundzwanzig", 2560, 1440, 960, 480, 768, 336, 1024, 768),
        ("vorgabe-vierundzwanzig", 2560, 1600, 960, 560, 768, 416, 1024, 768),
    )):
        yield name, resolution, window, "primary", 1, default, monitor, (resolution, *values), None

    yield from (
        ("vorgabe-negativ", -1, window, "primary", 1, default, monitor,
         (2, 800, 600, 80, 60, 0, 0, 800, 600), None),
        ("vorgabe-zu-hoch", 26, window, "primary", 1, default, monitor,
         (2, 800, 600, 80, 60, 0, 0, 800, 600), None),
        ("eigenmass-mindestwert", 25, window, "upper", 3, (1, -1), monitor,
         (0, 640, 480, 0, 0, 0, 0, 640, 480), None),
        ("eigenmass-unter-mittelstufe", 25, window, "primary", 1, (799, 599), monitor,
         (0, 799, 599, 79, 59, 79, 59, 641, 481), None),
        ("eigenmass-unter-oberstufe", 25, window, "primary", 1, (1023, 767), monitor,
         (2, 1023, 767, 191, 143, 111, 83, 801, 601), None),
        ("eigenmass-ungerade-oberstufe", 25, window, "primary", 1, (1025, 769), monitor,
         (5, 1025, 769, 192, 144, 0, 0, 1025, 769), None),
        ("eigenmass-genau-grenze", 25, window, "primary", 1, (32768, 768), monitor,
         (5, 32768, 768, 16064, 144, 15872, 0, 1024, 768), None),
        ("eigenmass-ueber-grenze", 25, window, "primary", 1, (32769, 769), monitor,
         (5, 0, 0, 0, 0, 0, 0, 0, 0), geometry),
        ("randlos-einfach-oberstufe-zuerst", 0, full, "primary", 1, default, (1921, 1081),
         (5, 1922, 1082, 641, 301, 449, 157, 1024, 768), None),
        ("randlos-zweifach-breitbildstufe", 24, full, "upper", 2, default, (2561, 1441),
         (4, 1280, 722, 320, 121, 240, 61, 800, 600), None),
        ("randlos-dreifach-hoehenkorrektur", -1, full, "upper", 3, default, (3001, 2001),
         (5, 1280, 854, 320, 187, 128, 43, 1024, 768), None),
        ("randlos-vierfach-breitenkorrektur", 25, full, "primary", 4, (40000, 40000), (3441, 1441),
         (4, 1720, 720, 540, 120, 460, 60, 800, 600), None),
        ("randlos-genau-grenze", 7, full, "primary", 1, default, (32768, 720),
         (4, 32768, 720, 16064, 120, 15984, 60, 800, 600), None),
        ("randlos-rundung-ueber-grenze", 7, full, "primary", 1, default, (32769, 720),
         (7, 0, 0, 0, 0, 0, 0, 0, 0), layout),
        ("monitorabfrage-fehlgeschlagen", 9, full, "upper", 2, default, (0, 0),
         (9, 0, 0, 0, 0, 0, 0, 0, 0), layout),
        ("skalierung-ungueltig", 6, full, "primary", 5, default, monitor,
         (6, 0, 0, 0, 0, 0, 0, 0, 0), scale_error),
        ("anzeigeziel-ungueltig", 6, full, "lower", 1, default, monitor,
         (6, 0, 0, 0, 0, 0, 0, 0, 0), target_error),
        ("anzeigeziel-vor-skalierung", 6, full, "lower", 0, default, monitor,
         (6, 0, 0, 0, 0, 0, 0, 0, 0), target_error),
    )


def expected_lines(case, rust):
    _, requested, mode, display, scale, custom, bounds, geometry, error = case
    full = int(mode == "/FULLSCREEN")
    target = int(display == "upper")
    query = int(full and display in ("primary", "upper") and 1 <= scale <= 4)
    video = (1 if full else scale, full, target) if not error else (0, 0, 0)
    line = (*geometry, *video, query, target if query else 0)
    scaled = (1, *bounds, scale) if rust and query and all(bounds) else (0,) * 4
    layout = (0,) * 5
    if rust and (not error or error == "Resolution exceeds native input geometry"):
        size = geometry[1:3] if full else custom if requested == 25 else (0, 0)
        layout = (1, requested, full, *size)
    return "".join(" ".join(map(str, row)) + "\n" for row in (line, scaled + layout)).encode()


def check_profile(case, rust, output, err):
    error = case[-1]
    require(output == expected_lines(case, rust), f"Abweichende Bildschirmdaten oder Rust-Aufrufe bei {case[0]}")
    diagnostic = b"Native startup/runtime failure: "
    failures = [line for line in err.splitlines() if line.startswith(diagnostic)]
    require(failures == ([diagnostic + error.encode()] if error else []),
            f"Unerwartete Diagnose zur Auflösung bei {case[0]}")


def settings_cases(rust):
    default = (640, 480), (1920, 1080)
    fixed = 4, 1280, 720, 320, 120, 240, 60, 800, 600
    failed = (4,) + (0,) * 8
    for case in screen_cases():
        yield case, False, 0
    for name, mode, scale in (("standard-fenster", "/WINDOW", 1), ("standard-randlos", "/FULLSCREEN", 2)):
        yield (name, 4, mode, "primary", scale, *default, fixed, None), True, 0
    yield ("modus-vor-anzeigeziel", 4, "--SCREEN_MODE_WINDOWED=4294967297", "lower", 0, *default,
           failed, "Native display mode must be windowed1 or borderless0"), False, 0
    yield ("skalierung-lang", 4, "/WINDOW", "primary", 4294967297, *default, failed,
           "NATIVE_UI_SCALE must be between1 and4"), False, 0
    if rust:
        yield ("mut-modus", 4, "/FULLSCREEN", "primary", 2, *default, fixed, None), False, 1
        yield ("mut-ziel", 4, "/WINDOW", "upper", 1, *default, fixed, None), False, 2
        yield ("mut-faktor", 4, "/WINDOW", "primary", 3, *default, fixed, None), False, 3


def settings_line(mode, display, scale, defaults):
    roots = [0, 3, 0, 0, 1, 5, 0, 0, 5, 4, 0, 0, 7, 6, 0, 0]
    if mode.startswith("--"):
        value = int(mode.split("=")[1])
        selection = [7, 10, 2, len("--SCREEN_MODE_WINDOWED=")]
    else:
        value = int(mode == "/WINDOW")
        selection = [7, 8 if value else 9, 0, 0]
    fields = [5, *roots, *selection]
    if not defaults:
        fields.extend([7, 10, 2, len("--NATIVE_DISPLAY="), 7, 10, 2, len("--NATIVE_UI_SCALE=")])
        fields[0] += 2
    selected = {1: 1, 0: 2}.get(value, 0)
    raw = {"primary": 1, "upper": 2, "lower": 3}[display] if selected else 0
    target = raw if raw <= 2 else 0
    factor = scale if target else 0
    steps = 1 + bool(selected) + bool(target)
    result = (steps, value, selected, raw, target, factor, factor if 1 <= factor <= 4 else 0)
    return (" ".join(map(str, (*result, *fields))) + "\n").encode()


def screen_probe(run, *, settings=False):
    with tempfile.TemporaryDirectory(dir=CACHE) as temporary:
        for side in ("cpp", "rust"):
            link = GameLink(run, CACHE / side, Path(temporary), tag="aufloesung")
            main = link.one("/p710_native_game.dir/NativeMain.cpp.o")
            flags = ["-iquote", CACHE / "source/platform/linux"]
            wrappers = ["_ZN3sgp24QueryNativeDisplayBoundsENS_19NativeDisplayTargetER8SDL_Rect",
                        "_ZN3sgp20ConfigureNativeVideoEjjjjPKcNS_25NativePresentationOptionsE"]
            if side == "rust" or settings:
                flags.extend(["-DJA2_SCREEN_RUST", "-iquote", link.build / "foundation/generated"])
                wrappers.extend(["ja2_blt_viewport_scaled", "ja2_blt_viewport_layout"])
            observe = settings and side == "rust"
            if observe:
                flags.append("-DJA2_PROBE_INI")
                wrappers.extend(["ja2_ini_command", "ja2_ini_window_mode", "ja2_ini_display_target", "ja2_ini_ui_scale"])
            probe = link.compile(main, "platform/linux/NativeMain.cpp", "screen", flags)
            link.inputs[link.inputs.index(main)] = probe
            game = link.link(wrappers)
            results = {}
            cases = settings_cases(observe) if settings else ((c, False, 0) for c in screen_cases())
            for case, defaults, mutation in cases:
                name, requested, mode, display, scale, custom, bounds, _, error = case
                if mutation == 1:
                    mode = "/WINDOW"
                if mutation == 2:
                    display = "primary"
                if mutation == 3:
                    scale = 1
                root = link.work / name
                profile, assets = root / "profile", root / "assets"
                for folder in (assets, profile / "Maps/Temp", profile / "Temp", profile / "ShadeTables"):
                    folder.mkdir(parents=True)
                (profile / "Ja2.ini").write_text(
                    f"[Ja2 Settings]\nLANGUAGE = ENGLISH\nSCREEN_RESOLUTION = {requested}\n"
                    f"CUSTOM_SCREEN_RESOLUTION_X = {custom[0]}\nCUSTOM_SCREEN_RESOLUTION_Y = {custom[1]}\n"
                    f"SCREEN_MODE_WINDOWED = {int(mode == '/FULLSCREEN')}\n")
                (profile / "vfs_config.ini").write_text("[vfs]\n")
                label = f"{side}-bildschirm-{name}"
                overrides = [] if defaults else [f"--NATIVE_DISPLAY={display}", f"--NATIVE_UI_SCALE={scale}"]
                extra = [mutation] if observe else []
                output = run(label, [game, *bounds, *extra, "--profile", profile, "--settings", profile,
                                     "--temp", profile / "Maps/Temp", "--assets", assets, mode, *overrides],
                             expected=int(error is not None), separate=True)
                measured = output.decode().splitlines()
                if observe:
                    suffix = settings_line(mode, display, scale, defaults)
                    require(output.endswith(suffix), f"Unerwartete Startoptionen bei {name}")
                    output = output.removesuffix(suffix)
                check_profile(case, side == "rust" or settings, output,
                              (run.path / (label + ".stderr.log")).read_bytes())
                if mutation:
                    run.info.setdefault("anzeige_gegenproben", {})[name] = measured
                else:
                    results[name] = measured
            run.info.setdefault("bildschirmprofile", {})[side] = results
        require({name: row[0] for name, row in run.info["bildschirmprofile"]["cpp"].items()} ==
                {name: row[0] for name, row in run.info["bildschirmprofile"]["rust"].items()},
                "Die veröffentlichten Bildschirmwerte der Spielvarianten weichen ab")
