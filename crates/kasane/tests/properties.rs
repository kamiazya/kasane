//! What holds for every input of a range, tried on random ones (proptest). `independent.rs` has the values and the ends.
#![expect(clippy::float_cmp, reason = "exact results")]

use kasane::{
    Srgb8, f32 as single,
    f64::{Degrees, LinearRgb, Oklab, Oklch, linear_to_srgb, srgb_to_linear},
    hue::{ChromaticRange, HueHistogram, MainHueOptions},
};
use proptest::prelude::*;
use std::num::NonZeroU16;

const CHROMATIC: ChromaticRange = ChromaticRange {
    min_chroma: 0.03,
    lightness: 0.15..=0.97,
};

/// Every `f64`, so also NaN and the infinities; every fourth time an ordinary number.
fn any_number() -> impl Strategy<Value = f64> {
    prop_oneof![3 => any::<u64>().prop_map(f64::from_bits), 1 => -2.0..2.0]
}

fn screen() -> impl Strategy<Value = Srgb8> {
    any::<u32>().prop_map(Srgb8::from_argb)
}

proptest! {
    /// Linear light within the gamut, not only the 256 steps of the screen.
    #[test]
    fn oklab_and_back(r in 0.0..=1.0, g in 0.0..=1.0, b in 0.0..=1.0) {
        let back = LinearRgb::from(Oklab::from(LinearRgb { r, g, b }));
        for (got, want) in [(back.r, r), (back.g, g), (back.b, b)] {
            prop_assert!((got - want).abs() < 1e-6, "{got} {want}");
        }
    }

    #[test]
    fn oklch_and_back(l in 0.0..=1.0, a in -0.5..0.5, b in -0.5..0.5) {
        let from = Oklab { l, a, b };
        let polar = Oklch::from(from);
        prop_assert!(polar.c >= 0.0 && (0.0..360.0).contains(&polar.h.0), "{polar:?}");
        prop_assert!(Oklab::from(polar).distance(from) < 1e-14, "{polar:?}");
    }

    /// The curve rises, so the order of two values stays. (It has a step of about 1e-8 where its two parts meet.)
    #[test]
    fn the_curve_rises_and_comes_back(a in 0.0..=1.0, b in 0.0..=1.0) {
        let (low, high) = (f64::min(a, b), f64::max(a, b));
        prop_assert!(srgb_to_linear(low) <= srgb_to_linear(high));
        prop_assert!(linear_to_srgb(low) <= linear_to_srgb(high) + 1e-7);
        prop_assert!((linear_to_srgb(srgb_to_linear(a)) - a).abs() < 1e-6);
    }

    /// A brighter channel is a brighter colour, and the contrast is 1 to 21 in either order.
    /// Properties: K1, K4
    #[test]
    fn luminance_rises_with_each_channel(color in screen(), other in screen(), channel in 0..3_usize) {
        let light = |c: Srgb8| LinearRgb::from(c).luminance();
        let mut brighter = [color.r, color.g, color.b];
        if brighter[channel] < 255 {
            brighter[channel] += 1;
            let [r, g, b] = brighter;
            let brighter = Srgb8 { r, g, b };
            prop_assert!(light(brighter) > light(color));
        }
        let contrast = light(color).contrast_ratio(light(other));
        prop_assert!((1.0..=21.0 + 1e-12).contains(&contrast));
        prop_assert_eq!(contrast, light(other).contrast_ratio(light(color)));
    }

    /// In both precisions: what comes out can be shown, or is a grey; the chroma never rises, the lightness and the hue
    /// stay, and a second time changes nothing.
    #[test]
    fn into_the_gamut(l in -0.2..1.2, c in 0.0..1.0, h in -720.0..720.0) {
        let from = Oklch { l, c, h: Degrees(h) };
        let to = from.to_gamut();
        prop_assert!(LinearRgb::from(to).is_in_gamut() || to.c == 0.0, "{to:?}");
        prop_assert!((0.0..=c).contains(&to.c) && to.l == l && to.h == from.h, "{to:?}");
        prop_assert_eq!(to.to_gamut(), to);

        #[expect(clippy::cast_possible_truncation, reason = "the same colour in f32")]
        let from = single::Oklch { l: l as f32, c: c as f32, h: single::Degrees(h as f32) };
        let to = from.to_gamut();
        prop_assert!(single::LinearRgb::from(to).is_in_gamut() || to.c == 0.0, "{to:?}");
        prop_assert!((0.0..=from.c).contains(&to.c) && to.l == from.l && to.h == from.h, "{to:?}");
        prop_assert_eq!(to.to_gamut(), to);
    }

    /// Any numbers at all: nothing panics, and the gamut holds.
    #[test]
    fn any_numbers_give_a_color(l in any_number(), c in any_number(), h in any_number()) {
        let from = Oklch { l, c, h: Degrees(h) };
        let to = from.to_gamut();
        prop_assert!(LinearRgb::from(to).is_in_gamut() || to.c == 0.0, "{to:?}");
        let _: Srgb8 = from.to_srgb8();
        let _: Srgb8 = LinearRgb { r: l, g: c, b: h }.to_srgb8();
        let hue = Oklch::from(Oklab { l, a: c, b: h }).h.0;
        prop_assert!((0.0..360.0).contains(&hue), "{hue}");
        let histogram = HueHistogram::new([from], NonZeroU16::MIN, &CHROMATIC);
        let main = histogram.main_hues(MainHueOptions { min_bins_apart: 0, bins_each_side: 0 });
        prop_assert!(main.len() <= 1);
    }

    /// Turning every hue of a picture by some bins turns its main hues by as many, and changes nothing else.
    #[test]
    fn turning_a_picture_turns_its_main_hues(
        // The hue as a bin and a place well within it, so that rounding does not move a colour to the next bin
        picture in prop::collection::vec((0.2..0.9, 0.0..0.3, 0..36_u8, 0.1..0.9), 0..40),
        turn in 1..36_u8,
        min_bins_apart in 0..8_usize,
        bins_each_side in 0..20_usize,
    ) {
        let main = |turn: u8| {
            let colors = picture.iter().map(|&(l, c, bin, place)| Oklch {
                l,
                c,
                h: Degrees((f64::from(bin) + place + f64::from(turn)) * 10.0),
            });
            let histogram = HueHistogram::new(colors, NonZeroU16::new(36).unwrap(), &CHROMATIC);
            histogram.main_hues(MainHueOptions { min_bins_apart, bins_each_side })
        };
        let (before, after) = (main(0), main(turn));
        prop_assert_eq!(before.len(), after.len());
        for (a, b) in before.iter().zip(&after) {
            prop_assert_eq!((a.bin + usize::from(turn)) % 36, b.bin);
            prop_assert_eq!(a.share, b.share);
            prop_assert!((a.mean_chroma - b.mean_chroma).abs() < 1e-12);
        }
    }
}
