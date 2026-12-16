"""VFS-Priorität mit eigenen XML-Dateien im echten Laufzeitsystem prüfen."""

import hashlib
import struct
import tempfile
from pathlib import Path

from game_probe import GameLink, digest
from parity_cache import CACHE, require
from playtest import xml_lists, xml_map, xml_pair, xml_records
from playtest.calls import (XML_LANGUAGE, XML_LIST, XML_LOAD, XML_LOCALE, XML_MAP, XML_RECORD,
                            check_language_rows, check_load_rows, check_map_rows, check_record_rows,
                            compile_counters, parse)
from playtest.vfs import archive


CASES = {
    "mod": (("base", "mod"), False, "mod"),
    "basis": (("mod", "base"), False, "base"),
    "profil": (("base", "mod"), True, "user"),
    "archiv-vorn": (("archive", "base", "mod"), False, "mod"),
    "archiv-hinten": (("base", "mod", "archive"), False, "archive"),
}


LANGUAGES = (
    ("englisch", "ENGLISH", None, None, 0),
    ("deutsch", "FRENCH", "gErMaN", "ITALIAN", 1),
    ("russisch", "Russian", "", None, 2),
    ("niederlaendisch", None, None, "DuTcH", 3),
    ("polnisch", None, "Polish", None, 4),
    ("franzoesisch", "FRENCH", None, None, 5),
    ("italienisch", "DUTCH", None, "ITALIAN", 6),
    ("chinesisch", "GERMAN", "CHINESE", None, 7),
    ("unbekannt", "CHINESE", "NOT_A_LANGUAGE", "RUSSIAN", 8),
    ("fehlend", None, None, None, 8),
    ("leer", None, "", "Polish", 4),
    ("lang", "CHINESE2", None, None, 8),
)
XML_COUNTERS = {XML_RECORD, XML_LIST, XML_MAP, XML_LOAD, XML_LANGUAGE, XML_LOCALE}


def check_language(side, choice, output, counters):
    tag = 0 if choice == 8 else choice
    prefix = ("", "German.", "Russian.", "Dutch.", "Polish.", "French.", "Italian.", "Chinese.")[tag]
    require(output == f"{tag}/{6 if tag == 7 else 9}/{prefix}\n".encode(), "Sprachbindung weicht ab")
    require((counters is None) == (side == "reference"), "Unerwartete Zählerdatei bei der Sprachwahl")
    if side == "reference":
        return
    counts = parse(counters, XML_COUNTERS)
    if side == "rust":
        check_language_rows(counts, choice)
    else:
        require(not any(counts[key]["aufrufe"] for key in (XML_LANGUAGE, XML_LOCALE)),
                "Unerwarteter Rust-Aufruf bei der C++-Sprachwahl")
    require(not any(counts[key]["aufrufe"] for key in XML_COUNTERS - {XML_LANGUAGE, XML_LOCALE}),
            "Unerwartete XML-Aufrufe vor den Sprachdateien")


def language_profiles(run, game, work, side):
    for case, ini, override, cli, choice in LANGUAGES:
        base = work / ("sprache-" + case)
        profile, assets = base / "profile", base / "assets"
        for folder in (assets, profile / "Maps/Temp", profile / "Temp", profile / "ShadeTables"):
            folder.mkdir(parents=True)
        args = ["--profile", profile, "--settings", profile, "--temp", profile / "Maps/Temp", "--assets", assets]
        if cli:
            args.append("--LANGUAGE=" + cli)
        for file, section, value in (("Ja2.ini", "Ja2 Settings", ini), ("Language.ini", "Language", override)):
            if file == "Language.ini" and value is None:
                continue
            field = "" if value is None else f"LANGUAGE = {value}\n"
            (profile / file).write_text(f"[{section}]\n{field}")
        label = f"{side}-sprache-{case}"
        output = run(label, [game, "--probe-language", *args], separate=True)
        counters = profile / "rust-calls.dat"
        check_language(side, choice, output, counters.read_text() if counters.exists() else None)
        run.info.setdefault("sprachprofile", {}).setdefault(side, {})[case] = output.decode().strip()


