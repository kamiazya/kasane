//! The contrast of WCAG 2.2 (Recommendation of 12 December 2024) where the background is not one colour.
//!
//! Text that reaches the limit in the worst place reaches it everywhere (on a gradient, but for the last digits:
//! [`LuminanceRange::worst_contrast`]). Below the limit the text can still pass: the
//! techniques of the W3C (G18, F83) look at the background behind each letter, and the worst place may lie between the
//! letters. Passing means meeting the standard, not that everyone can read the text.
//!
//! ```
//! use kasane::{Srgb8, f64::LinearRgb, wcag22::{LuminanceRange, TEXT_AA}};
//!
//! let [red, green, black] = [0xff_0000, 0x00_ff00, 0].map(Srgb8::from_argb);
//! let text = LinearRgb::from(black).luminance();
//!
//! // Black passes on both ends of the gradient, but not in its darker middle
//! assert!(LuminanceRange::of_colors([red, green]).unwrap().worst_contrast(text) >= TEXT_AA);
//! assert!(LuminanceRange::of_srgb_gradient(red, green).worst_contrast(text) < TEXT_AA);
//! ```

use crate::{
    Srgb8,
    f64::{LinearRgb, Luminance, srgb_to_linear},
};

/// 1.4.3, level AA: text.
pub const TEXT_AA: f64 = 4.5;
/// 1.4.3, level AA: large text (at least 18 point, or 14 point and bold, or an equivalent size for Chinese, Japanese and
/// Korean).
pub const LARGE_TEXT_AA: f64 = 3.0;
/// 1.4.6, level AAA: text.
pub const TEXT_AAA: f64 = 7.0;
/// 1.4.6, level AAA: large text.
pub const LARGE_TEXT_AAA: f64 = 4.5;
/// 1.4.11, level AA: parts of controls and of graphics that are needed to understand them.
pub const NON_TEXT_AA: f64 = 3.0;

/// The darkest and the lightest luminance of a background.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LuminanceRange {
    darkest: Luminance,
    lightest: Luminance,
}

impl LuminanceRange {
    /// Of the colours of a picture, or of the part behind the text. `None` without a colour.
    pub fn of_colors(colors: impl IntoIterator<Item = Srgb8>) -> Option<Self> {
        colors
            .into_iter()
            .map(|c| LinearRgb::from(c).luminance())
            .fold(None, |range, y| {
                Some(range.map_or(
                    Self {
                        darkest: y,
                        lightest: y,
                    },
                    |r: Self| Self {
                        darkest: Luminance(r.darkest.0.min(y.0)),
                        lightest: Luminance(r.lightest.0.max(y.0)),
                    },
                ))
            })
    }

    /// Contains the luminances of a gradient between two opaque colours that is interpolated in sRGB as it is encoded, and
    /// rounded to the nearest 8 bits a channel. The middle can be darker than both ends (red to green). The range itself is
    /// rounded: in the gradients that were tried, no pixel was outside it by more than 1e-15.
    ///
    /// The ends must be the exact colours of the gradient. Not for ends that were themselves rounded, such as the results of
    /// [`Srgb8::over_encoded`] for a gradient under a translucent layer: there are then two roundings, and pixels can lie
    /// outside the range. Use [`Self::of_colors`] on the pixels instead. Nor for a gradient in another space or with a varying
    /// alpha, or for a renderer that dithers, cuts instead of rounding, or approximates the interpolation.
    #[must_use]
    pub fn of_srgb_gradient(from: Srgb8, to: Srgb8) -> Self {
        const HALF_STEP: f64 = 0.5 / 255.0;
        let channels = |c: Srgb8| [c.r, c.g, c.b].map(|v| f64::from(v) / 255.0);
        let (a, b) = (channels(from), channels(to));
        let luminance = |encoded: [f64; 3]| {
            let [r, g, b] = encoded.map(srgb_to_linear);
            LinearRgb { r, g, b }.luminance().0
        };
        // The luminance at `t`, with every channel moved by `shift`. The curve of sRGB is convex but for a
        // step up of 2.3e-9 at 0.04045, and so is this in `t`: `darkest` in `formal/KasaneFormal/Gradient.lean` allows for it
        let light = |t: f64, shift: f64| -> f64 { luminance([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t + shift)) };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..60 {
            let (left, right) = (low + (high - low) / 3.0, high - (high - low) / 3.0);
            if light(left, -HALF_STEP) <= light(right, -HALF_STEP) {
                high = right;
            } else {
                low = left;
            }
        }
        // Rounding keeps each channel between its two ends, which is the better bound for nearly equal colours
        // and the luminance of a colour, so that no rounding of `f64` puts a pixel beyond it
        let each = |f: fn(u8, u8) -> u8| {
            let color = Srgb8 {
                r: f(from.r, to.r),
                g: f(from.g, to.g),
                b: f(from.b, to.b),
            };
            LinearRgb::from(color).luminance().0
        };
        Self {
            darkest: Luminance(light(f64::midpoint(low, high), -HALF_STEP).max(each(u8::min))),
            lightest: Luminance(light(0.0, HALF_STEP).max(light(1.0, HALF_STEP)).min(each(u8::max))),
        }
    }

    #[must_use]
    pub fn darkest(self) -> Luminance {
        self.darkest
    }

    #[must_use]
    pub fn lightest(self) -> Luminance {
        self.lightest
    }

    /// A lower bound of the contrast ratio between something of the luminance `front` and any colour of this background: 1 if
    /// `front` lies within the range, even if no colour has just that luminance. Also 1, the lowest, if `front` is NaN.
    /// For [`Self::of_colors`] the bound holds in `f64` too. For [`Self::of_srgb_gradient`] a pixel can be below it in the
    /// last digits. In the gradients that were tried, if the bound of an 8-bit colour reaches 3, 4.5 or 7, every pixel does.
    ///
    /// `front` is one opaque colour of the screen, so its luminance is from 0 to 1. Translucent text has another colour at
    /// each place of the background: compare the two colours of each pixel instead.
    ///
    /// [How this is known, and how to check it](https://github.com/kamiazya/kasane/blob/main/docs/how-to-guides/check-background.md)
    #[must_use]
    pub fn worst_contrast(self, front: Luminance) -> f64 {
        if front < self.darkest {
            front.contrast_ratio(self.darkest)
        } else if front > self.lightest {
            front.contrast_ratio(self.lightest)
        } else {
            1.0
        }
    }
}
