#![expect(clippy::float_cmp, reason = "exact results")]
use kasane::{
    Srgb8,
    f64::{LinearRgb, Luminance},
    wcag22::{self, LuminanceRange},
};
use proptest::prelude::*;

fn color(near: Option<Srgb8>) -> impl Strategy<Value = Srgb8> {
    (any::<[u8; 3]>(), any::<bool>()).prop_map(move |([r, g, b], dark)| match near {
        Some(c) => Srgb8 {
            r: c.r.saturating_add(r % 3),
            g: c.g.saturating_add(g % 3),
            b: c.b.saturating_sub(b % 3),
        },
        None if dark => Srgb8 {
            r: r % 24,
            g: g % 24,
            b: b % 24,
        },
        None => Srgb8 { r, g, b },
    })
}
fn ends() -> impl Strategy<Value = (Srgb8, Srgb8)> {
    prop_oneof![3 => (color(None), color(None)), 1 => color(None).prop_flat_map(|a| (Just(a), color(Some(a))))]
}
/// Every colour of the gradient, rounded to 8 bits: at the first end, and after each place where a channel is half way
/// between two steps. Just at such a place either step is the nearest, so with several channels there, all combinations.
fn drawn(a: Srgb8, b: Srgb8) -> Vec<Srgb8> {
    let ends = [(a.r, b.r), (a.g, b.g), (a.b, b.b)].map(|(a, b)| (i32::from(a), i32::from(b)));
    let distance = ends.map(|(a, b)| (b - a).abs());
    // The n-th change of a channel is at (2 n - 1) / (2 distance): a whole number of this unit
    let unit: i64 = distance.iter().map(|&d| i64::from(d.max(1))).product();
    let at = |i: usize, n: i32| i64::from(2 * n - 1) * unit / i64::from(distance[i].max(1));
    let mut places: Vec<i64> = (0..3).flat_map(|i| (1..=distance[i]).map(move |n| at(i, n))).collect();
    places.sort_unstable();
    places.dedup();
    let mut pixels = vec![a];
    // How many changes each channel has behind it
    let mut passed = [0; 3];
    for place in places {
        let here = [0, 1, 2].map(|i| i32::from(passed[i] < distance[i] && at(i, passed[i] + 1) == place));
        for choice in 0..8 {
            let v = [0, 1, 2].map(|i| {
                let (from, to) = ends[i];
                let changes = passed[i] + here[i] * (choice >> i & 1);
                u8::try_from(from + (to - from).signum() * changes).unwrap()
            });
            pixels.push(Srgb8 {
                r: v[0],
                g: v[1],
                b: v[2],
            });
        }
        passed = [0, 1, 2].map(|i| passed[i] + here[i]);
    }
    assert_eq!(pixels.last(), Some(&b));
    pixels
}

/// The largest error of an end of the range. It is the rounding of `f64`: at most 5.6e-16 was found, in 120 million gradients.
/// `darkest` in `formal/KasaneFormal/Gradient.lean` proves 3e-7 for exact numbers, which counts the step of the curve at 0.04045
/// once for every step of the search.
const RANGE_ERROR: f64 = 1e-15;

fn contains(bound: LuminanceRange, real: LuminanceRange) -> bool {
    bound.darkest().0 <= real.darkest().0 + RANGE_ERROR && bound.lightest().0 >= real.lightest().0 - RANGE_ERROR
}

