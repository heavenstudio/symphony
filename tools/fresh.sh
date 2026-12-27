#!/usr/bin/env bash
# Each package this workspace publishes, checked as whoever adds it from crates.io gets it: from a
# project of its own that depends on that package alone and has no lock file, so Cargo takes the
# newest version of each dependency that its manifest allows, never this workspace's Cargo.lock.
# Every package is checked whatever the ones before it did, and it is red naming each that does not
# compile. It reads crates.io and publishes nothing. The projects and what they build stay in
# fresh/ of the build folder (CARGO_TARGET_DIR, else .target). Bash 3.2 (macOS's /bin/bash) runs it.
set -euo pipefail

workspace="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$workspace"
cargo="${CARGO:-cargo}"
fresh="${CARGO_TARGET_DIR:-$workspace/.target}/fresh"
case "$fresh" in /*) ;; *) fresh="$workspace/$fresh" ;; esac

packages="$("$cargo" metadata --no-deps --format-version 1 --offline \
    | jq -r '.packages[] | select(.publish == null) | "\(.name)\t\(.manifest_path | rtrimstr("/Cargo.toml"))"')"
if [ -z "$packages" ]; then
    printf 'fresh: this workspace publishes no package: nothing checked\n' >&2
    exit 2
fi

red=()
while IFS="$(printf '\t')" read -r name folder; do
    project="$fresh/projects/$name"
    mkdir -p "$project/src"
    rm -f "$project/Cargo.lock"
    : >"$project/src/lib.rs"
    cat >"$project/Cargo.toml" <<END
[package]
name = "fresh"
version = "0.0.0"
edition = "2024"

[dependencies]
$name = { path = "$folder" }

[workspace]
END
    printf 'fresh: %s\n' "$name"
    # No debug information or incremental state: only whether it compiles is asked.
    if ! CARGO_TARGET_DIR="$fresh/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
        "$cargo" check --quiet --manifest-path "$project/Cargo.toml" </dev/null; then
        red+=("$name")
    fi
done <<<"$packages"

if [ "${#red[@]}" -gt 0 ]; then
    printf 'fresh: red: with the newest dependencies its manifest allows, no build of: %s\n' "${red[*]}" >&2
    exit 1
fi
printf 'fresh: every published package builds with the newest dependencies its manifest allows\n'