def sender_xml(name):
    return ("<SENDER_LIST>"
            f"<NAME><uiIndex>0</uiIndex><Name>{name}0</Name></NAME>"
            f"<NAME><uiIndex>499</uiIndex><Name>{name}499-original</Name></NAME>"
            "</SENDER_LIST>").encode()


def xml_archive():
    files = [("TableData/Email/EmailSenderNameList.xml", sender_xml("archive")),
             *xml_pair.files("archive"), *xml_records.files("archive"), *xml_lists.files("archive"), *xml_map.files("archive")]
    return archive(b"XML fixture", files)


def fixtures(root, order, user):
    profile, assets = root / "profile", root / "assets"
    for subdir in ("Maps/Temp", "Temp", "ShadeTables"):
        (profile / subdir).mkdir(parents=True)
    roots = {"base": assets / "base", "mod": assets / "mod"}
    if user:
        roots["user"] = profile
    for name, folder in roots.items():
        target = folder / "TableData/Email"
        target.mkdir(parents=True)
        (target / "EmailSenderNameList.xml").write_bytes(sender_xml(name))
        for filename, payload in (*xml_pair.files(name), *xml_records.files(name), *xml_lists.files(name),
                                  *xml_map.files(name)):
            (folder / filename).parent.mkdir(exist_ok=True)
            (folder / filename).write_bytes(payload)
    for filename, payload in (*xml_pair.files("mod", overlay=True), *xml_records.files("mod", overlay=True),
                              *xml_lists.files("mod", overlay=True), *xml_map.files("mod", overlay=True)):
        (roots["mod"] / filename).write_bytes(payload)
    (roots["base"] / "TableData/History.xml").write_text(
        "<STRINGS><TEXT><uiIndex>0</uiIndex><sHistory>base0-original</sHistory></TEXT>"
        "<TEXT><uiIndex>499</uiIndex><sHistory>base499</sHistory></TEXT></STRINGS>")
    (roots["mod"] / "TableData/Email/German.EmailSenderNameList.xml").write_text(
        "<SENDER_LIST><NAME><uiIndex>499</uiIndex><Name>Änderung</Name></NAME></SENDER_LIST>")
    (roots["mod"] / "TableData/German.History.xml").write_text(
        "<STRINGS><TEXT><uiIndex>0</uiIndex><sHistory>Frühling</sHistory></TEXT></STRINGS>")
    ini = (f"[vfs_config]\nPROFILES = {','.join(order)},user\n"
           "[PROFILE_user]\nNAME = user\nWRITE = true\n[LOC_xml]\nTYPE = DIRECTORY\nPATH = \n")
    for key in ("base", "mod"):
        ini += f"[PROFILE_{key}]\nNAME = {key}\nPROFILE_ROOT = {roots[key]}\nLOCATIONS = xml\n"
    if "archive" in order:
        (assets / "texts.slf").write_bytes(xml_archive())
        ini += (f"[PROFILE_archive]\nNAME = archive\nPROFILE_ROOT = {assets}\nLOCATIONS = texts\n"
                "[LOC_texts]\nTYPE = LIBRARY\nPATH = texts.slf\nVFS_PATH = texts.slf\nMOUNT_POINT = \n")
    (profile / "vfs_config.ini").write_text(ini)
    return ["--profile", profile, "--settings", profile, "--temp", profile / "Maps/Temp", "--assets", assets]


def expected(winner):
    texts = [winner + "0", winner + "499-original", "base0-original", "base499",
             winner + "0", "Änderung", "Frühling", "base499"]
    return b"".join(text.encode("utf-32-be").hex().encode() + b"\n" for text in texts)


