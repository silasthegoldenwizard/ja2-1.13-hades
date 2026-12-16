#!/usr/bin/env python3
"""Compare the real C++ and Rust kit paths over the synthetic matrix."""

import argparse
import filecmp
import hashlib
from itertools import zip_longest
import os
from pathlib import Path
import subprocess
import tempfile


EXPECTED_CASES = 60_000
EXECUTABLE = "p710_native_kit_matrix_tests"


def run(executable: Path, output: Path) -> None:
    environment = dict(os.environ, LC_ALL="C")
    with output.open("wb") as stream:
        subprocess.run([executable], env=environment, stdout=stream, check=True)


def backend(executable: Path) -> bytes:
    completed = subprocess.run(
        [executable, "--backend"],
        env=dict(os.environ, LC_ALL="C"),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    return completed.stdout


def statistics(path: Path) -> tuple[int, str]:
    lines = 0
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            lines += chunk.count(b"\n")
            digest.update(chunk)
    return lines, digest.hexdigest()


def first_difference(left: Path, right: Path) -> str:
    with left.open("rb") as a, right.open("rb") as b:
        for number, (cpp, rust) in enumerate(zip_longest(a, b), 1):
            if cpp != rust:
                return f"erste Abweichung in Zeile {number}: C++={cpp!r}, Rust={rust!r}"
    return "abweichende Dateien ohne lokalisierbare Zeile"


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cpp-build", required=True, type=Path)
    parser.add_argument("--rust-build", required=True, type=Path)
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    cpp = (args.cpp_build / EXECUTABLE).resolve(strict=True)
    rust = (args.rust_build / EXECUTABLE).resolve(strict=True)
    if cpp.samefile(rust):
        raise RuntimeError("C++- und Rust-Vergleich verwenden dieselbe Datei")
    if backend(cpp) != b"cpp\n" or backend(rust) != b"rust\n":
        raise RuntimeError("C++- und Rust-Backend sind nicht eindeutig getrennt")
    with tempfile.TemporaryDirectory(prefix="p710-kit-parity-") as name:
        directory = Path(name)
        cpp_output = directory / "cpp.txt"
        rust_output = directory / "rust.txt"
        run(cpp, cpp_output)
        run(rust, rust_output)
        cpp_state = statistics(cpp_output)
        rust_state = statistics(rust_output)
        if cpp_state[0] != EXPECTED_CASES or rust_state[0] != EXPECTED_CASES:
            raise RuntimeError(f"unerwartete Fallzahlen: C++={cpp_state[0]}, Rust={rust_state[0]}")
        if cpp_state != rust_state or not filecmp.cmp(cpp_output, rust_output, shallow=False):
            raise RuntimeError(first_difference(cpp_output, rust_output))
    print(f"Kit-Matrix: {cpp_state[0]} bytegleiche Fälle, SHA-256 {cpp_state[1]}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from None
