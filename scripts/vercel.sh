#!/bin/sh
# Builds the site on Vercel, which comes with neither Rust nor a C compiler. Each step prints how long the build
# has taken so far, so a slow deploy shows where its time went.
set -eu
start=$(date +%s)
took() { echo "$1: $(($(date +%s) - start))s"; }

# The C compiler links the build program and Rust's build scripts. Only gcc itself, without suggested extras.
command -v cc >/dev/null || dnf install -y -q --setopt=install_weak_deps=False gcc
took "C compiler ready"

# The Rust version rust-toolchain.toml names, with only what a build needs: Clippy and rustfmt are for checks.
toolchain=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
export RUSTUP_TOOLCHAIN="$toolchain"
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y --profile minimal --default-toolchain none --no-modify-path >/dev/null 2>&1
  . "$HOME/.cargo/env"
fi
rustup toolchain install "$toolchain" --profile minimal --target wasm32-unknown-unknown --no-self-update >/dev/null
took "Rust $toolchain ready"

# Vercel keeps .vercel/cache between builds, so only what changed is compiled again. Without debug information or
# incremental data the folder is a fraction of its usual size, small enough for Vercel to keep.
export CARGO_TARGET_DIR="$PWD/.vercel/cache/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
if [ -d "$CARGO_TARGET_DIR" ]; then echo "Using the last build's work"; else echo "First build: compiling everything"; fi
cargo run --quiet -p generate
took "Site written"
echo "Build work kept for next time: $(du -sh "$CARGO_TARGET_DIR" | cut -f1)"
