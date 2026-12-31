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

/// The largest error of an end of the range. It is the rounding of `f64`: at most 5.6e-16 was found, for the first gradient below.
/// `darkest` in `formal/KasaneFormal/Gradient.lean` proves 3e-7 for exact numbers, which counts the step of the curve at 0.04045
/// twice for every step of the search.
const RANGE_ERROR: f64 = 1e-15;

fn contains(bound: LuminanceRange, real: LuminanceRange) -> bool {
    bound.darkest().0 <= real.darkest().0 + RANGE_ERROR && bound.lightest().0 >= real.lightest().0 - RANGE_ERROR
}

/// Three channels are half way between two steps just at the darkest place, so the pixel is as dark as the bound, and in `f64`
/// even darker in the last digit.
/// Properties: K6
#[test]
fn the_range_contains_a_pixel_where_every_channel_is_rounded_down() {
    for (a, b, middle) in [
        (0xd5_c3e7, 0xd0_c4ec, 0xd2_c3e9),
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
        println!("{a:?} to {b:?}: {:e}", bound.darkest().0 - real.darkest().0);
        assert!(
            contains(bound, real) && real.darkest().0 - bound.darkest().0 < 1e-9,
            "{bound:?} {real:?}"
        );
    }
}

/// Looks for the pixel furthest outside the range, among gradients made as the ones above: around a pixel, the odd distances
/// of the three channels for which the luminance changes least at its place.
/// `cargo test --release -p kasane --test wcag22 -- --ignored --nocapture outside`
#[test]
#[ignore = "takes long, and is a measurement: the tests above check the limit"]
fn the_most_a_pixel_is_outside() {
    let color = |v: [i32; 3]| {
        let [r, g, b] = v.map(|v| u8::try_from(v).unwrap());
        Srgb8 { r, g, b }
    };
    let slope = |v: i32| {
        let x = f64::from(v) / 255.0;
        if x <= 0.04045 {
            1.0 / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(1.4) * 2.4 / 1.055
        }
    };
    let (mut tried, mut outside, mut worst) = (0, 0, (0.0, color([0; 3]), color([0; 3])));
    for i in (0..1 << 24).step_by(11) {
        let middle = [i >> 16, i >> 8 & 255, i & 255];
        let by = [
            0.2126 * slope(middle[0]),
            0.7152 * slope(middle[1]),
            0.0722 * slope(middle[2]),
        ];
        let mut best = (1e-4, [0; 3]);
        for r in (1..128).step_by(2) {
            for g in (-63..64).step_by(2) {
                let flat = -(by[0] * f64::from(r) + by[1] * f64::from(g)) / by[2];
                if flat.abs() > 255.0 {
                    continue;
                }
                #[expect(clippy::cast_possible_truncation, reason = "at most 255")]
                let b = 2 * ((flat - 1.0) / 2.0).round() as i32 + 1;
                let change = (by[2] * (f64::from(b) - flat)).abs();
                let from = |k: usize, d: i32| middle[k] - (d - 1) / 2;
                let inside = |k: usize, d: i32| (0..256).contains(&from(k, d)) && (0..256).contains(&(from(k, d) + d));
                if change < best.0 && inside(0, r) && inside(1, g) && inside(2, b) {
                    best = (change, [r, g, b]);
                }
            }
        }
        if best.1 == [0; 3] {
            continue;
        }
        let a = [0, 1, 2].map(|k| middle[k] - (best.1[k] - 1) / 2);
        let (a, b) = (color(a), color([0, 1, 2].map(|k| a[k] + best.1[k])));
        let bound = LuminanceRange::of_srgb_gradient(a, b);
        let real = LuminanceRange::of_colors(drawn(a, b)).unwrap();
        let by = (bound.darkest().0 - real.darkest().0).max(real.lightest().0 - bound.lightest().0);
        tried += 1;
        outside += usize::from(by > 0.0);
        if by > worst.0 {
            worst = (by, a, b);
        }
    }
    println!("{tried} gradients, {outside} with a pixel outside, at most {worst:?}");
    assert!(outside > 0 && worst.0 <= RANGE_ERROR);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]
    /// Properties: K2, K6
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
/// Properties: K2, K6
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

/// Properties: K2, K6
#[test]
fn ends_and_known_values() {
    let [red, green] = [0xff_0000, 0x00_ff00].map(Srgb8::from_argb);
    let range = LuminanceRange::of_srgb_gradient(red, green);
    assert!(
        range.darkest().0 < 0.2126 * 0.8,
        "darker than red in the middle: {range:?}"
    );
    for c in (0..1 << 24).step_by(9973).map(Srgb8::from_argb) {
        let one = LuminanceRange::of_colors([c]).unwrap();
        assert_eq!(
            LuminanceRange::of_srgb_gradient(c, c),
            one,
            "between a colour and itself, to the last bit"
        );
    }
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
