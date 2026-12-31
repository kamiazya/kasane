# The colour calculation

What every implementation of kasane computes. The Rust is the reference; `vectors/color.txt` holds values of its
`f64` module, within their tolerance.

## Values

| Name | Meaning |
|---|---|
| Packed colour | `0xAARRGGBB`, sRGB. The alpha is not read; packing writes `0xff` |
| Linear colour | Red, green and blue with the primaries of Rec. 709 and the white D65, 0 to 1 within the gamut |
| OKLab | Björn Ottosson's (2020), with the ten-digit matrices of his code, not the longer ones of CSS Color 4 |
| OKLCH | Lightness `l`, chroma `c` (0 or more) and hue `h` in degrees, 0 towards positive `a` and 90 towards positive `b`. A computed hue is in 0 to 360, 360 left out |

A hue is an angle, not a colour of its own:

- **Any finite hue is taken, and kept as it is given.** -30, 330 and 690 are the same hue. The larger the angle, the coarser
  its last bit: after 100 turns, OKLab was up to 4e-6 away from that of the angle within one turn in 32 bits (360 hues
  with `l` 0.7 and `c` 0.1), after 100,000 turns 7.1e-3, which is another colour. In 64 bits it was 7e-12 after 100,000 turns.
- **A grey is known by its chroma, not by its hue.** The hue computed for a grey has no meaning. Of the 16,777,216 colours of
  the screen, the 256 greys have a chroma of at most 3.8e-8 (1e-6 in 32 bits), and every other colour at least 1.05e-3
  (`feffff`); `tests/exhaustive.rs` tries all. So any limit between, such as 1e-4, tells them apart. In 32 bits the chroma of a
  grey depends on the last bit of the cube root: it was at most 2.7e-7 where it was measured, on x86-64 Linux with Rust 1.97.1,
  and can be higher with another cube root. What still looks grey is up to the application.

## Steps

1. **Decode** `s` (0 to 1): `s / 12.92` up to 0.04045, else `((s + 0.055) / 1.055) ^ 2.4`.
   For the 256 steps of a channel the Rust reads the result from a table, `src/srgb_steps.rs`: the number of the type nearest
   to the light. A tie would go to the even one, but there is none. The light is that of the exact step / 255, calculated by
   the model in [formal/](../../formal/README.md). So it is the same on every platform. `srgb_to_linear` calculates the
   formula with `powf` instead: for a step it was up to 4.7e-16 away in `f64` (7 units in the last place of the nearest
   number) and 1.9e-7 in `f32` (6 units), on Linux with glibc. Write the table again with
   `cargo run --release -p kasane --example srgb_steps`; `check.sh cpu` does, and compares. The tests check each number with
   the model, and once more with whole numbers alone.
2. **Encode** `v`, clamped to 0 to 1: `12.92 v` up to 0.0031308, else `1.055 v ^ (1 / 2.4) - 0.055`. To a byte: times 255,
   a half rounded up. [How exact both ways are, and how to check them](../../docs/how-to-guides/check-linear.md).
3. **To OKLab**: matrix, cube root, matrix. The cube root keeps the sign.
4. **Into the gamut**: a linear colour is shown if each component is within -1e-4 to 1 + 1e-4. If an OKLCH colour is not
   shown, its chroma is replaced by the low end of 24 halvings of 0 to `c`; lightness and hue stay. This is a chroma that
   can be shown, but not always the largest one: some hues leave the gamut and enter it again (`l` 0.345, `h` 264 and `c`
   0.4 give 0.203, though 0.2394 can be shown too). If no chroma tried is shown it becomes 0, and the encoding clamps the
   colour to white (lightness above 1) or black (below 0). Down to a lightness of about -0.046 the slack leaves some
   chroma, and the colour is black or a few steps from it.
5. **Relative luminance and contrast**: those of WCAG 2.2, from linear values: `0.2126 r + 0.7152 g + 0.0722 b`, and
   `(lighter + 0.05) / (darker + 0.05)`. Whether two colours of the screen reach 3, 4.5 or 7 is right in 64 bits for every
   pair, tested against a model with proved bounds (run on x86-64 and ARM Linux). In 32 bits it is wrong for one pair
   in 31 million (3), 47 million (4.5) or 142 million (7), all with a ratio within 2e-6 of the limit: decide in 64 bits.
   [How to check a ratio yourself](../../docs/how-to-guides/check-contrast.md).
6. **Distance in OKLab**: the root of the sum of the squares of the three differences.
7. **Hues of a picture**: bins of equal width from 0 degrees. A colour counts if its chroma is at least a given value and
   its lightness is in a given range, the ends included. A hue is an angle: -30 and 330 are the same. The main hues are the
   bins with a colour by falling sum of the chroma (equal sums by rising hue), leaving out each nearer than a given number
   of bins to one taken before it. The mean chroma and the share of a main hue are those of its bin and of the bins up to a
   given number away, each bin once. The share is of all colours, also those that do not count.
