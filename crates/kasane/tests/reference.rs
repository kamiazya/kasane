//! The contrast of WCAG against a model whose answers are proved: `formal/` at the root of the repository. It wrote
//! `test-vectors/reference.txt`, with integers and without this code. Needs no Lean.

use kasane::{
    Srgb8, f32 as single,
    f64::{LinearRgb, Luminance, srgb_to_linear},
    wcag22::{LARGE_TEXT_AA, TEXT_AA, TEXT_AAA},
};
use proptest::prelude::*;
use std::collections::HashSet;

mod limits;
use limits::limit;

const REFERENCE: &str = include_str!("../../../test-vectors/reference.txt");
const LIMITS: [f64; 3] = [LARGE_TEXT_AA, TEXT_AA, TEXT_AAA];

fn records(kind: &str, count: usize) -> Vec<Vec<&'static str>> {
    let rows = REFERENCE.lines().map(|line| line.split(' ').collect::<Vec<_>>());
    let rows: Vec<_> = rows.filter(|row| row[0] == kind).map(|row| row[1..].to_vec()).collect();
    assert_eq!(rows.len(), count, "{kind}");
    rows
}

fn color(text: &str) -> Srgb8 {
    Srgb8::from_argb(u32::from_str_radix(text, 16).unwrap())
}

fn light(c: Srgb8) -> f64 {
    LinearRgb::from(c).luminance().0
}

/// `low_bounds` in `formal/KasaneFormal/Srgb.lean`: the light lies between the number of the file and the next one of 30
/// decimals. The function is near to it. The table in `src/srgb_steps.rs` has the nearest number of its type: both ends are
/// rounded to it, a tie to the even one, and so is all that lies between them.
///
/// The largest difference of the function was 4.5e-16 on x86-64 Linux (step 244), about four roundings, since the power makes
/// the error of its argument 2.4 times as large. The value of the file is rounded to `f64` too, so the light itself is off by
/// at most 5.6e-16.
#[test]
fn the_light_of_each_step() {
    for (step, row) in records("light", 256).iter().enumerate() {
        assert_eq!(row[0], step.to_string());
        let want: f64 = row[1].parse().unwrap();
        let step = u8::try_from(step).unwrap();
        let got = srgb_to_linear(f64::from(step) / 255.0);
        assert!((got - want).abs() <= limit("curve-f64"), "{step}: {got} {want}");
        let next = row[1].replace('.', "").parse::<u128>().unwrap() + 1;
        // The light of 0 and of 255 is just 0 and 1
        let ends = [row[1].to_owned(), format!("{next}e-30")];
        for end in &ends[..if step % 255 == 0 { 1 } else { 2 }] {
            assert_eq!(
                LinearRgb::from(grey(step)).g.to_bits(),
                end.parse::<f64>().unwrap().to_bits(),
                "{step}"
            );
            assert_eq!(
                single::LinearRgb::from(grey(step)).g.to_bits(),
                end.parse::<f32>().unwrap().to_bits(),
                "{step}"
            );
        }
    }
}

fn grey(v: u8) -> Srgb8 {
    Srgb8 { r: v, g: v, b: v }
}

/// The light of each step in `f32`, and the way back in both. The largest difference of the function in `f32` was 1.9e-7 on
/// x86-64 Linux.
#[test]
fn each_step_and_back() {
    for (step, row) in (0..=u8::MAX).zip(records("light", 256)) {
        let want: f64 = row[1].parse().unwrap();
        let (light, single) = (LinearRgb::from(grey(step)), single::LinearRgb::from(grey(step)));
        for got in [single.g, single::srgb_to_linear(f32::from(step) / 255.0)] {
            assert!(
                (f64::from(got) - want).abs() < limit("curve-f32"),
                "{step}: {got} {want}"
            );
        }
        assert_eq!([light.to_srgb8(), single.to_srgb8()], [grey(step); 2]);
    }
}

/// The answer changes half way between two steps. The light there comes from the other formula, so an error in one of the
/// two shows.
#[test]
fn the_nearest_step() {
    let light = |step: f64| {
        let v = srgb_to_linear(step / 255.0);
        LinearRgb { r: v, g: v, b: v }
    };
    for step in 0..u8::MAX {
        let half = f64::from(step) + 0.5;
        for (side, want) in [(-1.0, grey(step)), (1.0, grey(step + 1))] {
            assert_eq!(light(half + side * 1e-6).to_srgb8(), want, "{half}");
            #[expect(clippy::cast_possible_truncation, reason = "the nearest f32 is meant")]
            let v = light(half + side * 1e-3).g as f32;
            assert_eq!(single::LinearRgb { r: v, g: v, b: v }.to_srgb8(), want, "{half} in f32");
        }
    }
}

