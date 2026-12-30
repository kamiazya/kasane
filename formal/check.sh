#!/usr/bin/env bash
# Checks the proofs, what they rest on, and that the file for the Rust tests is the one the model writes. Needs Lean
# (lean-toolchain names the version). The checks of the library itself, ../check.sh, do not need it.
set -euo pipefail
cd "$(dirname "$0")"
# A `sorry` is a warning, and so fails. KasaneFormal/Axioms.lean fails if a theorem rests on another axiom
lake build --wfail
bash generate.sh | diff - ../crates/kasane/vectors/reference.txt
echo "formal: ok"