8. **A translucent colour over an opaque one**, in the encoded values: each channel is `top alpha + under (1 - alpha)`, a half
   rounded up. The alpha is clamped to 0 to 1. An alpha such as 0.01 is not exact in 64 bits, and what is a half by hand can
   then come out one step lower (14 over 164: 162, not 163). For a multiple of 1/256 every half is rounded up.
9. **Worst contrast on a background of many colours**: the contrast of a luminance with the nearer end of the range of the
   background, and 1 within the range. For a gradient in the encoded values the range is wide enough for the rounding to 8
   bits, up to 1e-15 in `f64`, which is tested and not proved: from the lowest luminance on the way (60 steps of a ternary
   search) with every channel half a step lower, to that of the lighter end with every channel half a step higher, and no
   further than the darkest and the lightest colour that the channels of the two ends can make. In `f64` a pixel can be
   outside the range only where all three channels are half way between two steps at the darkest place, as #d2c3e9 between
   #d5c3e7 and #d0c4ec. `cargo test --release -p kasane --test wcag22 -- --ignored --nocapture outside` tries all 51,745,212
   gradients with such a place, each in both directions, and finds a pixel outside in 463,662 of them, by 6.7e-16 at most.
   That is on x86-64 Linux: the last digits of a power depend on the system. A pixel outside by 1e-15 at most changes no
   answer: if the worst contrast of text in an 8-bit colour reaches 3, 4.5 or 7, its contrast with that pixel does too. This
   is tested for all pairs of 8-bit colours.
   [How to check the worst contrast yourself](../../docs/how-to-guides/check-background.md).

What an application does with the colours (limits for grey, roles, themes, which hue to use) is not part of this.

## Numbers that are not finite, or overflow

No input is an error.

| Input | Result |
|---|---|
| OKLCH to a packed colour, lightness NaN or infinite | Black |
| OKLCH to a packed colour, lightness so large that its cube overflows in the matrices (from about 1e103 in 64 bits, 1e13 in 32 bits) | Black |
| OKLCH to a packed colour, chroma or hue NaN or infinite | The grey of the lightness |
| Linear to a packed colour | Component by component: NaN is 0, an infinity is clamped |
| In gamut? | No, if a component is NaN or infinite |
| A translucent colour, alpha NaN | The colour below |
| Worst contrast, luminance of the front NaN | 1 |
| Contrast, one luminance NaN | 1, the lowest contrast. NaN if both are |
| Hues of a picture | A colour with a NaN, an infinite lightness or an infinite hue counts only in the number of all colours. An infinite chroma counts, and the mean chroma is infinite |
| OKLCH to OKLab or linear, hue NaN or infinite | With a chroma of 0, the grey of the lightness. Else `a` and `b`, or the linear colour, are NaN |
| OKLab to OKLCH, `a` or `b` NaN | The hue is 0. The chroma is NaN (infinite if the other one is infinite) |
| Decoding, encoding, other conversions, distance | A NaN goes through |

## In a shader

The WGSL is in `shaders/`, one function a file, for linear colours as `vec3<f32>`. The numbers are those of the steps above;
`tests/wgsl.rs` compares the digits with the Rust. `kasane-gpu-check/tests/gpu.rs` compares the results with
the `f64` of this crate on a GPU, so with the source of the vectors.

| Function | Step | Meant for | Outside that | Largest difference allowed |
|---|---|---|---|---|
| `oklab` | 3, with `x ^ (1 / 3)` for the cube root | Colours within the gamut | A negative cone response is 0 (step 3 keeps the sign) | 1e-6 |
| `from_oklab` | 3, backwards | OKLab of colours within the gamut | A component below 0 is 0, one above 1 stays | The same packed colour after `oklab` |
| `luma` | 5, the luminance | Colours within the gamut | Not clamped | 5e-7 |
| `srgb_to_linear` | 1 | 0 to 1 | Not clamped: below 0 the straight part goes on, above 1 the curve | 5e-7, relative where the result is beyond -1 to 1 |
| `linear_to_srgb` | 2, without the bytes | 0 to 1 | Clamped to 0 to 1 | 5e-7 |

- `oklab`, `from_oklab` and `luma` are compared for every fifth value of each channel; the curve for all 256 values of a
  channel and at both ends of its straight part.
- Outside the gamut the same file compares `oklab` (8e-6, linear components from -0.25 to 1.25) and `from_oklab` (3e-6, `l`
  from 0 to 1, `a` and `b` from -0.375 to 0.375) with the `f64`, clamped as the table says.
- The differences were measured on Mesa lavapipe, a GPU in software, and rounded up. WGSL bounds the error of `pow` but does
  not fix its bits, so another GPU can differ more; none was measured.
