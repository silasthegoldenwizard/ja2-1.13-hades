#!/usr/bin/env python3

from collections import Counter
import argparse
import json
from pathlib import Path
import re
import subprocess
import time


root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser()
parser.add_argument(
    "--source-root",
    type=Path,
    default=root / ".local-build/current-engine-world-z",
)
parser.add_argument(
    "--deps-root",
    type=Path,
    default=Path.home() / "workspace/ja2-build-deps",
)
parser.add_argument(
    "--output-dir",
    type=Path,
    default=root / ".local-build/cpu-translation-pilot",
)
parser.add_argument("--clang", default="clang++-19")
args = parser.parse_args()
source_root = args.source_root.resolve(strict=True)
deps_root = args.deps_root.resolve(strict=True)
output_dir = args.output_dir.resolve()
output_dir.mkdir(parents=True, exist_ok=True)
source = source_root / "sgp/NativeEffectBlitters.cpp"
header = source_root / "sgp/NativeEffectBlitters.h"

common = [
    args.clang,
    f"-I{source_root / 'TileEngine'}",
    f"-I{source_root / 'sgp'}",
    f"-I{source_root / 'ext/VFS/include'}",
    f"-I{source_root / 'ext/VFS/ext/7z/src'}",
    "-isystem",
    str(deps_root / "libpng-1.6.59-portable/prefix/include/libpng16"),
    "-isystem",
    str(deps_root / "freetype-2.15.0-system-zlib/prefix/include/freetype2"),
    "-std=c++17",
    "-fsyntax-only",
    "-Xclang",
    "-ast-dump",
]


