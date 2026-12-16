#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
vfs=${P710_ORACLE_ENGINE:-engine-source}/ext/VFS
build=${1:-"$PWD/.local-build/p710-slf-vfs"}
build=$(cd "$build" && pwd)
case ${2:-cpp} in
    cpp) set -- ;;
    rust) set -- "$build/libja2_slf_ffi.a" -ldl -lpthread -lm ;;
    *) printf '%s\n' 'Aufruf: sh rust/compare.sh [BUILD-VERZEICHNIS [cpp|rust]]' >&2; exit 2 ;;
esac
work=$(mktemp -d /tmp/hades-task.XXXXXX)
trap 'rm -rf "$work"' EXIT
# Use the same libraries and feature flags as p710_native_vfs_tests.
c++ -std=c++17 -DVFS_STATIC -DVFS_WITH_SLF -DVFS_WITH_7ZIP -DSZIP_STATIC \
    -I"$vfs/include" -I"$vfs/ext/7z/src" rust/oracle.cpp \
    "$build/vfs/lib/libbfVFS.a" "$build/vfs/lib/lib7z.a" "$@" -o "$work/oracle"
SLF_ORACLE="$work/oracle" SLF_FIXTURES="$build/artifacts/vfs/archives" \
    cargo test --manifest-path rust/Cargo.toml --locked --offline --test slf -- --include-ignored
