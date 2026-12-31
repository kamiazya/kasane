# Check a luminance or a contrast ratio yourself

You have a number from `LinearRgb::luminance` or `Luminance::contrast_ratio`, and want to know what it means, how exact it is,
and how to find out without trusting this library. Go as deep as you need: each step works without the ones after it.

## 1. What is calculated

For a colour of the screen, with 8 bits a channel (0 to 255):

1. Each channel, divided by 255, is `s`. Its **linear light** is `s / 12.92` up to 0.04045, else `((s + 0.055) / 1.055) ^ 2.4`.
2. The **relative luminance** is `0.2126 r + 0.7152 g + 0.0722 b` of the linear light: 0 for black, 1 for white. No unit.
3. The **contrast ratio** of two luminances is `(lighter + 0.05) / (darker + 0.05)`: 1 for equal ones, 21 for black and white.

These are the definitions of [relative luminance](https://www.w3.org/TR/WCAG22/#dfn-relative-luminance) and
[contrast ratio](https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio) in WCAG 2.2. Its
[success criterion 1.4.3](https://www.w3.org/TR/WCAG22/#contrast-minimum), level AA, asks for a ratio of 4.5, or 3 for large
text; [1.4.6](https://www.w3.org/TR/WCAG22/#contrast-enhanced), level AAA, for 7, or 4.5 for large text. The ratio says
whether that standard is met, not whether everyone can read the text.

By hand, red on blue: the luminances are 0.2126 and 0.0722, so the ratio is 0.2626 / 0.1222 = 2.1489.

## 2. Values to compare with

| Colours | Ratio | 3 | 4.5 | 7 | What it shows |
|---|---|---|---|---|---|
| `#000000` on `#ffffff` | 21 | yes | yes | yes | The highest ratio |
| `#808080` on `#808080` | 1 | no | no | no | The lowest |
| `#767676` on `#ffffff` | 4.5422 | yes | yes | no | The lightest grey that reaches 4.5 on white |
| `#777777` on `#ffffff` | 4.4781 | yes | **no** | no | Rounded to 4.5 it would pass by mistake |

```rust
use kasane::{Srgb8, f64::LinearRgb, wcag22::TEXT_AA};

let ratio = |a, b| {
    let [a, b] = [a, b].map(|c| LinearRgb::from(Srgb8::from_argb(c)).luminance());
    a.contrast_ratio(b)
};
assert!((ratio(0xff0000, 0x0000ff) - 0.2626 / 0.1222).abs() < 1e-12);
assert!((ratio(0x767676, 0xffffff) - 4.5422).abs() < 5e-5 && ratio(0x767676, 0xffffff) >= TEXT_AA);
assert!((ratio(0x777777, 0xffffff) - 4.4781).abs() < 5e-5 && ratio(0x777777, 0xffffff) < TEXT_AA);
```

If your own numbers differ, look for these first:

- **`s ^ 2.2` for the linear light.** It is a common shortcut, up to about 0.0085 away in one channel. `#767676` on white then has
  4.4958, and fails.
- **The luminance of the values as they are stored**, without step 1. `#767676` on white then has 2.05.
- **0.03928 instead of 0.04045**, as in older texts of WCAG. For 8 bits a channel it changes nothing: no `s` lies between them
  (10 / 255 is 0.0392, 11 / 255 is 0.0431). So the values here cannot tell the two apart.

## 3. What you can rely on

| For colours of the screen | `f64` | `f32` |
|---|---|---|
| Luminance | Within 1e-9 | Within 3e-7 |
| Contrast ratio | Within 1e-9 | No limit is given |
| Does the ratio reach 3, 4.5 or 7? | Right for every pair | Wrong for about one pair in 31 million (3), 47 million (4.5) and 142 million (7), all within 2e-6 of the limit |
| The ratio does not depend on the order, is at least 1, and never falls when the lighter colour gets lighter or the darker one darker | Yes | Yes |

- The formulas and these limits are the contract. The last digits are not: they can change with the version, the processor and
  the way it is calculated.
- Luminances below 0 or above 1 come from colours that the screen cannot show. Nothing is promised about the ratio there.
- [SPEC.md](../../crates/kasane/SPEC.md#numbers-that-are-not-finite-or-overflow) says what a NaN gives.

How this is known:

| | How |
|---|---|
| The formula of the ratio does not depend on the order, gives 1 to 21, and never falls as the table says | **Proved** in Lean, about the formula |
| The Rust does so too | **Tested** on random luminances |
| The linear light of the 256 steps | A model with proved bounds gives each to 30 decimals. The Rust is **tested on all 256** |
| The luminance within 1e-9, in `f64` | **Tested on all colours**, against the bounds of the model: within 1e-15 |
| The ratio within 1e-9, in `f64` | From the luminances, and the few roundings after them: **estimated by hand**, with a wide margin, and **tested** on some colours |
| Whether a pair reaches 3, 4.5 or 7, in `f64` | The model has a function for this, and it is **proved** that an answer of this function is that of the definition (it can also say that a pair is too close to tell). The Rust is **tested** against the same function, written once more in the test, for **all pairs of colours**. For each darker colour, the test tries the two lighter colours next to the limit. The others follow, since a rounded ratio never falls when the lighter colour gets lighter |
| The luminance within 3e-7, in `f32` | **Tested** on all colours, against `f64` |
| How many pairs `f32` gets wrong | **Counted** on x86-64 Linux over all colours. The CI does not repeat it |

**The Rust code itself is not proved.** The proofs are about the formulas and the model; the tests tie the Rust to them. The
tests run on x86-64 and ARM Linux. No other system was tried.

**The answer for one pair of colours is not a theorem either.** The theorem is about the function of the model, for all colours.
What it answers for `#777777` on white comes from running it, so it also rests on the compiler of Lean, which is not proved. The
same goes for the 256 steps.

## 4. Check another implementation

[`check_contrast.py`](check_contrast.py) compares a few lines of Python with the same files that the Rust is tested with:

```sh
git clone https://github.com/kamiazya/kasane
cd kasane
python3 docs/how-to-guides/check_contrast.py
```

This takes the newest version. If your project uses kasane, run `git checkout <commit>` before the Python to check the version
that you have: the commit is the `rev` in your `Cargo.toml`, or what follows the `#` at kasane in your `Cargo.lock`. A commit
without this guide has no `check_contrast.py`: go back to the newest version with `git checkout main`.

It needs Python 3.9 or later and nothing else, and ends with an error if a value is wrong. Put your own calculation in place of
the three functions at its top, or read the files from your language. They are lines of fields separated by spaces, and `#`
starts a comment:

| File | Records to use | Calculated by |
|---|---|---|
| [`reference.txt`](../../test-vectors/reference.txt) | `light`: a step of a channel, its linear light. `contrast`: two colours, and 1 or 0 for reaching 3, 4.5 and 7 | The model, without the Rust code |
| [`color.txt`](../../crates/kasane/vectors/color.txt) | `tolerance`: first the largest difference allowed. `of`: a colour, and its luminance as the last field. `contrast`: two colours, ratio | The Rust itself |

So `reference.txt` can show that a formula is wrong, and `color.txt` only that you differ from the Rust. Passing means that you
agree on these colours, not on all. In arithmetic of 32 bits, do not expect to agree with every `contrast` record of
`reference.txt`: most of its pairs are the nearest to a limit that exist.

You can copy `reference.txt` into any project: it is under CC0-1.0, and [its README](../../test-vectors/README.md) explains it.
`color.txt` has the license of kasane, MIT or Apache-2.0, and the matrices of OKLab behind its values come from
[the work of others](../../THIRD_PARTY_NOTICES.md).

## 5. Run the tests

This needs Rust 1.97.1 or later; with an older one, cargo stops and says so. With [rustup](https://rustup.rs), in the same
folder, this works whatever your version is, and leaves your default as it is:

```sh
rustup toolchain install 1.97.1 --profile minimal
cargo +1.97.1 test --release -p kasane --test reference --test independent --test wcag22 --test exhaustive
```

To try a property of your own, add a test to `crates/kasane/tests/reference.rs`: `contrast_follows_the_order` there is one on
random luminances.

## 6. Check the proofs

With [elan](https://github.com/leanprover/elan), which fetches the right version of Lean the first time. Lean takes about 3 GB
of disk:

```sh
bash formal/check.sh
```

Once Lean is there, this took about 20 seconds on a machine with 4 cores. It ends with `formal: ok`.
[formal/README.md](../../formal/README.md) says which theorem belongs to which function, what is proved, and what is only
assumed. To ask the model about your own pairs of colours:

```sh
cd formal
echo "777777 ffffff" | lake exe reference contrast
```

`777777 ffffff 1 0 0` means: it reaches 3, but neither 4.5 nor 7.
