//! The contrast of WCAG against a model whose answers are proved: `formal/` at the root of the repository. It wrote
//! `vectors/reference.txt`, with integers and without this code. Needs no Lean.

use kasane::{
    Srgb8, f32 as single,
    f64::{LinearRgb, Luminance, srgb_to_linear},
    wcag22::{LARGE_TEXT_AA, TEXT_AA, TEXT_AAA},
};
use proptest::prelude::*;
use std::collections::HashSet;

const REFERENCE: &str = include_str!("../vectors/reference.txt");
const LIMITS: [f64; 3] = [LARGE_TEXT_AA, TEXT_AA, TEXT_AAA];
/// The largest error allowed for the linear light of a step. Measured: 4.7e-16 (step 244), about four roundings, since the
/// power makes the error of its argument 2.4 times as large.
const LIGHT_ERROR: f64 = 5e-16;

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

/// `low_bounds` in `formal/KasaneFormal/Srgb.lean`.
#[test]
fn the_light_of_each_step() {
    for (step, row) in records("light", 256).iter().enumerate() {
        assert_eq!(row[0], step.to_string());
        let want: f64 = row[1].parse().unwrap();
        let got = srgb_to_linear(f64::from(u8::try_from(step).unwrap()) / 255.0);
        assert!((got - want).abs() <= LIGHT_ERROR, "{step}: {got} {want}");
    }
}

/// `verdict_right` in `formal/KasaneFormal/Srgb.lean`. Most of the pairs are the nearest to a limit that exist.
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

/// Every pair of colours so near to a limit that `f64` could answer wrongly is in the file, where the test above compares
/// its answer. So the answer is right for all pairs of colours.
///
/// How near that is: a luminance is off by at most `LIGHT_ERROR` and the roundings of three weights, three products and two
/// sums, together less than 1e-15. For a limit `t`, `lighter + 0.05 - t (darker + 0.05)` is then off by less than
/// `(1 + t) 1e-15`, at most 8e-15, and the last steps add less than 1e-15.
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
