# Check text on a gradient or a picture yourself

Behind a text there is often more than one colour, and the contrast is different at each place. `LuminanceRange` answers for the
worst one. This guide says what that answer means, and how to find it again without trusting this library.
[The other guide](check-contrast.md) does the same for two colours, and explains luminance and contrast ratio.

## 1. What is calculated

Only the luminance of the background matters for the ratio, not its hue. So the background is reduced to two numbers, its
darkest and its lightest luminance:

- **A picture, or any list of colours** (`of_colors`): the darkest and the lightest of them.
- **A gradient between two colours** (`of_srgb_gradient`): a range that all its pixels lie in, without drawing it.

The **worst contrast** of a text (`worst_contrast`) is its ratio with the nearer end of that range. If the luminance of the
text lies within the range, it is 1.

## 2. Values to compare with

Where a channel of a pixel is half way between two steps, either is the nearest, and programs differ. The table takes the
worse one, so your own lowest pixel can be a little higher: with every half rounded up, 3.9389 at `#b94600` in the first row.

| Text | Background | At the ends | Lowest of all pixels | `worst_contrast` |
|---|---|---|---|---|
| Black | `#ff0000` to `#00ff00` | 5.2520, 15.3040 | **3.9141**, at `#b94500` | 3.9138 |
| Black | `#ff0000` to `#0000ff` | 5.2520, 2.4440 | **1.9501**, at `#4b00b3` | 1.9479 |
| White | `#1971f0` to `#286cfd` | 4.5049, 4.5126 | **4.4857**, at `#216ff7` | 4.4764 |
| White | `#ff0000` to `#00ff00` | 3.9985, 1.3722 | 1.3721, at `#01ff00` | 1.3664 |
| White | `#1a2a6c` to `#b21f1f` | 13.1939, 6.7551 | 6.7551, at `#b21f1f` | 6.7169 |

```rust
use kasane::{Srgb8, f64::LinearRgb, wcag22::LuminanceRange};

let worst = |text, from, to| {
    let [text, from, to] = [text, from, to].map(Srgb8::from_argb);
    LuminanceRange::of_srgb_gradient(from, to).worst_contrast(LinearRgb::from(text).luminance())
};
assert!((worst(0x000000, 0xff0000, 0x00ff00) - 3.9138).abs() < 5e-5);
assert!((worst(0x000000, 0xff0000, 0x0000ff) - 1.9479).abs() < 5e-5);
assert!((worst(0xffffff, 0x1971f0, 0x286cfd) - 4.4764).abs() < 5e-5);
assert!((worst(0xffffff, 0xff0000, 0x00ff00) - 1.3664).abs() < 5e-5);
assert!((worst(0xffffff, 0x1a2a6c, 0xb21f1f) - 6.7169).abs() < 5e-5);

// Grey text on black and white: 4.62 and 4.54, but its luminance lies between them
let two = LuminanceRange::of_colors([0x000000, 0xffffff].map(Srgb8::from_argb)).unwrap();
assert_eq!(two.worst_contrast(LinearRgb::from(Srgb8::from_argb(0x767676)).luminance()), 1.0);
```

What the table shows:

- **Looking only at the two ends is a mistake.** In the first row both reach 4.5, and the middle does not: it is darker than
  both. For text lighter than the background the ends are nearly the worst place, but near a limit that is not enough: in the
  third row both reach 4.5, and a pixel between them does not, only because of the rounding to 8 bits.
- **`worst_contrast` is a little lower than the lowest pixel.** It allows for the rounding of each channel, which can go the
  wrong way for all three at once.

## 3. What you can rely on

**The answer is a lower bound.** If it reaches a limit, so does every pixel; for a gradient the last row of the table below is the
one reservation. If it does not reach the limit, the text can still pass:

- For a gradient the bound is a little too low, as in the table. If the answer is just below a limit, decide with the pixels.
- If the text lies within the range the answer is 1, even if no colour of the background is that light. For grey text on a
  pattern of black and white, compare with each colour.
- The worst place may be where there is no letter. WCAG looks at the background behind the letters.

It holds for a gradient between two opaque colours that is mixed in the values as they are stored (what CSS does by default for
colours like `#ff0000`), and then rounded to the nearest 8 bits. **It does not hold** for a gradient that is mixed in another
space, is translucent, or has more than two colours (take each part alone), nor if its ends were rounded before, or the program
that draws it dithers or cuts instead of rounding. Use `of_colors` on the drawn pixels then.

How this is known:

| | How |
|---|---|
| No colour within a range has less contrast than `worst_contrast` says | **Proved** in Lean, about the formula, also with each step rounded. In Rust **tested** on random gradients |
| All pixels of a gradient lie in the range | **Proved** in Lean for exact numbers, except for up to 3e-7 of the luminance at the dark end and 2.4e-9 at the light one |
| A pixel outside the range by 1e-15 at most changes no answer: if the worst contrast of text in an 8-bit colour reaches 3, 4.5 or 7, its contrast with that pixel does too | **Tested** for all pairs of 8-bit colours |
| In `f64`, a pixel is outside the range by 1e-15 at most | **Tested** on all pixels of some thousands of random gradients. On one computer also on every gradient whose darkest place is just where all three channels are half way between two steps, the only ones where the rounding matters: it was 6.7e-16 at most. Not proved |

The Rust code itself is not proved. As the last two rows say, a pixel can be outside the range in the last digits of the
luminance. In the gradients that were tried this changes no answer at 3, 4.5 or 7.

## 4. Look at the pixels yourself

[`check_background.py`](check_background.py) draws the gradient, calculates the ratio at each pixel, and takes the lowest. It
uses neither the range nor the Rust, so it can show that they are wrong:

```sh
git clone https://github.com/kamiazya/kasane
cd kasane
python3 docs/how-to-guides/check_background.py
python3 docs/how-to-guides/check_background.py 000000 ff0000 00ff00
```

It needs Python 3.9 or later and nothing else. The first call compares the pixels of the table above, and ends with an error if
one is wrong. The second takes a text and the two ends of a gradient, and prints `lowest contrast 3.9141, at #b94500`.
`worst_contrast` for the same colours has to be the same or a little lower. If it is higher, please report it.

## 5. Run the tests, check the proofs

[Steps 5 and 6 of the other guide](check-contrast.md#5-run-the-tests) have the commands. The tests for backgrounds are in
`crates/kasane/tests/wcag22.rs`: `the_range_contains_the_drawn_gradient` draws random gradients. The theorems are `worst_le` in
[Contrast.lean](../../formal/KasaneFormal/Contrast.lean) and `range_contains` in
[Gradient.lean](../../formal/KasaneFormal/Gradient.lean).