- A NaN or an infinity gives no defined result: WGSL lets a GPU assume that there is none.

## Vectors

`vectors/color.txt` has one record a line, separated by spaces. `#` starts a comment. Write it again with
`cargo run --release -p kasane --example vectors`; [some last digits](#changes-of-the-last-digits) then differ from the
recorded ones. The records of `test-vectors/reference.txt`, at the root of the
repository, are others: [its README](../../test-vectors/README.md) explains them, and `formal/generate.sh` writes it.

| Record | Fields |
|---|---|
| `tolerance` | Largest absolute difference allowed in 64-bit arithmetic; chroma up to which a colour is grey |
| `of` | Packed colour, `l`, `c`, `h`, relative luminance |
| `pack` | `l`, `c`, `h`, packed colour |
| `contrast` | Two packed colours, contrast |
| `hues` | Packed colours, `/`, main hues as `bin:mean chroma:share`: 36 bins, at least 3 apart, mean and share over the bin and one on each side, chroma from 0.03, lightness 0.15 to 0.97 |
| `grid` | FNV-1a (64 bits) over the packed colours, high byte first, of `l` = 0 to 1 by 0.01, `c` = 0 to 0.4 by 0.01, `h` = 0 to 359 by 1, `h` fastest |

- Packed colours are six hexadecimal digits, without the alpha; in `grid` they have the alpha `0xff`.
- **Packed colours and bins are exact.** Other numbers are within the tolerance. The hue of a grey is not compared: it is
  the direction of a rounding error.
- **In 32-bit arithmetic** OKLab is within 1e-6 for every colour of the screen (`tests/exhaustive.rs`
  compares all 16,777,216). Packed colours are within one step of a channel for all 1,490,760 colours of `grid`. More was
  found only where a hue leaves the gamut and enters it again (step 4). If the chroma, or one that the halvings try,
  is at a border of the gamut on such a hue, the last bits decide between two chromas far apart. The largest differences
  found there were 49 steps for blue (`l` 0.4514, `c` 0.31300265052579207, `h` 264.029) and 5 for nearly black colours
  (`l` up to 0.062). A change of 1e-6 in the chroma does the same in 64 bits.
- A change of a formula, a constant or the rounding is a breaking change if it changes a value that has to be exact, or
  moves another number by more than the tolerance. Exact are packed colours and bins (but for the borders of the gamut in
  the item above, where the last bits decide), the light of a step from `LinearRgb::from`, and in 64-bit arithmetic
  whether two colours of the screen reach 3, 4.5 or 7. The tolerance is 1e-9 in 64-bit arithmetic. In 32-bit arithmetic
  it is the limit that this file or a guide gives. The hue of a grey has none. Smaller changes, of the last digits, are not
  breaking, and a version may make them. They are listed [below](#changes-of-the-last-digits).

The values come from two places. `vectors/color.txt` is written by the Rust, so it shows that implementations agree, not that
the formulas are right. `test-vectors/reference.txt` is written by the model of [formal/](../../formal/README.md), without the
Rust: the linear light of each step, and which pairs of colours reach 3, 4.5 and 7.
`tests/independent.rs` checks the formulas against values that do not come from this code: the weights of the luminance,
calculated from the primaries of Rec. 709 and the white D65; the published digits of OKLab, and that a grey has the cube root
of its luminance as its lightness; the contrasts that WCAG names; and hues of pictures counted by hand.
`tests/wcag22.rs` does so for the worst contrast, with values by hand and with all pixels of random gradients.
`tests/reference.rs` compares the luminance and the contrast with a model whose answers are proved
([formal/](../../formal/README.md)).
`tests/exhaustive.rs` tries every colour of the screen, and every mix with an opacity that is a multiple of 1/256.
`tests/properties.rs` tries what holds for every input, such as the way there and back, on random ones.

### Changes of the last digits

- **After `3ce1dc3`, in 0.1.0**: the light of the 256 steps of a channel is the nearest number, instead of what `powf` gave
  on the platform. It is exact from now on. The results of an 8-bit colour change in the last digits, on x86-64 Linux by at
  most 5.6e-16 in the luminance and 9.5e-16 in OKLab in 64-bit arithmetic, and 4.8e-7 in OKLab in 32-bit arithmetic, which
  stays within its 1e-6. In `vectors/color.txt`, 293 records would differ: hues by at most 7.4e-13 degrees, but for those of
  greys, by up to 8.6e-7 degrees; other numbers by at most 2.7e-15. It is not written again.
  The same as before are the packed colours and bins of that file, all 16,777,216 colours after the way to linear light,
  OKLab or OKLCH and back, and which pairs reach 3, 4.5 or 7 in 64-bit arithmetic. In 32-bit arithmetic, fewer pairs are
  wrong.
