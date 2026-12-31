#!/usr/bin/env bash
# Build the static site into web/: wasm package, first-person view, bundled rule packs, schemas.
# Usage: scripts/build-web.sh [--release]
set -euo pipefail
cd "$(dirname "$0")/.."

profile=(--dev)
if [[ "${1:-}" == "--release" ]]; then
  profile=(--release)
  # 11.5 MB for 16.6, 4.3 for 5.9 as gzip; a turn takes up to twice the time, still about a millisecond.
  export CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
fi

source scripts/wasm-paths.sh
wasm_paths "$PWD" nava
rm -rf web/pkg
wasm-pack build crates/nava-wasm --target web "${profile[@]}" --out-dir ../../web/pkg
rm -f web/pkg/.gitignore
bash scripts/build-view.sh

out=web/packs
rm -rf "$out"
mkdir -p "$out/schema"
cargo run -q -p nava-pack --locked -- schema -o "$out/schema"

entries=()
# the start screen offers them in this order: the comfort rules first
for dir in packs/examples/comfort/ packs/examples/*/; do
  dir=${dir%/}
  [[ -d "$out/$(basename "$dir")" ]] && continue
  [[ -f "$dir/pack.toml" ]] || continue
  name=$(basename "$dir")
  hash=$(cargo run -q -p nava-pack --locked -- build "$dir" -o "$out/$name.nhpack" | tail -1)
  mkdir -p "$out/$name"
  (cd "$dir" && find . -name '*.toml' | sed 's|^\./||') > "$out/$name/files.txt"
  while read -r f; do mkdir -p "$out/$name/$(dirname "$f")"; cp "$dir/$f" "$out/$name/$f"; done < "$out/$name/files.txt"
  id=$(sed -n 's/^id *= *"\(.*\)"/\1/p' "$dir/pack.toml" | head -1)
  version=$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$dir/pack.toml" | head -1)
  title=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$dir/pack.toml" | head -1)
  entries+=("{\"id\":\"$id\",\"version\":\"$version\",\"title\":\"$title\",\"hash\":\"$hash\",\"file\":\"$name.nhpack\",\"sources\":\"$name/\"}")
done
( IFS=,; echo "[${entries[*]}]" ) > "$out/index.json"
python3 -m json.tool "$out/index.json" >/dev/null
echo "web/ built: $(ls "$out"/*.nhpack | wc -l | tr -d ' ') bundled pack(s)"
