#!/usr/bin/env bash
# Shows what a change does to what the proofs say: bash changes.sh BASE, where BASE is a checkout of the version before.
# check.sh passes when a theorem is gone, asks for more, or promises less, as long as what is left is proved. Here such a
# change is seen, but not judged: whether a statement got weaker is for a reader to say. It does not look at the Rust.
set -euo pipefail
base=$(cd "$1/formal" && pwd)
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

# statements DIR FILE: both versions are written by the Statements.lean that is here
statements() {
    cp Statements.lean "$out/Statements.lean"
    (cd "$1" && lake build KasaneFormal >&2 && lake env lean "$out/Statements.lean") > "$2"
}
if ! statements "$base" "$out/before"; then echo "Not compared: the version before does not build, or cannot be read."; exit 1; fi
if ! statements . "$out/after"; then echo "Not compared: this version does not build, or cannot be read."; exit 1; fi

count() { grep -c '^theorem ' "$1"; }
echo "Theorems: $(count "$out/before") before, $(count "$out/after") after."
# The line that starts with @@ names the declaration
if diff --unified=2 --show-function-line='^[a-z]' "$out/before" "$out/after" > "$out/diff"; then
    echo "No statement, definition or axiom changed."
else
    echo "Read whether a theorem is gone, asks for more or promises less, also through a definition that it uses."
    echo "If only a number changed, look for the change in the source."
    echo '```diff'
    tail -n +3 "$out/diff"
    echo '```'
fi
