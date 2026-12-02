#!/usr/bin/env bash
# `just lint-rs`'s clippy for Linux, run on macOS: the workspace's crates and tests checked for
# aarch64-unknown-linux-gnu, every warning an error. The hosted board and a consumer on Linux build
# these crates and no machine here runs Linux, so what warns only there (an import only macOS code
# reads, a cast that changes nothing where `c_char` is unsigned, an `expect` a Linux cfg leaves
# unfulfilled) is red here first. On a host that is not macOS it does nothing: the recipe's own
# clippy before it is that host's.
#
# The toolchain pin (rust-toolchain.toml) names the target, so rustup fetches its standard library
# with the toolchain; a toolchain that still lacks it (one not rustup's, or a fetch that failed)
# fails here, saying how to install it once. `symphony-board`'s `hosted-postgresql` feature is
# left out: its TLS stack's `ring` compiles C for the target in its build script, which needs a C
# compiler and headers for Linux that a Mac does not have.
set -euo pipefail
target=aarch64-unknown-linux-gnu
root="$(cd -P "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$root"
[ "$(uname -s)" = Darwin ] || exit 0
sysroot="$("${RUSTC:-rustc}" --print sysroot)"
if [ ! -d "$sysroot/lib/rustlib/$target/lib" ]; then
    printf 'symphony lint: the Linux clippy needs the standard library for %s in the pinned toolchain (%s), which is not installed. Install it once, from %s:\n    rustup target add %s\n' \
        "$target" "$sysroot" "$root" "$target" >&2
    exit 2
fi
exec tools/cargo.sh clippy --workspace --all-targets --locked --target "$target" -- -D warnings
