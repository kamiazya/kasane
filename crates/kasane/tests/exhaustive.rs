//! What the documentation says about every colour of the screen, tried on every one, and every half of a mix.

use kasane::{
    Srgb8, f32 as single,
    f64::{LinearRgb, Oklab, Oklch},
};

mod limits;
use limits::limit;

/// The numbers of `SPEC.md`. Measured on x86-64 Linux: 4.32e-7 for `OKLab` and 1.133e-7 for the luminance, the chroma of a
/// grey 3.73e-8 (2.69e-7 in `f32`), and that of `feffff`, the least of all other colours, 1.05908e-3 (1.05903e-3).
#[test]
#[cfg_attr(debug_assertions, ignore = "slow without optimization")]
fn every_colour_of_the_screen() {
    let (lab_limit, luminance_limit) = (limit("oklab-f32"), limit("luminance-f32"));
    for argb in 0..1 << 24 {
        let color = Srgb8::from_argb(argb);
        let (polar, single_polar) = (Oklch::from(color), single::Oklch::from(color));
        assert_eq!([polar.to_srgb8(), single_polar.to_srgb8()], [color; 2]);

        let (lab, near) = (Oklab::from(color), single::Oklab::from(color));
        for (a, b) in [(near.l, lab.l), (near.a, lab.a), (near.b, lab.b)] {
            assert!((f64::from(a) - b).abs() < lab_limit, "{color:?}: {a} {b}");
        }
        let (light, near) = (
            LinearRgb::from(color).luminance().0,
            single::LinearRgb::from(color).luminance().0,
        );
        assert!(
            (f64::from(near) - light).abs() < luminance_limit,
            "{color:?}: {near} {light}"
        );

        let (c, near) = (polar.c, single_polar.c);
        if color.r == color.g && color.g == color.b {
            assert!(c < 3.8e-8 && near < 1e-6, "{color:?}: {c:e} {near:e}");
        } else {
            assert!(c > 1.05e-3 && near > 1.05e-3, "{color:?}: {c:e} {near:e}");
        }
    }
}

/// With an opacity that `f64` holds exactly, every half is rounded up: here all multiples of 1/256, against integers.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow without optimization")]
fn a_half_of_a_mix_is_rounded_up() {
    let grey = |v| Srgb8 { r: v, g: v, b: v };
    let mut halves = 0;
    for part in 0..=256_u32 {
        for top in 0..=u8::MAX {
            for under in 0..=u8::MAX {
                let mix = u32::from(top) * part + u32::from(under) * (256 - part);
                let got = grey(top).over_encoded(f64::from(part) / 256.0, grey(under));
                assert_eq!(u32::from(got.g), (mix + 128) / 256, "{part} {top} {under}");
                halves += u32::from(mix % 256 == 128);
            }
        }
    }
    assert!(halves > 60_000, "{halves}");
    // The example of the documentation: 162.5 by hand
    assert_eq!(grey(14).over_encoded(0.01, grey(164)), grey(162));
}
