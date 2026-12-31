#!/usr/bin/env bash
# Every check of this repository. Steps: cpu (formatting, clippy, tests in the release and debug profiles, the crate with each
# feature alone, the tests of each public crate without features, the documentation, the Python of the
# guides, the benchmarks run once, and the heap-use tests in memory/), gpu (the WGSL on Mesa
# lavapipe against the Rust), neg-cpu and neg-gpu (negative controls: the same tests must fail on wrong formulas,
# negative-controls.sh).
#
#   bash check.sh            # every step
#   bash check.sh cpu        # one step
#
# The gpu steps use lavapipe (mesa-vulkan-drivers) through VK_ICD_FILENAMES.
set -euo pipefail
cd "$(dirname "$0")"

steps=("$@")
[ ${#steps[@]} -eq 0 ] && steps=(cpu neg-cpu gpu neg-gpu)

cpu() {
    local -x RUSTFLAGS="-D warnings" RUSTDOCFLAGS="-D warnings"
    cargo fmt --all --check
    (cd memory && cargo fmt --check)
    cargo clippy --locked --release --workspace --all-features --all-targets -- -D warnings
    cargo clippy --locked --release -p kasane --all-targets -- -D warnings
    cargo test --locked --release --workspace --all-features --exclude kasane-gpu-check
    # Without features too, which is what a user gets who turns none on. One crate at a time: in one run, the
    # dev-dependencies of one crate would turn on features of another
    for p in $(awk '$1 == "public" { print $2 }' public-crates.txt); do
        cargo test --locked --release -p "$p" --no-default-features
    done
    # The debug profile too: the results must not depend on optimization
    cargo test --locked --workspace --all-features --exclude kasane-gpu-check
    cargo doc --locked --no-deps --workspace --all-features
    # The programs of the guides: another implementation, compared with the vectors and the table of a guide
    python3 docs/how-to-guides/check_contrast.py
    python3 docs/how-to-guides/check_background.py
    python3 docs/how-to-guides/check_linear.py
    # The table of the 256 steps is what the program writes
    cargo run --locked --release -p kasane --example srgb_steps | diff - crates/kasane/src/srgb_steps.rs
    # Each benchmark once: they still run
    cargo bench --locked -p kasane -- --test
    # The heap-use tests live in a workspace of their own (memory/Cargo.toml says why).
    (cd memory && cargo clippy --locked --release --all-targets -- -D warnings)
    (cd memory && cargo test --locked --release)
}

gpu() {
    VK_ICD_FILENAMES="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}" \
        cargo test --locked --release -p kasane-gpu-check -- --nocapture --test-threads 1
}

for s in "${steps[@]}"; do
    case "$s" in
        cpu | gpu) echo "== $s"; "$s" ;;
        neg-cpu | neg-gpu) echo "== $s"; bash negative-controls.sh "${s#neg-}" ;;
        *) echo "unknown step $s (cpu, neg-cpu, gpu, neg-gpu)" >&2; exit 2 ;;
    esac
done
