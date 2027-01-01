#!/usr/bin/env bash
# Packs the release build of one target into dist/nava-<version>-<target>.tar.gz
# (.zip for Windows), after running each program once.
#
#   cargo build --release --locked --target <target> --bin nava --bin nava-mcp \
#     --bin nava-watch    (not for Linux, where the programs are static)
#   scripts/release/package.sh <target> <version>
set -euo pipefail

target="${1:?usage: package.sh <target> <version>}"
version="${2:?usage: package.sh <target> <version>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
build="${CARGO_TARGET_DIR:-$root/target}/$target/release"
name="nava-$version-$target"
exe=""
case "$target" in *windows*) exe=".exe" ;; esac

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/$name" "$work/home" "$root/dist"
cp "$build/nava$exe" "$build/nava-mcp$exe" "$work/$name/"
case "$target" in
    *linux*) ;;
    *)
        cp "$build/nava-watch$exe" "$work/$name/"
        "$work/$name/nava-watch$exe" --help
        ;;
esac
cp "$root/LICENSE" "$work/$name/"
cp "$root/scripts/release/README.txt" "$work/$name/"
mkdir "$work/$name/packs"
cp -R "$root/packs/examples/." "$work/$name/packs/"
# Git Bash on Windows has `python`, the others `python3`.
python=python3
case "$target" in *windows*) python=python ;; esac
(cd "$root" && "$python" scripts/release/notices.py "$target" "$work/$name/THIRD-PARTY-LICENSES.txt")

# The packed copies, in an empty home: -s lists the scores without a terminal, and the
# server answers one request over stdio and ends with its input.
export HOME="$work/home" XDG_DATA_HOME="$work/home"
"$work/$name/nava$exe" -s
(cd "$work/$name" && "./nava$exe" --pack packs/comfort -s)
reply="$(printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"package","version":"1"}}}' |
    "$work/$name/nava-mcp$exe")"
echo "$reply"
grep -q '"serverInfo"' <<<"$reply"

cd "$work"
if [ -n "$exe" ]; then
    archive="$name.zip"
    7z a -bso0 "$root/dist/$archive" "$name"
else
    archive="$name.tar.gz"
    # Without macOS's own attributes, which GNU tar warns about.
    COPYFILE_DISABLE=1 tar -czf "$root/dist/$archive" "$name"
fi
echo "packed dist/$archive"
