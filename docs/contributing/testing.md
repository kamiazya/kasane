# How kasane is tested

`bash check.sh`, or one step of it: `cpu`, `neg-cpu`, `gpu`, `neg-gpu`. What the tests compare with:

- **Values that do not come from this code**: the primaries of Rec. 709, the published digits of OKLab, the OKLab of
  another library (ColorAide), the contrasts that WCAG names, and pictures counted by hand.
- **A model whose answers are proved** ([formal/](../../formal/README.md)), for the contrast of WCAG. It is written in Lean and
  wrote `test-vectors/reference.txt`, so the tests need no Lean. `bash formal/check.sh` checks the proofs and that
  file, and does need it. CI runs it when one of the two has changed; a pull request can be merged without it.
- **Whole numbers alone**: each of the 256 steps of the curve of the screen (`src/srgb_steps.rs`) is compared with the exact
  light by integer powers. `check.sh cpu` also writes that file again and compares it.
- **Properties** on random inputs: the way there and back, a gamut that holds, a luminance that rises, any number at all, and
  the range of a gradient against all pixels that can be drawn from it.
- **Values recorded from the code itself** (`crates/kasane/vectors/color.txt`): they show that a value changed, not that it is right.
- **The GPU against the CPU**, within the largest differences measured on Mesa lavapipe, a GPU in software. No other GPU is
  tested.
- **The heap** (`memory/`): how much the main hues of a picture allocate, exactly.

The tests take the limits of the rows of [How exact the numbers are](../reference/accuracy.md) from that page; other limits are
in the tests. A larger number on that page is a weaker test: say so in the pull request, and why. If `SPEC.md` or a guide has
the same number, change it there too.

CI runs all of this on x86-64 Linux, and the CPU tests in release also on ARM Linux.

The two `neg-` steps check the tests themselves: `negative-controls.sh` makes small wrong changes to the formulas, each in a
copy, and requires the named tests to fail. When you add a formula, add such a line.

The `cpu` step runs the tests with all features, and those of each crate of `public-crates.txt` without features, which
is what a user gets who turns none on. On a pull request, CI also compares the crates with the base
(`.github/scripts/compat.py`): a removed crate, feature or default feature, or a crate made `publish = false`, fails the
check unless `public-crates.txt` has a `removed` line that says why. The api-diff report (not required) lists the public
items that the base has without features and the head lacks: an item moved behind a new feature is one of them.

`cargo bench -p kasane --bench color` measures the time on your computer.
