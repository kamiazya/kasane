//! Values that do not come from this code: the primaries of Rec. 709, the published digits of `OKLab`, the `OKLab` of
//! another library, the contrasts of WCAG, pictures counted by hand, and what the documentation says about ends and about
//! numbers that are not finite.
#![expect(clippy::unreadable_literal, reason = "the digits as published")]
#![expect(clippy::float_cmp, reason = "exact results")]

use kasane::{
    Srgb8, f32 as single,
    f64::{Degrees, LinearRgb, Luminance, Oklab, Oklch, linear_to_srgb, srgb_to_linear},
    hue::{ChromaticRange, HueHistogram, MainHue, MainHueOptions},
};
use std::{cmp::Ordering, num::NonZeroU16};

fn mul(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
}

fn inverse(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let at = |r: usize, c: usize| m[r % 3][c % 3];
    let cofactor = |r: usize, c: usize| at(r + 1, c + 1) * at(r + 2, c + 2) - at(r + 1, c + 2) * at(r + 2, c + 1);
    let det: f64 = (0..3).map(|c| at(0, c) * cofactor(0, c)).sum();
    [0, 1, 2].map(|r| [0, 1, 2].map(|c| cofactor(c, r) / det))
}

// The Y of each primary of Rec. 709 is its share of the luminance of white. Calculated from the chromaticities of the
// primaries and of the white D65; WCAG has the weights with four digits
/// Properties: K4
#[test]
fn the_weights_of_the_luminance() {
    let primaries = [[0.64, 0.30, 0.15], [0.33, 0.60, 0.06], [0.03, 0.10, 0.79]]; // x, y and z of red, green and blue
    let white = [0.3127 / 0.3290, 1.0, 0.3583 / 0.3290];
    let amounts = mul(inverse(primaries), white);
    for (rgb, y) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().zip(0..) {
        let [r, g, b] = rgb;
        let want = primaries[1][y] * amounts[y];
        assert!(
            (LinearRgb { r, g, b }.luminance().0 - want).abs() < 5e-5,
            "{rgb:?} {want}"
        );
    }
}

// White is (1, 0, 0) in OKLab, and the lightness of a grey is the cube root of its luminance
#[test]
fn oklab_of_greys() {
    for v in (0..=100).map(|v| f64::from(v) / 100.0) {
        let grey = LinearRgb { r: v, g: v, b: v };
        let lab = Oklab::from(grey);
        assert!((lab.l - grey.luminance().0.cbrt()).abs() < 1e-7, "{lab:?}");
        assert!(lab.a.abs() < 1e-7 && lab.b.abs() < 1e-7, "{lab:?}");
    }
}

// The OKLab of another library, ColorAide 8.20 (`Color(hex).convert("oklab")`, ten digits). It goes through XYZ with the
// matrices of CSS Color 4, which were calculated again with more digits, so the last digits differ: at most 4e-8
#[test]
fn oklab_of_another_library() {
    for (argb, want) in [
        (0xff_0000, [0.6279553639, 0.2248630684, 0.1258462773]),
        (0x00_ff00, [0.8664396175, -0.2338875809, 0.1794984452]),
        (0x00_00ff, [0.4520137182, -0.0324569752, -0.3115281657]),
        (0xff_ff00, [0.9679827268, -0.0713690829, 0.1985697176]),
        (0x00_ffff, [0.9053992360, -0.1494439435, -0.0393981922]),
        (0xff_00ff, [0.7016738591, 0.2745663057, -0.1691560845]),
        (0x12_3456, [0.3191684224, -0.0233873722, -0.0685761611]),
        (0xc0_8040, [0.6533536665, 0.0502492400, 0.1006849344]),
    ] {
        let lab = Oklab::from(Srgb8::from_argb(argb));
        for (got, want) in [lab.l, lab.a, lab.b].into_iter().zip(want) {
            assert!((got - want).abs() < 1e-7, "{argb:06x} {got} {want}");
        }
    }
}