def expected_tables(winner):
    def field(code):
        return struct.pack("<I", code) * 127 + bytes(4)

    tables = bytearray()
    for i in range(500):
        tables += field(0x4000 + i) + struct.pack("<I", 0x91500000 + i) + field(0x5000 + i)

    def replace(row, offset, text):
        begin = row * 1028 + offset
        prefix = (text + "\0").encode("utf-32-le")
        tables[begin:begin + len(prefix)] = prefix

    replace(0, 0, winner + "0")
    replace(499, 0, winner + "499-original")
    replace(0, 516, "base0-original")
    replace(499, 516, "base499")
    first = bytes(tables)
    replace(499, 0, "Änderung")
    replace(0, 516, "Frühling")
    return first + tables


def verify_tables(winner, tables):
    target = expected_tables(winner)
    require(len(tables) == len(target), f"XML-Tabellen haben {len(tables)} statt {len(target)} Bytes")
    if tables != target:
        offset = next(i for i, (a, b) in enumerate(zip(tables, target)) if a != b)
        phase, local = divmod(offset, len(target) // 2)
        row, byte = divmod(local, 1028)
        raise RuntimeError(f"Abweichende XML-Tabellen für {winner} in Durchgang {phase + 1}, "
                           f"Zeile {row}, Byte {byte}")
    return hashlib.sha256(tables).hexdigest()


def fixture_hashes(root):
    return {p: digest(p) for p in root.rglob("*") if p.is_file() and p.suffix in (".xml", ".ini", ".slf")}


def expected_calls(side, name):
    count = int(side != "reference" and "archive" in CASES[name][0])
    xml = "start=11 data=6 end=11 commit=3" if side == "rust" else "start=0 data=0 end=0 commit=0"
    pair = "start=23 data=15 end=23 commit=6" if side == "rust" else "start=0 data=0 end=0 commit=0"
    return ("Consumers subjects=6 headings=4 minerals=2 empty=2\n"
            f"Sender {xml}\nHistory {xml}\nAvailable {pair}\nLevelUp {pair}\nMinerals {pair}\nXML invalid=0\n"
            f"SLF header={count} entry={12 * count} invalid=0\n").encode()


def verify_result(side, name, data, calls):
    require(data == expected(CASES[name][2]), f"Falsche VFS-Auswahl oder Sprachüberlagerung bei {side}/{name}")
    require(calls == expected_calls(side, name), f"Falsche XML-Aufrufe oder SLF-Aufrufe bei {side}/{name}")


def verify_record_calls(side, raw):
    counts = parse(raw, XML_COUNTERS)
    require(not counts[XML_LANGUAGE]["aufrufe"] and not counts[XML_LOCALE]["aufrufe"],
            "Sprachwahl bei direktem XML-Aufruf")
    if side == "rust":
        check_load_rows(counts, synthetic=True)
    else:
        require(not any(counts[XML_LOAD].values()), "Unerwartete Rust-Aufrufe beim Laden der XML-Dateien")
    maps = counts[XML_MAP]
    if side == "rust":
        require(maps["aufrufe"] == 123, "Unvollständige Briefing- und Versandereignisse")
        check_map_rows(counts, synthetic=True)
    else:
        require(not any(maps.values()), "Unerwartete Briefing- oder Versandereignisse")
    actions = counts[XML_LIST]
    expected = (82, 0, 2, 4, 3, 2, 3) if side == "rust" else (0,) * 7
    require(tuple(actions[k] for k in ("aufrufe", "status_abweichend", "mails", "betreffe", "zeilen",
                                       "uebersetzt", "truppnamen")) == expected,
            "Unerwartete Aufrufe für E-Mail- und Trupplisten")
    row = counts[XML_RECORD]
    if side == "rust":
        require(row["aufrufe"] == 217, "Unvollständige XML-Datensatzereignisse")
        check_record_rows(counts, synthetic=True)
    else:
        require(not any(row.values()), "Unerwartete Rust-Ereignisse im ursprünglichen XML-Pfad")
    return row, actions, maps, counts[XML_LOAD]


def xml_probe(run, reference=False):
    with tempfile.TemporaryDirectory(dir=CACHE) as temporary:
        outputs, digests, pair_digests, record_digests = {}, {}, {}, {}
        list_digests, map_digests = {}, {}
        sides = ("reference", "cpp", "rust") if reference else ("cpp", "rust")
        for side in sides:
            link = GameLink(run, CACHE / side, Path(temporary))
            main = link.one("/p710_native_game.dir/NativeMain.cpp.o")
            flags = ["-iquote", CACHE / "source/platform/linux"]
            wrappers = ["ja2_text_xml_table_event", "ja2_text_xml_pair_event",
                        "ja2_slf_decode_header", "ja2_slf_decode_entry"]
            if side == "reference":
                flags.append("-DP710_VFS_CPP_REFERENCE")
                wrappers = []
            else:
                compile_counters(link, XML_COUNTERS, subset=True)
                wrappers.extend(sorted(XML_COUNTERS))
            wrappers.append("_Z19BindLanguageStringsN4i18n4LangE")
            wrappers.extend(("_Z13AddMonoStringPjPwh", "_Z25AddSecondColumnMonoStringPjPw",
                             "_Z20DisplayWrappedStringttthihPwhhj"))
            probe = link.compile(main, "platform/linux/NativeMain.cpp", "xml_vfs", flags)
            link.inputs[link.inputs.index(main)] = probe
            game = link.link(wrappers, adapters={} if side == "reference" else None)
            language_profiles(run, game, link.work, side)
            for name, (order, user, _) in CASES.items():
                root = link.work / name
                args = fixtures(root, order, user)
                before = fixture_hashes(root)
                label = side + "-vfs-" + name
                data = run(label, [game, *args], separate=True)
                require(fixture_hashes(root) == before, "Geänderte VFS-Eingaben")
                verify_result(side, name, data, (run.path / (label + ".stderr.log")).read_bytes())
                require(outputs.setdefault(name, data) == data, f"Unterschiedliche VFS-Daten bei {name}")
                tables = (root / "profile/Temp/xml-tables.bin").read_bytes()
                checksum = verify_tables(CASES[name][2], tables)
                require(digests.setdefault(name, checksum) == checksum, f"VFS-Tabellen abweichend bei {name}")
                pairs = (root / "profile/Temp/xml-pairs.bin").read_bytes()
                checksum = xml_pair.verify(CASES[name][2], pairs)
                require(pair_digests.setdefault(name, checksum) == checksum, f"VFS-Paare abweichend bei {name}")
                counters = root / "profile/rust-calls.dat"
                require(counters.exists() == (side != "reference"), "Unerwartete XML-Zählerdatei")
                if side != "reference":
                    row, actions, maps, loads = verify_record_calls(side, counters.read_text())
                    run.info.setdefault("xml_load_calls", {})[label] = loads
                    run.info.setdefault("xml_map_calls", {})[label] = maps
                    run.info.setdefault("xml_list_calls", {})[label] = actions
                    run.info.setdefault("xml_record_calls", {})[label] = row
                records = (root / "profile/Temp/records.bin").read_bytes()
                checksum = xml_records.verify(CASES[name][2], records)
                require(record_digests.setdefault(name, checksum) == checksum, f"VFS-Datensätze abweichend bei {name}")
                lists = (root / "profile/Temp/xml-lists.bin").read_bytes()
                checksum = xml_lists.verify(CASES[name][2], lists)
                require(list_digests.setdefault(name, checksum) == checksum, f"VFS-Listen abweichend bei {name}")
                maps = (root / "profile/Temp/xml-map.bin").read_bytes()
                checksum = xml_map.verify(CASES[name][2], maps)
                require(map_digests.setdefault(name, checksum) == checksum, f"VFS-Kartendaten abweichend bei {name}")
        run.info["xml_map_sha256"] = map_digests
        run.info["xml_lists_sha256"] = list_digests
        run.info["xml_records_sha256"] = record_digests
        run.info["xml_pair_sha256"] = pair_digests
        run.info["xml_vfs"] = {name: case[2] for name, case in CASES.items()}
        run.info["xml_vfs_sha256"] = digests
        run.info["xml_vfs_reference"] = reference