/// `verdict_of_colors` in `formal/KasaneFormal/Srgb.lean`. Most of the pairs are the nearest to a limit that exist.
#[test]
fn whether_a_pair_reaches_a_limit() {
    for row in records("contrast", 189) {
        let [a, b] = [row[0], row[1]].map(|c| LinearRgb::from(color(c)).luminance());
        for (limit, want) in LIMITS.iter().zip(&row[2..]) {
            assert_eq!(a.contrast_ratio(b) >= *limit, *want == "1", "{limit} {row:?}");
            assert_eq!(b.contrast_ratio(a) >= *limit, *want == "1", "{limit} {row:?}");
        }
    }
}

/// Whether two colours reach a limit is right in `f64` for all pairs of the colours of the screen, and each luminance is
/// within 1e-15. The model decides every pair: it bounds the luminances with integers (`low_bounds` and `luminance_bounds`
/// in `formal/KasaneFormal/Srgb.lean`), and answers as `verdict` does. The same integers are worked out here.
///
/// Not every pair is tried in `f64`. For a darker colour, the lighter ones that reach the limit are those from some place on
/// in the order of the luminance. A ratio of rounded numbers never falls when the lighter one rises, as IEEE 754 rounds. So
/// the lowest of them answers for all of them, and the highest of the others for the others.
///
/// A pair that does not reach a limit does not reach it either when one of its luminances is off by the most that
/// `tests/wcag22.rs` allows a pixel to be outside `LuminanceRange::of_srgb_gradient`. So if the worst contrast of a colour of
/// the screen on that range reaches a limit, the contrast with each such pixel does.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow without optimization")]
fn every_pair_of_colours() {
    // The light of each step in units of 1e-30, rounded down. The luminance is `low` to `low + WIDTH`, in units of 1e-34
    const WIDTH: u128 = 10_000;
    const FLARE: u128 = 500 * 10_u128.pow(30);
    let outside = limit("gradient");
    let steps: Vec<u128> = records("light", 256)
        .iter()
        .map(|row| {
            let (whole, decimals) = row[1].split_once('.').unwrap();
            assert_eq!(decimals.len(), 30);
            format!("{whole}{decimals}").parse().unwrap()
        })
        .collect();
    let low = |c: u32| {
        let [_, r, g, b] = c.to_be_bytes().map(|v| steps[usize::from(v)]);
        2126 * r + 7152 * g + 722 * b
    };
    let mut colours: Vec<u32> = (0..1 << 24).collect();
    colours.sort_unstable_by_key(|&c| low(c));
    let luminance_limit = limit("luminance-f64");
    let lights: Vec<f64> = colours.iter().map(|&c| light(Srgb8::from_argb(c))).collect();
    for (&c, l) in colours.iter().zip(&lights) {
        #[expect(clippy::cast_precision_loss, reason = "the nearest f64 is meant")]
        let want = low(c) as f64 / 1e34;
        assert!((l - want).abs() < luminance_limit, "{c:06x}: {l} {want}");
    }
    let mut lowest_from = lights.clone();
    for i in (1..lights.len()).rev() {
        lowest_from[i - 1] = lowest_from[i - 1].min(lowest_from[i]);
    }

    for (limit, tenths) in LIMITS.into_iter().zip([30, 45, 70]) {
        let reaches = |light: u128, dark: u128| 10 * (light + FLARE) >= tenths * (dark + FLARE);
        // `highest` is that of the colours before `from`
        let (mut from, mut highest) = (0, 0.0_f64);
        for (&dark, &l) in colours.iter().zip(&lights) {
            while from < colours.len() && !reaches(low(colours[from]), low(dark) + WIDTH) {
                highest = highest.max(lights[from]);
                from += 1;
            }
            assert!(
                !reaches(low(colours[from - 1]) + WIDTH, low(dark)),
                "{limit}: the model cannot tell"
            );
            for (up, down) in [(outside, 0.0), (0.0, outside)] {
                let ratio = Luminance(highest + up).contrast_ratio(Luminance(l - down));
                assert!(ratio < limit, "{limit}: {dark:06x}");
            }
            if let Some(&lowest) = lowest_from.get(from) {
                assert!(
                    Luminance(lowest).contrast_ratio(Luminance(l)) >= limit,
                    "{limit}: {dark:06x}"
                );
            }
        }
    }
}

