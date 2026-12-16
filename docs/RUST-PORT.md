# Hades Core for developers

You can test the Rust code from a fresh clone without JA2 game data.
The full game still depends on a separate C++ source tree.

## Run the Rust tests

Use Linux x86-64, Rust 1.85 or newer, Cargo, Python 3, a C toolchain and
the zlib development library. Run these commands from the repository root.
Cargo may download the dependencies in [Cargo.lock](../rust/Cargo.lock).

```sh
cargo test --manifest-path rust/Cargo.toml --locked --workspace
python3 -B -m unittest discover -s rust -p 'test_*.py'
python3 -B .github/scripts/check_docs.py --rust
sha256sum --check --quiet rust/PATCHES.sha256
```

Two tests need extra fixtures and a C++ reference. Cargo skips them by
default. See [SLF](../rust/compare.sh) and [STCI](../rust/ja2-stci-ffi/README.md).

## Find the code

- [ja2-core](../rust/ja2-core/src/lib.rs) handles game rules, timers, lighting and audio decisions.
- [ja2-formats](../rust/ja2-formats/src/lib.rs) handles archives, images, configuration and text.
- Both forbid unsafe Rust. The [workspace](../rust/Cargo.toml) also contains 19 adapter crates that connect Rust to C++.

## Build boundary

The development build requires a separate checkout of
`ja2-native-core` at `b4652956ed9fc9df795d8e3efa22450c0a08d228`.
That checkout is missing from this repo. The [native preview](../RECONSTRUCTION-MANIFEST.json)
reconstructs 1,635 files. [Rust integration](../rust/prepare-current-engine.py)
expects 1,891 input files, applies [228 patches](../rust/PATCHES.sha256)
and verifies 1,998 output files.

If you have the reference, follow the German [build guide](../rust/README.md)
and [comparison guide](../rust/PARITAET.md).

## What the tests established

On December 16, 2026, the Linux x86-64 snapshot passed 1,438 Rust tests
and 267 Python tests. The two extra fixture tests passed separately.
The release build reached the main menu. Debug builds exchanged saves
on the A9 and laptop mail routes. Full campaign and mod coverage remain open.

[Detailed results and limits](RUST-PORT-20261216.md) · [Component terms](PUBLICATION-LIMITS.md) · [Notices](../notices/)