// The same colours in f32, within the tolerance of SPEC.md
#[test]
fn f32_is_near_f64() {
    for i in 0..18 * 18 * 18_u32 {
        let [r, g, b] = [i % 18, i / 18 % 18, i / 324].map(|v| u8::try_from(v * 15).unwrap());
        let color = Srgb8 { r, g, b };
        let (near, want) = (single::Oklab::from(color), Oklab::from(color));
        for (a, b) in [(near.l, want.l), (near.a, want.a), (near.b, want.b)] {
            assert!((f64::from(a) - b).abs() < 1e-6, "{color:?} {a} {b}");
        }
    }
}

// The formulas of IEC 61966-2-1 on both sides of the two ends of the straight part
/// Properties: K3
#[test]
fn the_transfer_of_srgb() {
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} {b}");
    near(srgb_to_linear(0.0404), 0.0404 / 12.92);
    near(srgb_to_linear(0.0405), (0.0955_f64 / 1.055).powf(2.4));
    near(linear_to_srgb(0.0031), 0.0031 * 12.92);
    near(linear_to_srgb(0.0032), 1.055 * 0.0032_f64.powf(1.0 / 2.4) - 0.055);
    // The end itself is of the straight part, and the next number is not. The parts are about 2e-9 apart there in decoding,
    // and 3e-8 in encoding
    near(srgb_to_linear(0.04045), 0.04045 / 12.92);
    near(srgb_to_linear(0.04045_f64.next_up()), (0.09545_f64 / 1.055).powf(2.4));
    near(linear_to_srgb(0.0031308), 0.0031308 * 12.92);
    near(
        linear_to_srgb(0.0031308_f64.next_up()),
        1.055 * 0.0031308_f64.powf(1.0 / 2.4) - 0.055,
    );
}

/// Encoding ends at 0 and at 1.
#[test]
fn encoding_is_clamped() {
    for (outside, end) in [(-0.1, 0.0), (f64::NEG_INFINITY, 0.0), (1.1, 1.0), (f64::INFINITY, 1.0)] {
        assert!((linear_to_srgb(outside) - end).abs() < 1e-12, "{outside}");
    }
}

/// Exactly half way between two steps the higher one is taken. These lights are in the straight part, where the computed
/// value can be the half to the last bit.
#[test]
fn a_half_is_rounded_up() {
    for (v, step) in [
        (0.000_151_763_491_774_418_73, 0_u8),
        (0.000_758_817_458_872_093_7, 2),
        (0.001_365_871_425_969_768_6, 4),
    ] {
        assert_eq!((linear_to_srgb(v) * 255.0).to_bits(), (f64::from(step) + 0.5).to_bits());
        assert_eq!(LinearRgb { r: v, g: v, b: v }.to_srgb8().g, step + 1);
    }
}