def ast_dump(name: str) -> tuple[str, float]:
    started = time.monotonic()
    result = subprocess.run(
        [*common, "-Xclang", f"-ast-dump-filter={name}", str(source)],
        check=True,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    return result.stdout, time.monotonic() - started


def node_counts(dump: str) -> Counter[str]:
    nodes = Counter()
    for line in dump.splitlines():
        match = re.match(r"^[|`\- ]*([A-Za-z][A-Za-z0-9_]*)", line)
        if match:
            nodes[match.group(1)] += 1
    return nodes


cpp = source.read_text()
hpp = header.read_text()
macro_pattern = re.compile(
    r"^(ZFUNCTION|ZCLIPFUNCTION|FUNCTION|CLIPFUNCTION)"
    r"\(([^,]+),([^,)]+)(?:,([^)]+))?\)$",
    re.MULTILINE,
)
mappings = []
for macro, suffix, effect, write in macro_pattern.findall(cpp):
    mappings.append(
        {
            "export": f"Blt8BPPDataTo16BPPBuffer{suffix.strip()}",
            "effect": effect.strip(),
            "z": macro.startswith("Z"),
            "clip": "CLIP" in macro,
            "write_z": write.strip() if write else None,
        }
    )
explicit_pattern = re.compile(
    r"^BOOLEAN (Blt8BPPDataTo16BPPBuffer\w+)\([^\n]+"
    r"Effect::(\w+)(?:,([^;)]+))?",
    re.MULTILINE,
)
for export, effect, _tail in explicit_pattern.findall(cpp):
    write_z = None
    if effect == "OutlineObscured":
        write_z = "true"
    elif effect == "Land":
        write_z = "runtime"
    mappings.append(
        {
            "export": export,
            "effect": effect,
            "z": "Z" in export.removeprefix("Blt8BPPDataTo16BPPBuffer"),
            "clip": "Clip" in export,
            "write_z": write_z,
        }
    )

header_exports = sorted(set(re.findall(r"\b(Blt8BPPDataTo16BPPBuffer\w+)\s*\(", hpp)))
wrapper_dump, wrapper_seconds = ast_dump("Blt8BPPDataTo16BPPBuffer")
ast_definitions = []
for block in wrapper_dump.split("Dumping ")[1:]:
    match = re.search(
        r"FunctionDecl[^\n]*\b(Blt8BPPDataTo16BPPBuffer\w+)\s+'", block
    )
    if match and "CompoundStmt" in block:
        ast_definitions.append(match.group(1))
ast_definitions = sorted(set(ast_definitions))

functions = {}
for name in ("gradient", "(anonymous namespace)::run"):
    dump, seconds = ast_dump(name)
    counts = node_counts(dump)
    functions[name] = {
        "seconds": round(seconds, 4),
        "ast_bytes": len(dump.encode()),
        "ast_lines": len(dump.splitlines()),
        "node_count": sum(counts.values()),
        "control_flow": {
            key: counts[key]
            for key in ("IfStmt", "ForStmt", "SwitchStmt", "CaseStmt", "ReturnStmt")
            if counts[key]
        },
        "pointer_sensitive": {
            key: counts[key]
            for key in (
                "ArraySubscriptExpr",
                "CXXReinterpretCastExpr",
                "CXXStaticCastExpr",
                "MemberExpr",
                "UnaryOperator",
            )
            if counts[key]
        },
        "calls": counts["CallExpr"],
    }

report = {
    "source": str(source.relative_to(root)),
    "header_export_count": len(header_exports),
    "ast_definition_count": len(ast_definitions),
    "mapped_wrapper_count": len(mappings),
    "header_without_ast_definition": sorted(set(header_exports) - set(ast_definitions)),
    "ast_definition_without_header": sorted(set(ast_definitions) - set(header_exports)),
    "header_without_policy_mapping": sorted(
        set(header_exports) - {entry["export"] for entry in mappings}
    ),
    "duplicate_policy_mappings": sorted(
        export
        for export, count in Counter(entry["export"] for entry in mappings).items()
        if count != 1
    ),
    "wrapper_ast_seconds": round(wrapper_seconds, 4),
    "wrapper_ast_bytes": len(wrapper_dump.encode()),
    "effects": dict(sorted(Counter(entry["effect"] for entry in mappings).items())),
    "functions": functions,
    "mappings": sorted(mappings, key=lambda entry: entry["export"]),
}
serialized = json.dumps(report, indent=2, sort_keys=True) + "\n"
(output_dir / "effect-inventory.json").write_text(serialized)
effect_names = sorted(report["effects"])
rust_lines = [
    "#[derive(Clone, Copy, Debug, Eq, PartialEq)]",
    "enum Effect { " + ", ".join(effect_names) + " }",
    "#[derive(Clone, Copy, Debug, Eq, PartialEq)]",
    "enum WriteZ { None, Never, Always, Runtime }",
    "#[derive(Clone, Copy, Debug)]",
    "struct Policy { name: &'static str, effect: Effect, z: bool, clip: bool, write_z: WriteZ }",
    "const POLICIES: &[Policy] = &[",
]
for entry in report["mappings"]:
    write_z = {
        None: "None",
        "false": "Never",
        "true": "Always",
        "runtime": "Runtime",
    }[entry["write_z"]]
    rust_lines.append(
        "    Policy { name: \"%s\", effect: Effect::%s, z: %s, clip: %s, write_z: WriteZ::%s },"
        % (
            entry["export"],
            entry["effect"],
            str(entry["z"]).lower(),
            str(entry["clip"]).lower(),
            write_z,
        )
    )
rust_lines.extend(
    [
        "];",
        "fn main() {",
        f"    assert_eq!(POLICIES.len(), {len(header_exports)});",
        "    assert!(POLICIES.iter().all(|p| p.name.starts_with(\"Blt8BPPDataTo16BPPBuffer\")));",
        "    let z = POLICIES.iter().filter(|p| p.z).count();",
        "    let clip = POLICIES.iter().filter(|p| p.clip).count();",
        "    let writes = POLICIES.iter().filter(|p| matches!(p.write_z, WriteZ::Always | WriteZ::Runtime)).count();",
        "    let effects = POLICIES.iter().map(|p| p.effect as usize).sum::<usize>();",
        "    println!(\"policies={} z={z} clip={clip} writes={writes} checksum={effects}\", POLICIES.len());",
        "}",
    ]
)
(output_dir / "effect-policies.rs").write_text("\n".join(rust_lines) + "\n")
summary = {key: value for key, value in report.items() if key != "mappings"}
print(json.dumps(summary, indent=2, sort_keys=True))
if any(
    report[key]
    for key in (
        "header_without_ast_definition",
        "ast_definition_without_header",
        "header_without_policy_mapping",
        "duplicate_policy_mappings",
    )
):
    raise SystemExit(1)