/// Three channels are half way between two steps just at the darkest place, so the pixel is as dark as the bound, and in `f64`
/// even darker in the last digit.
#[test]
fn the_range_contains_a_pixel_where_every_channel_is_rounded_down() {
    for (a, b, middle) in [
        (0xb9_e1e5, 0xd8_deac, 0xc8_dfc8),
        (0x04_4bfd, 0x2b_6e3e, 0x17_5c9d),
        (0x48_9e91, 0xb1_8776, 0x7c_9283),
    ] {
        let [a, b, middle] = [a, b, middle].map(Srgb8::from_argb);
        let pixels = drawn(a, b);
        assert!(pixels.contains(&middle));
        let (bound, real) = (
            LuminanceRange::of_srgb_gradient(a, b),
            LuminanceRange::of_colors(pixels).unwrap(),
        );
        assert_eq!(real.darkest(), LinearRgb::from(middle).luminance());
        assert!(
            contains(bound, real) && real.darkest().0 - bound.darkest().0 < 1e-9,
            "{bound:?} {real:?}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]
    #[test]
    fn the_range_contains_the_drawn_gradient((a, b) in ends(), front in any::<u32>()) {
        let bound = LuminanceRange::of_srgb_gradient(a, b);
        let real = LuminanceRange::of_colors(drawn(a, b)).unwrap();
        prop_assert!(contains(bound, real), "{bound:?} {real:?}");
        // Not far off either: a step of the screen
        prop_assert!(real.darkest().0 - bound.darkest().0 < 0.01 && bound.lightest().0 - real.lightest().0 < 0.01, "{bound:?} {real:?}");
        let front = LinearRgb::from(Srgb8::from_argb(front)).luminance();
        prop_assert!(bound.worst_contrast(front) <= real.worst_contrast(front) + 1e-12);
        let least = drawn(a, b).into_iter().map(|c| LinearRgb::from(c).luminance().contrast_ratio(front)).fold(f64::MAX, f64::min);
        // Exactly, although the numbers are rounded: `worst_le` in `formal/KasaneFormal/Contrast.lean`
        prop_assert!(real.worst_contrast(front) <= least);
    }
}

/// Values from the standard and by hand, not from this code.
#[test]
fn worst_contrasts_by_hand() {
    let [black, grey, white, red, green] = [0, 0x77_7777, 0xff_ffff, 0xff_0000, 0x00_ff00].map(Srgb8::from_argb);
    let light = |c| LinearRgb::from(c).luminance();
    let near = |got: f64, want: f64| assert!((got - want).abs() < 0.005, "{got} {want}");
    let pair = LuminanceRange::of_colors([white, grey]).unwrap();
    // White on #777777 has 4.48, black on white 21, so black on #777777 has 21 / 4.48
    near(pair.worst_contrast(light(black)), 21.0 / 4.478);
    near(pair.worst_contrast(light(white)), 1.0);
    // At the darkest place of red to green, the luminance is 0.148 before the rounding: (0.148 + 0.05) / 0.05 = 3.96.
    // Red itself has (0.2126 + 0.05) / 0.05 = 5.25
    let worst = LuminanceRange::of_srgb_gradient(red, green).worst_contrast(light(black));
    assert!((3.9..3.97).contains(&worst), "{worst}");
    let limits = [
        wcag22::TEXT_AA,
        wcag22::LARGE_TEXT_AA,
        wcag22::TEXT_AAA,
        wcag22::LARGE_TEXT_AAA,
        wcag22::NON_TEXT_AA,
    ];
    assert_eq!(limits, [4.5, 3.0, 7.0, 4.5, 3.0]);
}

#[test]
fn ends_and_known_values() {
    let [red, green] = [0xff_0000, 0x00_ff00].map(Srgb8::from_argb);
    let range = LuminanceRange::of_srgb_gradient(red, green);
    assert!(
        range.darkest().0 < 0.2126 * 0.8,
        "darker than red in the middle: {range:?}"
    );
    assert_eq!(
        LuminanceRange::of_srgb_gradient(red, red),
        LuminanceRange::of_colors([red]).unwrap()
    );
    assert_eq!(LuminanceRange::of_colors([]), None);
    assert_eq!(range.worst_contrast(Luminance(0.3)), 1.0);
    assert_eq!(range.worst_contrast(Luminance(f64::NAN)), 1.0);
    let [white, black] = [0xff_ffff, 0].map(Srgb8::from_argb);
    assert_eq!(white.over_encoded(0.5, black), Srgb8 { r: 128, g: 128, b: 128 });
    assert_eq!(
        (white.over_encoded(f64::NAN, red), white.over_encoded(7.0, red)),
        (red, white)
    );
}
