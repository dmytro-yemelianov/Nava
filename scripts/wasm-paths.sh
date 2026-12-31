# Sourced by build-web.sh and build-view.sh: the wasm names no folder of the machine that built it.
# Without this rustc writes the full path of each crate's source into the messages of its panics.
# It adds to the flags of .cargo/config.toml, which RUSTFLAGS would replace; a later prefix wins.
# Usage: wasm_paths <folder> <name>
wasm_paths() {
  export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="--remap-path-prefix=$HOME=/home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$(rustc --print sysroot)=/rust --remap-path-prefix=$1=/$2"
}
