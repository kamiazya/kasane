#![expect(clippy::float_cmp, reason = "exact results")]
use kasane::{
    Srgb8,
    f64::{LinearRgb, Luminance},
    wcag22::{self, LuminanceRange},
};
use proptest::prelude::*;
use std::{
    sync::atomic::{AtomicI32, Ordering},
    thread,
};

mod limits;
use limits::limit;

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

/// Whether `bound` contains `real`, up to `error` at each end. The error is the rounding of `f64`: at most 6.7e-16 was found, by
/// `the_most_a_pixel_is_outside`. `darkest` in `formal/KasaneFormal/Gradient.lean` proves 3e-7 for exact numbers, which counts
/// the step of the curve at 0.04045 twice for every step of the search.
fn contains(bound: LuminanceRange, real: LuminanceRange, error: f64) -> bool {
    bound.darkest().0 <= real.darkest().0 + error && bound.lightest().0 >= real.lightest().0 - error
}

/// Three channels are half way between two steps just at the darkest place, so the pixel is as dark as the bound, and in `f64`
/// even darker in the last digit.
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
            contains(bound, real, limit("gradient")) && real.darkest().0 - bound.darkest().0 < 1e-9,
            "{bound:?} {real:?}"
        );
    }
}

/// Tries every gradient that can have a pixel outside the range at its dark end, and prints the furthest.
///
/// Such a pixel has all three channels rounded down by half a step at one place: where a channel is not half way between
/// two steps, it is by 1 / 510 of a step at least, and the pixel lighter than the bound by 4e-8, or just as light where the
/// ends limit the range. That place is also the darkest one, or lighter by no more than the rounding of `f64`. The
/// luminance falls from a place by about `slope² / (2 bend)`, so the places where that is at most 1e-14 are tried. Near the
/// step of the curve at 0.04045 this is less exact: there it is 1e-9. The step itself is too small to mislead the search by
/// more than that.
///
/// Not tried are the places where all three channels are on the straight part of the curve, without a bend, and the light
/// end, where a curve sags between the ends by much more than it is rounded.
///
/// This is an argument and a measurement, not a proof. In Lean the search is proved to end within 3e-7 of the darkest place.
///
/// `cargo test --release -p kasane --test wcag22 -- --ignored --nocapture outside` (10 minutes with 4 processors)
#[test]
#[ignore = "takes long, and is a measurement: the tests above check the limit"]
fn the_most_a_pixel_is_outside() {
    const WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];
    // The slope and the bend of the curve at each step, times the weight of the channel
    let table = |straight: f64, scale: f64, power: f64| {
        let at = move |x: f64| {
            if x <= 0.04045 {
                straight
            } else {
                scale * ((x + 0.055) / 1.055).powf(power)
            }
        };
        WEIGHTS.map(|w| (0..256).map(|v| w * at(f64::from(v) / 255.0)).collect::<Vec<_>>())
    };
    let slope = table(1.0 / 12.92, 2.4 / 1.055, 1.4);
    let bend = table(0.0, 3.36 / 1.055 / 1.055, 0.4);
    // The line through the place, half a step above the pixel, goes on by whole steps of `q` / 2: odd numbers without a common
    // factor. The end after `n` of them, an odd number
    let end = |pixel: [i32; 3], q: [i32; 3], n: i32| {
        let [r, g, b] = [0, 1, 2].map(|i| u8::try_from(pixel[i] + (q[i] * n + 1) / 2).ok());
        Some(Srgb8 { r: r?, g: g?, b: b? })
    };
    let fits = |v: i32, q: i32| [q, -q].iter().all(|q| (0..256).contains(&(v + (q + 1) / 2)));
    let odd = || (-255..256).step_by(2);
    let from_red = |r: i32| {
        let (mut tried, mut outside, mut worst) = (0_u64, 0_u64, (0.0, None));
        for (g, b) in (0..256).flat_map(|g| (0..256).map(move |b| (g, b))) {
            let pixel = [r, g, b];
            let at = [0, 1, 2].map(|i| usize::try_from(pixel[i]).unwrap());
            let [down, curved] = [&slope, &bend].map(|t| [0, 1, 2].map(|i| t[i][at[i]]));
            let real = Srgb8::from_argb((r << 16 | g << 8 | b).cast_unsigned());
            let real = LinearRgb::from(real).luminance().0;
            let most = if pixel.iter().any(|&v| v <= 11) { 1e-9 } else { 1e-14 };
            for (x, y) in odd().filter(|&x| fits(r, x)).flat_map(|x| odd().map(move |y| (x, y))) {
                // The other direction is the same line
                if y < 0 || !fits(g, y) {
                    continue;
                }
                let flat = -(down[0] * f64::from(x) + down[1] * f64::from(y)) / down[2];
                if flat.abs() > 258.0 {
                    continue;
                }
                #[expect(clippy::cast_possible_truncation, reason = "at most 258")]
                let z = 2 * ((flat - 1.0) / 2.0).round() as i32 + 1;
                for q in [z - 2, z, z + 2].map(|z| [x, y, z]) {
                    let sum = |by: [f64; 3], p: i32| {
                        (0..3)
                            .map(|i| by[i] * f64::from(q[i].pow(p.cast_unsigned())))
                            .sum::<f64>()
                    };
                    if sum(down, 1).powi(2) >= 2.0 * most * sum(curved, 2)
                        || !fits(b, q[2])
                        || common(common(x, y), q[2]) != 1
                    {
                        continue;
                    }
                    let ends = |sign: i32| (1..).step_by(2).map_while(move |n| end(pixel, q, sign * n));
                    for (from, to) in ends(-1).flat_map(|from| ends(1).map(move |to| (from, to))) {
                        for (from, to) in [(from, to), (to, from)] {
                            let by = LuminanceRange::of_srgb_gradient(from, to).darkest().0 - real;
                            tried += 1;
                            outside += u64::from(by > 0.0);
                            if by > worst.0 {
                                worst = (by, Some((from, to)));
                            }
                        }
                    }
                }
            }
        }
        (tried, outside, worst)
    };
    let next = AtomicI32::new(0);
    let work = || {
        std::iter::from_fn(|| Some(next.fetch_add(1, Ordering::Relaxed)).filter(|&r| r < 256))
            .map(from_red)
            .collect::<Vec<_>>()
    };
    let found: Vec<_> = thread::scope(|s| {
        let threads: Vec<_> = (0..thread::available_parallelism().map_or(1, usize::from))
            .map(|_| s.spawn(work))
            .collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let (tried, outside) = found.iter().fold((0, 0), |(t, o), f| (t + f.0, o + f.1));
    let worst = found.iter().map(|f| f.2).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    println!("{tried} gradients, {outside} with a pixel outside, at most {worst:?}");
    assert!(outside > 0 && worst.0 <= limit("gradient"));
}
fn common(a: i32, b: i32) -> i32 {
    if b == 0 { a.abs() } else { common(b, a % b) }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]
    #[test]
    fn the_range_contains_the_drawn_gradient((a, b) in ends(), front in any::<u32>()) {
        let bound = LuminanceRange::of_srgb_gradient(a, b);
        let real = LuminanceRange::of_colors(drawn(a, b)).unwrap();
        prop_assert!(contains(bound, real, limit("gradient")), "{bound:?} {real:?}");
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