/// The file has every pair whose lighter colour is within about 5e-14 of the luminance that just reaches a limit, for
/// programs that try only its pairs.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow without optimization")]
fn every_pair_near_a_limit_is_compared() {
    const NEAR: f64 = 5e-14;
    let mut all: Vec<_> = (0..1 << 24).map(|c| (light(Srgb8::from_argb(c)), c)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let in_file: HashSet<_> = records("contrast", 189)
        .iter()
        .map(|row| [row[0], row[1]].map(str::to_owned))
        .collect();
    for limit in LIMITS {
        let (mut from, mut near) = (0, 0);
        for &(dark, dark_color) in &all {
            let wanted = limit * (dark + 0.05) - 0.05;
            while from < all.len() && all[from].0 < wanted - NEAR {
                from += 1;
            }
            for (_, c) in all[from..].iter().take_while(|(l, _)| *l <= wanted + NEAR) {
                let pair = [dark_color, *c].map(|c| format!("{c:06x}"));
                assert!(in_file.contains(&pair), "{limit}: {pair:?}");
                near += 1;
            }
        }
        assert!(near > 0, "the search finds the pairs of the file");
    }
}

/// How often `f32` answers wrongly, for `SPEC.md`. Counts the pairs near a limit. A luminance of `f32` is off by less
/// than 3e-7 (checked here), which can matter up to (7 + 1) * 3e-7 away, and the roundings of the ratio add less than 6e-7:
/// `cargo test --release -p kasane --test reference -- --ignored --nocapture in_f32`
#[test]
#[ignore = "takes long, and says nothing about the library that can break"]
fn wrong_answers_in_f32() {
    const NEAR: f64 = 3e-6;
    let mut all: Vec<_> = (0..1 << 24)
        .map(|c| {
            let c = Srgb8::from_argb(c);
            (LinearRgb::from(c).luminance(), single::LinearRgb::from(c).luminance())
        })
        .collect();
    let off = limit("luminance-f32");
    assert!(all.iter().all(|(l, single)| (f64::from(single.0) - l.0).abs() < off));
    all.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    for (limit, single_limit) in LIMITS.into_iter().zip([3.0_f32, 4.5, 7.0]) {
        let (mut from, mut wrong, mut farthest) = (0, 0_u32, 0.0_f64);
        for (dark, single_dark) in &all {
            let wanted = limit * (dark.0 + 0.05) - 0.05;
            while from < all.len() && all[from].0.0 < wanted - NEAR {
                from += 1;
            }
            for (l, single_l) in all[from..].iter().take_while(|(l, _)| l.0 <= wanted + NEAR) {
                let ratio = dark.contrast_ratio(*l);
                if (ratio >= limit) != (single_dark.contrast_ratio(*single_l) >= single_limit) {
                    wrong += 1;
                    farthest = farthest.max((ratio - limit).abs());
                }
            }
        }
        // Of the 2^24 (2^24 - 1) / 2 pairs of two colours
        println!(
            "{limit}: {wrong} pairs, one in {:.3e}, up to {farthest:.2e} away",
            2_f64.powi(47) / f64::from(wrong)
        );
        assert!(farthest < 2e-6);
    }
}

proptest! {
    /// `ratio_comm`, `one_le_ratio`, `ratio_mono_light`, `ratio_anti_dark` and `ratio_le_black_white` in
    /// `formal/KasaneFormal/Contrast.lean`. They hold for rounded results too, so nothing is allowed for errors.
    #[test]
    fn contrast_follows_the_order(mut l in any::<[u32; 3]>().prop_map(|l| l.map(|v| f64::from(v) / f64::from(u32::MAX)))) {
        l.sort_by(f64::total_cmp);
        let [a, b, c] = l.map(Luminance);
        prop_assert_eq!(a.contrast_ratio(b).to_bits(), b.contrast_ratio(a).to_bits());
        prop_assert!(1.0 <= a.contrast_ratio(b) && a.contrast_ratio(b) <= a.contrast_ratio(c));
        prop_assert!(b.contrast_ratio(c) <= a.contrast_ratio(c));
        prop_assert!(a.contrast_ratio(c) <= Luminance(0.0).contrast_ratio(Luminance(1.0)));
        #[expect(clippy::cast_possible_truncation, reason = "the nearest f32 is meant")]
        let [a, b, c] = l.map(|v| single::Luminance(v as f32));
        prop_assert_eq!(a.contrast_ratio(b).to_bits(), b.contrast_ratio(a).to_bits());
        prop_assert!(1.0 <= a.contrast_ratio(b) && a.contrast_ratio(b) <= a.contrast_ratio(c));
        prop_assert!(b.contrast_ratio(c) <= a.contrast_ratio(c));
        prop_assert!(a.contrast_ratio(c) <= single::Luminance(0.0).contrast_ratio(single::Luminance(1.0)));
    }
}
