# How exact the numbers are

You use a number from kasane and want to know how close it is, to what, and for which colours. This page lists the
main comparisons. [The calculation](../../crates/kasane/SPEC.md) has the formulas, other tolerances, and the limits of the
functions for shaders.

The numbers are those that the tests of this version allow. **In `f64` the last digits may change in a later version**: only a
difference of more than 1e-9 [counts as a breaking change](../../crates/kasane/SPEC.md#vectors). In `f32` the limits below hold
for later versions too, and so do the answers without an error.

The Rust itself is not proved. Some rows compare it with a [model whose bounds are proved](../../formal/README.md).

## Answers without an error

Tests on x86-64 and ARM Linux cover every input of these:

- The linear light of an 8-bit step, `LinearRgb::from`, is the number of its type (`f32` or `f64`) that is nearest to the
  exact light. Each of the 256 steps is tried.
- An 8-bit colour comes back from linear light and from OKLCH as the same colour, in `f32` and in `f64`. Each of the
  16,777,216 colours is tried through OKLCH, and each step through linear light.
- **Whether two 8-bit colours reach the contrast 3, 4.5 or 7** is right in `f64` for every pair. The pairs next
  to the limit are tried, and the others follow from the order of the luminances. In `f32` it is wrong for one pair in
  31 million (3), 47 million (4.5) or 142 million (7), so decide in `f64`.

The last one does not follow from the small errors below: near a limit, any error can change a yes into a no. It is tested
on its own.

## How to read the table

"At most" is the largest difference from what the row compares with. The evidence says how much it can carry:

| Evidence | Meaning |
|---|---|
| Every value | A test in release (`cargo test --release`; without it the slow ones are skipped) tries all inputs of the range. It holds for them, on a computer that calculates as IEEE 754 says, with a power and a cube root as exact as those of the systems that were tried |
| Samples | A test tries some inputs of the range. Another input can be further off |

Do not add "samples" to an error budget as if it were a bound.

| Id | Result | For | At most | Compared with | Includes | Evidence |
|---|---|---|---|---|---|---|
| `curve-f64` | `f64::srgb_to_linear` | The 256 steps of a channel | 5e-16 | The nearest `f64` to the exact light, from the model | Only rounding | Every value: `reference.rs` `the_light_of_each_step` |
| `curve-f32` | `f32::srgb_to_linear` | The 256 steps of a channel | 1e-6 | The same | Only rounding | Every value: `reference.rs` `each_step_and_back` |
| `luminance-f64` | `luminance` in `f64` | Every 8-bit colour | 1e-15 | The model | Only rounding | Every value: `reference.rs` `every_pair_of_colours` |
| `luminance-f32` | `luminance` in `f32` | Every 8-bit colour | 3e-7 | The same in `f64` | Only rounding | Every value: `exhaustive.rs` `every_colour_of_the_screen` |
| `oklab-f64` | `Oklab` in `f64` | 8 colours | 1e-7 | ColorAide, another library | Rounding, and matrices with other digits | Samples: `independent.rs` `oklab_of_another_library` |
| `oklab-f32` | `Oklab` in `f32`, each of the three numbers | Every 8-bit colour | 1e-6 | The same in `f64` | Only rounding | Every value: `exhaustive.rs` `every_colour_of_the_screen` |
| `gradient` | Luminance by which a pixel can be outside `wcag22::LuminanceRange::of_srgb_gradient`, in `f64` | Gradients between two 8-bit colours | 1e-15 | The pixels that can be drawn | Only rounding | Samples: `wcag22.rs` `the_range_contains_a_pixel_where_every_channel_is_rounded_down` |

A program can read the rows: the number that "at most" begins with is the limit that the named test uses, because the test
takes it from here (`crates/kasane/tests/limits/mod.rs`).

More about `gradient`: a measurement of all gradients for which a larger difference is expected found 6.7e-16, on
one computer (x86-64 Linux). The
[guide for backgrounds](../how-to-guides/check-background.md) explains it, and why it does not change whether text reaches
3, 4.5 or 7.

## What the numbers leave out

- **What a person sees.** The luminance, the contrast of WCAG 2.2 and OKLab are formulas. How well they agree with the eye of
  one person, or with a certain screen, is not a part of these numbers, and kasane does not measure it.
- **Colours that are not 8-bit.** All rows are about 8-bit colours or gradients between them.
- **What you calculate next.** An error grows or shrinks with each step, and near a limit a small one can change the answer.
- Other systems than x86-64 and ARM Linux. Powers and cube roots can differ in their last digits.