/// Compares `m 2^-e` with the light of a step, by whole numbers alone. With `x = (200 step + 2805) / 53805` the light is
/// `x ^ 2.4`, so the comparison is that of the 5th power of the number with the 12th of `x`; in the straight part the light
/// is `5 step / 16473`.
fn compare_with_light(m: u64, e: u32, step: u8) -> Ordering {
    // The product of factors, as digits to the base 2^32, the lowest first
    let product = |factors: &[(u64, u32)]| {
        let mut digits = vec![1_u32];
        for &(factor, times) in factors {
            for _ in 0..times {
                let mut carry = 0_u128;
                for digit in &mut digits {
                    carry += u128::from(*digit) * u128::from(factor);
                    *digit = u32::try_from(carry & 0xffff_ffff).unwrap();
                    carry >>= 32;
                }
                while carry > 0 {
                    digits.push(u32::try_from(carry & 0xffff_ffff).unwrap());
                    carry >>= 32;
                }
            }
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        digits
    };
    let step = u64::from(step);
    let (left, right) = if step <= 10 {
        (product(&[(m, 1), (16473, 1)]), product(&[(5 * step, 1), (2, e)]))
    } else {
        let x = 200 * step + 2805;
        (product(&[(m, 5), (53805, 12)]), product(&[(x, 12), (2, 5 * e)]))
    };
    left.len()
        .cmp(&right.len())
        .then_with(|| left.iter().rev().cmp(right.iter().rev()))
}

/// Each number of the table in `src/srgb_steps.rs` is the nearest of its type to the light: the light lies between the
/// middles to the two numbers beside it. It is never just in the middle, so no tie is decided.
/// Properties: K3
#[test]
fn every_step_of_a_channel_is_decoded_to_the_nearest_number() {
    // m and e of a positive number m 2^-e, from its bits
    let double_parts = |v: f64| {
        (
            v.to_bits() % (1 << 52) + (1 << 52),
            1075 - u32::try_from(v.to_bits() >> 52).unwrap(),
        )
    };
    let single_parts = |v: f32| {
        (
            u64::from(v.to_bits() % (1 << 23) + (1 << 23)),
            150 - (v.to_bits() >> 23),
        )
    };
    for v in 0..=u8::MAX {
        let color = Srgb8 { r: v, g: 255 - v, b: v };
        let (double, float) = (LinearRgb::from(color), single::LinearRgb::from(color));
        assert_eq!(
            (double.r.to_bits(), float.r.to_bits()),
            (double.b.to_bits(), float.b.to_bits())
        );
        for (step, d, f) in [(color.r, double.r, float.r), (color.g, double.g, float.g)] {
            if step == 0 || step == 255 {
                assert_eq!((d, f), (f64::from(step / 255), f32::from(step / 255)));
                continue;
            }
            for (m, e) in [double_parts(d), single_parts(f)] {
                assert!(
                    !m.is_power_of_two(),
                    "the number below would be nearer than the one above"
                );
                assert_eq!(
                    compare_with_light(2 * m - 1, e + 1, step),
                    Ordering::Less,
                    "{step}: {m}"
                );
                assert_eq!(
                    compare_with_light(2 * m + 1, e + 1, step),
                    Ordering::Greater,
                    "{step}: {m}"
                );
            }
        }
    }
}

// Black on white is 21; the lightest greys on white with a contrast of 4.5 and of 3, which guides to WCAG name
/// Properties: K1, K5
#[test]
fn contrasts_of_wcag() {
    let on_white = |grey: u32| {
        LinearRgb::from(Srgb8::from_argb(grey))
            .luminance()
            .contrast_ratio(Luminance(1.0))
    };
    assert!((on_white(0x00_0000) - 21.0).abs() < 1e-12);
    assert!(on_white(0x76_7676) >= 4.5 && on_white(0x77_7777) < 4.5);
    assert!(on_white(0x94_9494) >= 3.0 && on_white(0x95_9595) < 3.0);
}

#[test]
fn distances_by_hand() {
    let [black, white] = [0, 255].map(|v| Oklab::from(Srgb8 { r: v, g: v, b: v }));
    assert!((black.distance(white) - 1.0).abs() < 1e-7);
    let [one, two] = [(0.5, 0.1, -0.2), (0.7, 0.4, 0.4)].map(|(l, a, b)| Oklab { l, a, b });
    assert!((one.distance(two) - 0.7).abs() < 1e-12); // 0.2, 0.3, 0.6
    assert_eq!(one.distance(two), two.distance(one));
}

#[test]
fn channels_keep_their_places() {
    let color = Srgb8::from_argb(0x0012_3456);
    assert_eq!(
        color,
        Srgb8 {
            r: 0x12,
            g: 0x34,
            b: 0x56
        }
    );
    assert_eq!(color.to_argb(), 0xff12_3456);
}

#[test]
fn hues_are_below_a_full_turn() {
    let hue = |a, b| Oklch::from(Oklab { l: 0.5, a, b }).h.0;
    for (a, b, want) in [
        (1.0, -1e-20, 0.0),
        (1.0, 1e-20, 0.0),
        (0.0, -1.0, 270.0),
        (0.0, 1.0, 90.0),
        (-1.0, 0.0, 180.0),
    ] {
        assert!((hue(a, b) - want).abs() < 1e-12, "{a} {b}");
    }
    assert!(
        single::Oklch::from(single::Oklab {
            l: 0.5,
            a: 1.0,
            b: -1e-9
        })
        .h
        .0 < 360.0
    );
}

// Turns, also negative ones, do not change the colour, and the angle is kept as it was given
#[test]
fn any_finite_hue_is_an_angle() {
    let at = |h| Oklch {
        l: 0.6,
        c: 0.4,
        h: Degrees(h),
    };
    for h in (0..360).step_by(15).map(f64::from) {
        for turned in [h - 720.0, h - 360.0, h + 360.0, h + 3600.0] {
            let (one, other) = (at(h), at(turned));
            assert!(Oklab::from(one).distance(Oklab::from(other)) < 1e-12, "{h} {turned}");
            assert_eq!(one.to_srgb8(), other.to_srgb8(), "{h} {turned}");
            assert_eq!(other.to_gamut().h, Degrees(turned));
        }
    }
    // The type compares numbers, not hues
    assert_ne!(Degrees(0.0), Degrees(360.0));
}

// The hue of a grey has no meaning, but it is a number, and it does not show
#[test]
fn greys_have_a_hue_without_meaning() {
    for v in 0..=255 {
        let color = Srgb8 { r: v, g: v, b: v };
        let grey = Oklch::from(color);
        assert!(grey.c < 1e-6 && (0.0..360.0).contains(&grey.h.0), "{grey:?}");
        for h in [0.0, 90.0, 264.0] {
            assert_eq!(Oklch { h: Degrees(h), ..grey }.to_srgb8(), color);
        }
        let grey = single::Oklch::from(color);
        assert!(grey.c < 1e-6 && (0.0..360.0).contains(&grey.h.0), "{grey:?}");
    }
    assert_eq!(Oklch::from(Oklab { l: 0.5, a: 0.0, b: 0.0 }).h, Degrees(0.0));
    // The colours next to a grey, one of which has the least chroma of all others, are far from that limit
    for v in 0..255 {
        for bits in 1..7 {
            let [r, g, b] = [1, 2, 4].map(|bit| v + u8::from(bits & bit != 0));
            let color = Srgb8 { r, g, b };
            assert!(
                Oklch::from(color).c > 1.05e-3 && single::Oklch::from(color).c > 1.05e-3,
                "{color:?}"
            );
        }
    }
}

// Without a hue: grey in the gamut, on the screen, and everywhere with a chroma of 0. A NaN in `a` or `b` shows in the
// chroma, and the hue is 0
#[test]
fn hues_that_are_not_finite() {
    for bad in NOT_FINITE {
        for c in [0.0, -0.0, 0.1] {
            let color = Oklch {
                l: 0.6,
                c,
                h: Degrees(bad),
            };
            let grey = Oklch {
                l: 0.6,
                c: 0.0,
                h: Degrees(0.0),
            };
            assert_eq!(color.to_gamut(), grey);
            assert_eq!(color.to_srgb8(), grey.to_srgb8());
            let (lab, rgb) = (Oklab::from(color), LinearRgb::from(color));
            if c == 0.0 {
                assert_eq!((lab, rgb), (grey.into(), grey.into()));
            } else {
                assert!(
                    lab.l == 0.6 && lab.a.is_nan() && lab.b.is_nan() && rgb.g.is_nan(),
                    "{lab:?}"
                );
            }
        }
    }
    for (a, b) in [(f64::NAN, 0.1), (0.1, f64::NAN)] {
        let color = Oklch::from(Oklab { l: 0.6, a, b });
        assert!(color.c.is_nan() && color.h == Degrees(0.0), "{color:?}");
    }
    let (a, b) = (f64::NAN, f64::INFINITY);
    assert_eq!(Oklch::from(Oklab { l: 0.6, a, b }).c, f64::INFINITY);
}

// Far outside the gamut a cone response is negative: the cube root keeps the sign, so the way there and back ends where
// it began
#[test]
fn oklab_outside_the_gamut() {
    let from = Oklab {
        l: 0.1,
        a: -0.4,
        b: -0.4,
    };
    let back = Oklab::from(LinearRgb::from(from));
    assert!(back.distance(from) < 1e-6, "{back:?}");
}

#[test]
fn the_gamut() {
    let grey = |v| LinearRgb { r: v, g: v, b: v };
    assert!(grey(0.0).is_in_gamut() && grey(1.0).is_in_gamut());
    assert!(LinearRgb::from(Oklab::from(grey(1.0))).is_in_gamut());
    for out in [-0.001, 1.001] {
        for rgb in [
            LinearRgb { r: out, ..grey(0.5) },
            LinearRgb { g: out, ..grey(0.5) },
            LinearRgb { b: out, ..grey(0.5) },
        ] {
            assert!(!rgb.is_in_gamut(), "{rgb:?}");
        }
    }

    // Too colourful: the lightness and the hue stay, and a little more chroma would be too much
    let from = Oklch {
        l: 0.6,
        c: 0.4,
        h: Degrees(150.0),
    };
    let to = from.to_gamut();
    assert_eq!((to.l, to.h), (from.l, from.h));
    assert!(LinearRgb::from(to).is_in_gamut());
    assert!(!LinearRgb::from(Oklch { c: to.c + 1e-6, ..to }).is_in_gamut());
    // Where the gamut is left and entered again, the chroma found need not be the largest one
    let twice = Oklch {
        l: 0.345,
        c: 0.4,
        h: Degrees(264.0),
    };
    assert!(twice.to_gamut().c < 0.21 && LinearRgb::from(Oklch { c: 0.2394, ..twice }).is_in_gamut());
    // Within the gamut nothing changes
    let shown = Oklch { c: 0.05, ..from };
    assert_eq!(shown.to_gamut(), shown);
}

fn histogram(colors: &[(f64, f64, f64)]) -> HueHistogram {
    let chromatic = ChromaticRange {
        min_chroma: 0.03,
        lightness: 0.15..=0.97,
    };
    let colors = colors.iter().map(|&(l, c, h)| Oklch { l, c, h: Degrees(h) });
    HueHistogram::new(colors, NonZeroU16::new(36).unwrap(), &chromatic)
}

fn main_hues(histogram: &HueHistogram, min_bins_apart: usize, bins_each_side: usize) -> Vec<MainHue> {
    histogram.main_hues(MainHueOptions {
        min_bins_apart,
        bins_each_side,
    })
}

fn bins(histogram: &HueHistogram, min_bins_apart: usize) -> Vec<usize> {
    main_hues(histogram, min_bins_apart, 1).iter().map(|h| h.bin).collect()
}

// Bins of 10 degrees. By hand: 5 and 35 are 3 bins apart, 355 and 5 are one apart around the circle
#[test]
fn hues_counted_by_hand() {
    let near = |hue: MainHue, mean_chroma: f64, share: f64| {
        assert!(
            (hue.mean_chroma - mean_chroma).abs() < 1e-12 && (hue.share - share).abs() < 1e-12,
            "{hue:?}"
        );
    };
    let picture = histogram(&[
        (0.5, 0.2, 5.0),
        (0.5, 0.1, 35.0),
        (0.5, 0.15, 355.0),
        (0.5, 0.12, 200.0),
        (0.5, 0.01, 90.0),
        (0.1, 0.2, 120.0),
    ]);
    // 355 is too near to 5; the grey one and the dark one do not count
    assert_eq!(bins(&picture, 3), [0, 20, 3]);
    assert_eq!(bins(&picture, 1), [0, 35, 20, 3]);
    assert_eq!(bins(&picture, 0), [0, 35, 20, 3]);
    assert_eq!(bins(&picture, 4), [0, 20]);
    let first = main_hues(&picture, 3, 1)[0];
    assert_eq!(first.hue, Degrees(5.0));
    near(first, 0.175, 2.0 / 6.0);
    near(main_hues(&picture, 3, 0)[0], 0.2, 1.0 / 6.0);
    // The whole circle, each bin once: the four colours that count
    near(main_hues(&picture, 3, 100)[0], 0.57 / 4.0, 4.0 / 6.0);
    // Two opposite hues: the bin on the far side counts once
    near(
        main_hues(&histogram(&[(0.5, 0.2, 5.0), (0.5, 0.1, 185.0)]), 1, 100)[0],
        0.15,
        1.0,
    );
    // The limits count; equal sums come in the order of the hue
    assert_eq!(bins(&histogram(&[(0.15, 0.03, 100.0), (0.97, 0.03, 40.0)]), 1), [4, 10]);
    // Angles outside 0 to 360 are the same hues
    assert_eq!(
        bins(
            &histogram(&[(0.5, 0.1, -30.0), (0.5, 0.05, 365.0), (0.5, 0.01, 90.0)]),
            1
        ),
        [33, 0]
    );
    // Just below 0, the remainder of the division by 360 rounds up to 360: still the first bin
    assert_eq!(bins(&histogram(&[(0.5, 0.1, -1e-20)]), 1), [0]);
    assert!(bins(&histogram(&[]), 3).is_empty());
}

const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

#[test]
fn colors_that_are_not_finite() {
    let pack = |l, c, h| Oklch { l, c, h: Degrees(h) }.to_srgb8().to_argb();
    let grey = pack(0.6, 0.0, 0.0);
    let pack32 = |l, c, h| {
        single::Oklch {
            l,
            c,
            h: single::Degrees(h),
        }
        .to_srgb8()
        .to_argb()
    };
    for bad in NOT_FINITE {
        assert_eq!(pack(bad, 0.1, 30.0), 0xff00_0000);
        assert_eq!(pack(0.6, bad, 30.0), grey);
        assert_eq!(pack(0.6, 0.1, bad), grey);
    }
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(pack32(bad, 0.1, 30.0), 0xff00_0000);
        assert_eq!(pack32(0.6, bad, 30.0), grey);
        assert_eq!(pack32(0.6, 0.1, bad), grey);
    }
    // A linear colour is clamped component by component, and a NaN is 0
    let rgb = LinearRgb {
        r: f64::NAN,
        g: f64::INFINITY,
        b: f64::NEG_INFINITY,
    };
    assert_eq!(rgb.to_srgb8(), Srgb8 { r: 0, g: 255, b: 0 });
    for bad in NOT_FINITE {
        assert!(!LinearRgb { r: 0.5, g: bad, b: 0.5 }.is_in_gamut());
    }
}

