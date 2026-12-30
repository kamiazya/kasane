# Proofs about the contrast of WCAG

A Lean project of its own. It says what the contrast ratio is, proves what follows from that, and calculates it with integers,
so that the tests of the Rust code have answers to compare with that do not come from the Rust code. **You do not need it to
use, build or test kasane.**

| | Here | In Rust | Compared by (`crates/kasane/tests/`) |
|---|---|---|---|
| Contrast ratio | `ratio` in [Contrast.lean](KasaneFormal/Contrast.lean) | `Luminance::contrast_ratio` | `contrast_follows_the_order` in `reference.rs` |
| Worst contrast on a background | `worst` | `LuminanceRange::worst_contrast` | `the_range_contains_the_drawn_gradient` in `wcag22.rs` |
| Linear light of a step | `IsLinear`, `low` in [Srgb.lean](KasaneFormal/Srgb.lean) | `srgb_to_linear` | `the_light_of_each_step` in `reference.rs` |
| Relative luminance | `IsLuminance`, `lowLuminance` | `LinearRgb::luminance` | `whether_a_pair_reaches_a_limit` |
| Does it reach 3, 4.5 or 7? | `verdict` | `contrast_ratio(..) >= limit` | `whether_a_pair_reaches_a_limit`, `every_pair_near_a_limit_is_compared` |

## Proved

About the definitions above, in every linearly ordered field, so for the real numbers, and **for luminances of 0 or more** (the
highest ratio: from 0 to 1). `Luminance` can hold any number; below 0 the ratio can be less than 1.

- The ratio does not depend on the order of the two colours, is at least 1, grows with the lighter luminance, falls with the
  darker one, and is highest, 21, for black and white (`ratio_comm`, `one_le_ratio`, `ratio_mono_light`, `ratio_anti_dark`,
  `ratio_le_black_white`, `black_white`).
- No luminance of a background has less contrast than `worst` says (`worst_le`). A range that is too wide only lowers the
  answer (`worst_wider`).
- All of this but the number 21 **also holds when each step is rounded**, if the rounding keeps the order, and keeps 1 and the
  constant that is added (`Arithmetic`).
- The linear light of the 256 steps lies between bounds 1e-30 apart (`low_bounds`), and an answer of `verdict` is the answer
  of the standard (`verdict_of_colors`). The power 2.4 is said as `y ^ 5 = x ^ 12`, so no real numbers are calculated. Most
  steps have no such `y` among the rational numbers: these two theorems are about the real ones.

The proofs use the axioms of Lean's own logic (`propext`, `Classical.choice`, `Quot.sound`) and nothing else
([Axioms.lean](KasaneFormal/Axioms.lean)). There is no dependency.

## Tested, not proved

That the Rust does what the definitions say. The tests compare all 256 steps, the pairs of colours nearest to the limits, and
random luminances. Every pair of 8-bit colours so near to a limit that `f64` could answer wrongly is among those compared.

## Assumed

- That `f32` and `f64` round as `Arithmetic` asks. IEEE 754 says so for sums and quotients that are neither NaN nor infinite.
- That `powf` is as exact elsewhere as on the x86-64 and ARM Linux of the CI, where the tests run.
- That the definitions are those of the standard: read `ratio`, `straight`, `IsLinear` and `IsLuminance`. A wrong digit both
  here and in the Rust would agree; `crates/kasane/tests/independent.rs` compares the digits with other sources.
- The compiler of Lean, for the numbers in `vectors/reference.txt`.

## Not covered

The luminance range of a gradient (`of_srgb_gradient`), OKLab, the gamut, and the shaders. In `f32` the answer can be wrong next
to a limit ([SPEC.md](../crates/kasane/SPEC.md)).

## Working on it

With [elan](https://github.com/leanprover/elan), `bash formal/check.sh` checks everything here in seconds. After a change of
the model or of `pairs.txt`, write the file for the Rust tests again:

```sh
bash formal/generate.sh > crates/kasane/vectors/reference.txt
```

`pairs.txt` has, for each limit, the 20 pairs of colours nearest above and the 20 nearest below, a few well-known greys on
white, and 60 random pairs.
