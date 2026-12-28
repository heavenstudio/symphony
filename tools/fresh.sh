#!/usr/bin/env bash
# Each package this workspace publishes, checked as whoever adds it from crates.io gets it: from a
# project of its own that depends on that package alone and has no lock file, so Cargo takes the
# newest version of each dependency that its manifest allows, never this workspace's Cargo.lock.
# Every package is checked whatever the ones before it did. Exit 1 names each that does not build
# and what the compiler refused; exit 2 names those not checked, as crates.io was not reached
# (docs/workflow/RELEASES.md, "A published package builds without a lock file"). It publishes
# nothing. The projects and what they build stay in fresh/ of the build folder (CARGO_TARGET_DIR,
# else .target). Bash 3.2 (macOS's /bin/bash) runs it.
set -euo pipefail

workspace="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$workspace"
cargo="${CARGO:-cargo}"
fresh="${CARGO_TARGET_DIR:-$workspace/.target}/fresh"
case "$fresh" in /*) ;; *) fresh="$workspace/$fresh" ;; esac
guide='docs/workflow/RELEASES.md, "A published package builds without a lock file"'

packages="$("$cargo" metadata --no-deps --format-version 1 --offline \
    | jq -r '.packages[] | select(.publish == null) | "\(.name)\t\(.manifest_path | rtrimstr("/Cargo.toml"))"')"
if [ -z "$packages" ]; then
    printf 'fresh: this workspace publishes no package: nothing checked\n' >&2
    exit 2
fi

# PROJECT: each crate Cargo said it could not compile there, with its version in the lock file made
# for it (each version, where it holds more than one), a line each.
refused() {
    sed -n 's/^error: could not compile `\([^`]*\)`.*/\1/p' "$1/said" | while IFS= read -r crate; do
        awk -v crate="$crate" '
            $1 == "name" { gsub(/"/, "", $3); name = $3 }
            $1 == "version" && name == crate { gsub(/"/, "", $3); said = said (said ? " or " : "") $3 }
            END { print crate " " said }
        ' "$1/Cargo.lock"
    done
}

red=()
unread=()
broken=''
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
    if CARGO_TARGET_DIR="$fresh/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
        CARGO_TERM_COLOR=never "$cargo" check --quiet --manifest-path "$project/Cargo.toml" \
        </dev/null 2>&1 | tee "$project/said" >&2; then
        continue
    fi
    if grep -qE 'unable to update registry|failed to download' "$project/said"; then
        unread+=("$name")
    else
        red+=("$name")
        broken="$broken$(refused "$project")"$'\n'
    fi
done <<<"$packages"

if [ "${#unread[@]}" -gt 0 ]; then
    printf 'fresh: not checked, as crates.io was not reached: %s. Nothing is known of them: run it again (%s)\n' \
        "${unread[*]}" "$guide" >&2
fi
if [ "${#red[@]}" -gt 0 ]; then
    broken="$(printf '%s' "$broken" | awk 'NF && !seen[$0]++ { said = said (said ? ", " : "") $0 } END { print said }')"
    printf 'fresh: red: no build with the newest dependencies the manifest allows: %s.%s An outside release may have done it with nothing changed here (%s)\n' \
        "${red[*]}" "${broken:+ Does not compile: $broken.}" "$guide" >&2
    exit 1
fi
if [ "${#unread[@]}" -gt 0 ]; then exit 2; fi
printf 'fresh: every published package builds with the newest dependencies its manifest allows\n'
