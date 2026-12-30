#!/usr/bin/env bash
# Writes the file of the reference model that the Rust tests read: bash generate.sh > ../test-vectors/reference.txt
set -euo pipefail
cd "$(dirname "$0")"
lake build --quiet --wfail reference >&2
echo "# Written by the reference model (formal/generate.sh), not by the Rust code. Do not edit."
echo "# light: a step of an sRGB channel, its linear light rounded down to 30 decimals"
.lake/build/bin/reference light | sed 's/^/light /'
echo "# contrast: two colours, and whether their contrast ratio reaches 3, 4.5 and 7"
.lake/build/bin/reference contrast < ../test-vectors/pairs.txt | sed 's/^/contrast /'
