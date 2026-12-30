# Test vectors

Inputs and expected values from [kasane](https://github.com/kamiazya/kasane), a library for colour calculations: the linear
light of the 256 steps of an sRGB channel, and whether two colours reach the contrast ratios that WCAG 2.2 asks for. Use them to
check another implementation, in any language. You do not need to read the code of kasane: the formulas are below.

They are samples, not a proof: an implementation that agrees with all of them can still be wrong elsewhere. If you read a copy
of this file in another project, its links to other directories lead into the kasane repository.

## License

These files are under [CC0-1.0](LICENSE): copy them, change them and distribute them, without asking and without naming the
source.

- `reference.txt`
- `pairs.txt`
- `README.md`, this file

CC0 does not grant any patent or trademark rights.

This holds for the listed files only. Being in this directory does not put a file under CC0. CC0 cannot be taken back, so a file
is added to the list only after its origin has been checked. The rest of kasane is under
[MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE), at your option, with the parts of others in
[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md). That includes:

- the program that wrote the values and its model in Lean ([formal/](../formal/README.md)), and the tests that read them;
- [`color.txt`](../crates/kasane/vectors/color.txt), more values of kasane. Many of them are calculated with OKLab, whose
  matrices come from the code of Björn Ottosson, under the MIT license. So that file is not all our own work, and stays as it is.

## The files

| File | Contains | Lines |
|---|---|---|
| [`reference.txt`](#referencetxt) | The inputs and the expected values | 256 `light`, 189 `contrast` and 3 comments |
| [`pairs.txt`](#pairstxt) | Only the inputs of `contrast` | 189 |

ASCII text, one case per line, fields separated by single spaces. A line that starts with `#` is a comment. A colour is six
hexadecimal digits in lower case, two each for red, green and blue: `rrggbb`, each from 0 to 255. kasane is young, so note the
commit when you copy the files.

### reference.txt

`light STEP VALUE`: the linear light of one channel.

- `STEP` is the stored value of the channel, from 0 to 255.
- `VALUE` is its linear light, from 0 to 1, rounded down to 30 decimals.

`contrast COLOUR COLOUR AT_3 AT_4_5 AT_7`: whether the contrast ratio of two colours reaches a limit.

- `AT_3`, `AT_4_5` and `AT_7` are 1 if the ratio is at least 3, 4.5 and 7, otherwise 0. The order of the colours does not matter.

```text
s = step / 255
light(step) = s / 12.92                      if s <= 0.04045
              ((s + 0.055) / 1.055) ^ 2.4    otherwise

luminance(r, g, b) = 0.2126 * light(r) + 0.7152 * light(g) + 0.0722 * light(b)
ratio(x, y)        = (max(x, y) + 0.05) / (min(x, y) + 0.05)      of two luminances
```

These are the curve of sRGB (IEC 61966-2-1), and the relative luminance and the contrast ratio of WCAG 2.2.

**Comparing**

| Lines | In 64-bit floating point (`f64`, double) | In 32-bit (`f32`, float) |
|---|---|---|
| `light` | Within 1e-9, the limit that kasane promises | Within 1e-6 |
| `contrast` | The same three digits, for every line | Do not expect every line to agree |

- Read `VALUE` as the nearest number of your type.
- The test of the Rust code is stricter for `light` in `f64`: it allows 5e-16. The largest difference measured there, on x86-64
  Linux, was 4.5e-16. Another `pow` can round in another way.
- Compare the ratio itself with the limit. Do not round it first: `777777` on `ffffff` has 4.478, which is not 4.5.
- Most pairs are so near to a limit that the rounding of `f32` can decide the answer. So `contrast` also asks for more than the
  1e-9 of `light`: with random errors of up to 1e-15 added to the light of the steps 1 to 254, all lines agreed in each of 300 tries;
  with 1e-14, at least one line was wrong in 277 of 300.

### pairs.txt

`COLOUR COLOUR`: the 189 pairs of the `contrast` lines, in the same order. Use it to run your own program on the pairs; the
answers are in `reference.txt`.

| Lines | Pairs |
|---|---|
| 1 to 120 | For each limit, 3, then 4.5, then 7: the 20 nearest that reach it, then the 20 nearest that do not, nearest first. Near means a small `lighter + 0.05 - limit * (darker + 0.05)`, without its sign, for the two luminances |
| 121 to 129 | Chosen by hand: black, white and greys, and one colour with itself |
| 130 to 189 | Random |

## What they do not show

- That an implementation is right for every pair of colours. These are 189 pairs.
- The value of a contrast ratio: the files only say which limits it reaches.
- The light between two steps, and the way back from light to a step.
- Anything else in kasane, such as OKLab, gamuts, hues or colours that are partly transparent.

## How they were made

A model of the formulas in Lean, [formal/](../formal/README.md), calculated `reference.txt` with integers, without the Rust code.
It is proved that the bounds of the model for the 256 steps, 1e-30 apart, hold for the definition, and that an answer of its
function for the limits is the answer of the definition. The run that wrote the file also rests on the compiler of Lean, which is
not proved. The pairs were chosen for kasane. No third-party data went into the files.

`bash formal/generate.sh` writes `reference.txt` from `pairs.txt`, and `bash formal/check.sh` checks that the file is still the
one that the model writes. Both need Lean.

[`reference.rs`](../crates/kasane/tests/reference.rs) compares the Rust with the file, and
[`check_contrast.py`](../docs/how-to-guides/check_contrast.py) does the same for a few lines of Python.