// The ends of the lightness, as the documentation gives them
#[test]
fn lightness_outside_0_to_1() {
    let grey = |l| {
        Oklch {
            l,
            c: 0.0,
            h: Degrees(0.0),
        }
        .to_srgb8()
        .to_argb()
    };
    assert_eq!(
        [-1e103, -0.05, 1.05, 1e102, 1e103].map(grey),
        [0xff00_0000, 0xff00_0000, !0, !0, 0xff00_0000]
    );
    let grey = |l| {
        single::Oklch {
            l,
            c: 0.0,
            h: single::Degrees(0.0),
        }
        .to_srgb8()
        .to_argb()
    };
    assert_eq!([1e12, 1e13].map(grey), [!0, 0xff00_0000]);
    // A little below 0 some chroma is still within the slack of the gamut
    for h in 0..360 {
        let to = |l| {
            Oklch {
                l,
                c: 0.4,
                h: Degrees(h.into()),
            }
            .to_gamut()
        };
        assert!(to(-0.04).c > 0.0 && to(-0.047).c == 0.0 && to(1.001).c == 0.0, "{h}");
        let Srgb8 { r, g, b } = to(-0.04).to_srgb8();
        assert!(r.max(g).max(b) <= 3, "{h}");
    }
}

#[test]
fn numbers_that_are_nan() {
    assert!(srgb_to_linear(f64::NAN).is_nan() && linear_to_srgb(f64::NAN).is_nan());
    let grey = Oklab { l: 0.5, a: 0.0, b: 0.0 };
    assert!(Oklab { l: f64::NAN, ..grey }.distance(grey).is_nan());
    // An unknown luminance never passes for a readable contrast
    let [nan, white] = [Luminance(f64::NAN), Luminance(1.0)];
    assert_eq!(nan.contrast_ratio(white), 1.0);
    assert_eq!(white.contrast_ratio(nan), 1.0);
    assert!(nan.contrast_ratio(nan).is_nan());
}

