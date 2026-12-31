# Check the way from sRGB to linear light and back

The numbers of a colour like `#808080` are not amounts of light: `80` is half of `ff`, but the screen sends out about a fifth of
the light. `LinearRgb::from` and `srgb_to_linear` give the amount of light, `to_srgb8` and `linear_to_srgb` go back. This guide
says how exact they are, and how to check them, or your own, without trusting this library.

## 1. What is calculated

One channel at a time, with `s` the stored value and `v` the light, both from 0 to 1. A channel of 8 bits is `s` times 255.

| | Dark part | Else |
|---|---|---|
| To light | `s / 12.92`, up to `s` = 0.04045 | `((s + 0.055) / 1.055) ^ 2.4` |
| Back | `12.92 v`, up to `v` = 0.0031308 | `1.055 v ^ (1 / 2.4) - 0.055` |

This is the curve of sRGB, as in [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code). On the way back, `v`
is first clamped to 0 to 1, and `to_srgb8` takes the nearest of the 256 steps; a half goes up.

**When you need it**: to add or average light, as in blur, scaling a picture, or two lamps on one wall. Half black and half
white is `#bcbcbc` in light, but `#808080` if the stored values are averaged. For colours written like `#808080` or `rgb()`,
browsers mix the stored values by default, in gradients and for opacity: to get their colours, do not convert.

## 2. Values to compare with

| Stored | Light |
|---|---|
| `0a` (10), the last step of the dark part | 0.003035 |
| `0b` (11), the first step of the curve | 0.003347 |
| `80` (128) | 0.215861 |
| `bc` (188), the nearest to half of the light | 0.502886 |

```rust
use kasane::{Srgb8, f64::{LinearRgb, linear_to_srgb, srgb_to_linear}};

for (step, light) in [(10_u8, 0.003035), (11, 0.003347), (128, 0.215861), (188, 0.502886)] {
    assert!((srgb_to_linear(f64::from(step) / 255.0) - light).abs() < 5e-7);
}
// Half black and half white, in light
let half = LinearRgb { r: 0.5, g: 0.5, b: 0.5 };
assert_eq!(half.to_srgb8(), Srgb8 { r: 188, g: 188, b: 188 });
// Beyond white: kept on the way to light, lost on the way back
assert!(srgb_to_linear(1.1) > 1.2 && linear_to_srgb(1.2) == linear_to_srgb(1.0));
```

If your own numbers differ, look for these first:

- **`s ^ 2.2`**, a common shortcut. It is up to 0.0085 away in light, and `v ^ (1 / 2.2)` up to 9 steps of 255 in the dark.
- **0 to 255 where 0 to 1 is needed.**
- **Converted twice**, or not at all: many graphics interfaces convert on their own if a texture is marked as sRGB.
- **Opacity is not converted.** It is stored as it is.

## 3. What you can rely on

| | `f64` | `f32` | How this is known |
|---|---|---|---|
| A step of 8 bits to light | Within 1e-9 | Within 1e-6 | **Tested** on all 256, against a model that gives each to 30 decimals, with bounds that are **proved** in Lean |
| The same with `LinearRgb::from` | The nearest `f64` | The nearest `f32` | **Tested** on all 256, against the same model, and with whole numbers |
| A step to light and back is the same step | Yes | Yes | **Tested** on all 256 |
| `to_srgb8` takes the nearest step | Unless the light is within 1e-6 of a step of being half way between two | Within 1e-3 | **Tested** on both sides of all 255 places where the step changes |
| `linear_to_srgb(srgb_to_linear(s))` is `s`, from 0 to 1 | Within 1e-6 | No limit is given | **Tested** on random numbers |

The formulas and these limits are the contract; the last digits can change with the version. They can also differ between
platforms, except where a colour of 8 bits is converted with `LinearRgb::from`, which reads a table. The Rust code itself is
not proved: the tests tie it to the model.

What this does **not** say:

- **The two directions are not exact opposites.** The numbers of the standard are rounded, so the two parts do not quite meet:
  at `v` = 0.0031308 the way back drops by 3e-8. For 8 bits it changes nothing.
- **Light outside 0 to 1 does not come back.** `to_srgb8` cuts it off, which can change the hue. `Oklch::to_srgb8` keeps the hue
  and gives up some of the colour instead.
- **How much light your screen really sends out.** That depends on the screen and its settings. The curve is what sRGB says.

## 4. Check another implementation

[`check_linear.py`](check_linear.py) compares a few lines of Python with the values of the model:

```sh
git clone https://github.com/kamiazya/kasane
cd kasane
python3 docs/how-to-guides/check_linear.py
```

It needs Python 3.9 or later and nothing else, and ends with an error if a value is wrong. Put your own calculation in place of
its function `step`, and of `linear` in [`check_contrast.py`](check_contrast.py). Two things to know:

- **`linear` is also called between two steps**, such as with 10.499999, to find the light where the step changes. A table of
  256 values cannot answer that: leave out the check `borders` then.
- **For a calculation in 32 bits**, in `main`, change the limit from 1e-9 to 1e-6, and `near` from 1e-6 to 1e-3.

From another language, read the lines `light` of [`reference.txt`](../../test-vectors/reference.txt): a step, and its
light. The file is under CC0-1.0, so you can copy it into your project.

The program does not notice an error that is smaller than its limits, nor one that shows only between the steps, such as 0.03928
in place of 0.04045.

## 5. Run the tests and check the proofs

```sh
cargo test --release -p kasane --test reference --test independent --test properties
```

[The guide about the contrast](check-contrast.md#5-run-the-tests) says which Rust this needs, and
[its next part](check-contrast.md#6-check-the-proofs) how to check the proofs. For the light, look at `IsLinear` and
`low_bounds` in [Srgb.lean](../../formal/KasaneFormal/Srgb.lean): what the light of a step is, and that it lies between the
number of the model and the next one of 30 decimals, for all 256. The other guide says what the proof rests on.
