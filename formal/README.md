# Proofs about the contrast of WCAG

A Lean project of its own. It says what the contrast ratio is, proves what follows from that, and calculates it with integers,
so that the tests of the Rust code have answers to compare with that do not come from the Rust code. **You do not need it to
use, build or test kasane.** To check a contrast ratio, start with
[this guide](../docs/how-to-guides/check-contrast.md); most of it needs no Lean.

| | Here | In Rust | Compared by (`crates/kasane/tests/`) |
|---|---|---|---|
| Contrast ratio | `ratio` in [Contrast.lean](KasaneFormal/Contrast.lean) | `Luminance::contrast_ratio` | `contrast_follows_the_order` in `reference.rs` |
| Worst contrast on a background | `worst` | `LuminanceRange::worst_contrast` | `the_range_contains_the_drawn_gradient` in `wcag22.rs` |
| Linear light of a step | `IsLinear`, `low` in [Srgb.lean](KasaneFormal/Srgb.lean) | `srgb_to_linear` | `the_light_of_each_step` in `reference.rs` |
| Relative luminance | `IsLuminance`, `lowLuminance` | `LinearRgb::luminance` | `whether_a_pair_reaches_a_limit`, `every_pair_of_colours` |
| Does it reach 3, 4.5 or 7? | `verdict` | `contrast_ratio(..) >= limit` | `whether_a_pair_reaches_a_limit`, `every_pair_of_colours` |
| Luminances of a gradient | `mix`, `search` in [Gradient.lean](KasaneFormal/Gradient.lean), `IsCurve` in [Curve.lean](KasaneFormal/Curve.lean) | `LuminanceRange::of_srgb_gradient` | `the_range_contains_the_drawn_gradient` in `wcag22.rs` |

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
- For a gradient whose pixels are rounded to the nearest step: no pixel is lighter than the lighter end, moved by half a step
  (`lightest`, up to 2.4e-9), and none is darker than the place that the search of the Rust finds, moved by half a step
  (`darkest`, up to 3e-7). The curve of sRGB is not quite convex, since it steps up by 2.3e-9 at 0.04045: `line` says that this
  is all that is missing. The search is proved for exact numbers. Rounded pixels also lie between the channels of the two ends
  (`light_mono`). `range_contains` has all four bounds, as the Rust puts them together. `darkest` asks for a luminance at every
  place of the gradient: the real numbers have it, the rational numbers mostly do not.
- For colours of 8 bits a channel, the luminance in these proofs about gradients is the same as `IsLuminance`, which the Rust
  is tested against (`IsLuminance.isLight`). `near_iff` says what they ask of a pixel, channel by channel.

The proofs use the axioms of Lean's own logic (`propext`, `Classical.choice`, `Quot.sound`) and nothing else
([Axioms.lean](Axioms.lean) looks at every declaration). There is no dependency. `check.sh` also has `leanchecker` look at
every proof again, since a proof can be built without the check of the kernel, and shows no axiom for it.

## Tested, not proved

That the Rust does what the definitions say. The tests compare all 256 steps, the pairs of colours nearest to the limits, and
random luminances, and the range of random gradients with all their pixels. Whether two 8-bit colours reach a limit is
tested for all pairs, with the integers of `verdict` worked out once more in the test: for each darker colour it tries the
two lighter ones next to the limit, and the others follow from the order.

## Assumed

- That `f32` and `f64` round as `Arithmetic` asks. IEEE 754 says so for sums and quotients that are neither NaN nor infinite.
- That `powf` is as exact elsewhere as on the x86-64 and ARM Linux of the CI, where the tests run. The light of the 256 steps does not
  need it: the Rust reads it from a table (`crates/kasane/src/srgb_steps.rs`).
- That the definitions are those of the standard: read `ratio`, `straight`, `IsLinear` and `IsLuminance`. A wrong digit both
  here and in the Rust would agree; `crates/kasane/tests/independent.rs` compares the digits with other sources.
- That `search` takes the steps of the loop in `LuminanceRange::of_srgb_gradient`: read both. No test compares the two.
- The compiler of Lean, for the numbers in `test-vectors/reference.txt`.

## Not covered

The rounding of `f64` in the range of a gradient (measured, not proved), OKLab, the gamut, and the shaders. In `f32` the
answer can be wrong next to a limit. [SPEC.md](../crates/kasane/SPEC.md) has the measurements.

## A change that promises less

`check.sh` says that what is written here is proved. It passes, too, when a theorem is gone, asks for more or promises less.
`changes.sh` shows such a change. It writes the statements of all theorems, the axioms they rest on and the equations of all
definitions, for a checkout of the version before and for the one here, and compares the two:

```sh
bash formal/changes.sh ../kasane-before
```

The CI writes the same into the summary of the run for a pull request. It is a report, and never the reason for a failure.
A statement can change where its text does not, as in an implicit argument. Then the number after it changes. If only the
text changes, and not the number, a variable has another name.

What it cannot say: whether a changed statement is weaker, whether the model is right, and anything about the Rust, its
tests, `Main.lean` or `test-vectors/`. It shows a changed definition once, and not at the theorems that use it.
A theorem that a program adds without a place in the source is not shown.

## Working on it

With [elan](https://github.com/leanprover/elan), `bash formal/check.sh` checks everything here in seconds. After a change of
the model or of `test-vectors/pairs.txt`, write the file for the Rust tests again:

```sh
bash formal/generate.sh > test-vectors/reference.txt
```

`pairs.txt` has, for each limit, the 20 pairs of colours nearest above and the 20 nearest below, by how far
lighter + 0.05 is from limit × (darker + 0.05), then a few well-known greys on white, and 60 random pairs. [test-vectors/](../test-vectors/README.md) explains both files; they are under CC0-1.0, unlike what is
here.