#[test]
fn hues_of_colors_that_are_not_finite() {
    let good = (0.5, 0.05, 5.0);
    for bad in NOT_FINITE {
        for color in [(bad, 0.2, 100.0), (0.5, 0.2, bad)] {
            let main = main_hues(&histogram(&[good, color]), 1, 0);
            assert_eq!(
                main.iter().map(|h| (h.bin, h.share)).collect::<Vec<_>>(),
                [(0, 0.5)],
                "{color:?}"
            );
        }
    }
    assert_eq!(
        bins(
            &histogram(&[good, (0.5, f64::NAN, 100.0), (0.5, f64::NEG_INFINITY, 100.0)]),
            1
        ),
        [0]
    );
    // An infinite chroma is the most colourful one
    let main = main_hues(&histogram(&[good, (0.5, f64::INFINITY, 105.0)]), 1, 0);
    assert_eq!((main[0].bin, main[0].mean_chroma, main[1].bin), (10, f64::INFINITY, 0));
}

// The digits of the matrices of `OKLab` as Björn Ottosson published them (2020, THIRD_PARTY_NOTICES.md), written here a
// second time. One more or less in the last digit of any of them moves a value by more than 1e-11, and the rounding is below
// 1e-14.
#[test]
fn the_digits_of_the_matrices() {
    let near = |got: [f64; 3], want: [f64; 3]| {
        assert!((0..3).all(|i| (got[i] - want[i]).abs() < 1e-12), "{got:?} {want:?}");
    };
    let rgb_to_lms = [
        [0.4122214708, 0.5363325363, 0.0514459929],
        [0.2119034982, 0.6806995451, 0.1073969566],
        [0.0883024619, 0.2817188376, 0.6299787005],
    ];
    let lms_to_lab = [
        [0.2104542553, 0.7936177850, -0.0040720468],
        [1.9779984951, -2.4285922050, 0.4505937099],
        [0.0259040371, 0.7827717662, -0.8086757660],
    ];
    let lab_to_lms = [
        [1.0, 0.3963377774, 0.2158037573],
        [1.0, -0.1055613458, -0.0638541728],
        [1.0, -0.0894841775, -1.2914855480],
    ];
    let lms_to_rgb = [
        [4.0767416621, -3.3077115913, 0.2309699292],
        [-1.2684380046, 2.6097574011, -0.3413193965],
        [-0.0041960863, -0.7034186147, 1.7076147010],
    ];
    for [r, g, b] in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        let lab = Oklab::from(LinearRgb { r, g, b });
        let want = mul(lms_to_lab, mul(rgb_to_lms, [r, g, b]).map(f64::cbrt));
        near([lab.l, lab.a, lab.b], want);
    }
    for [l, a, b] in [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 1.0]] {
        let rgb = LinearRgb::from(Oklab { l, a, b });
        let want = mul(lms_to_rgb, mul(lab_to_lms, [l, a, b]).map(|v| v.powi(3)));
        near([rgb.r, rgb.g, rgb.b], want);
    }
}

// A caller may rely on the bits of the luminance: red and green are added first. With the other order these inputs give
// another last bit
/// Properties: K4
#[test]
fn the_order_of_the_sum_of_the_luminance() {
    let [r, g, b] = [0.1_f32, 0.3, 0.2];
    let (red, green, blue) = (0.2126 * r, 0.7152 * g, 0.0722 * b);
    assert_ne!(red + green + blue, red + (green + blue));
    assert_eq!(single::LinearRgb { r, g, b }.luminance().0, red + green + blue);
}
