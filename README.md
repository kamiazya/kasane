# kasane

Colour calculations in Rust, with some of them also in WGSL for shaders. With it you can:

- make a colour lighter, darker or stronger and keep its hue (OKLCH), and still get a colour that the screen can show;
- calculate the contrast ratio of WCAG 2.2 between a text and its background, also the worst one on a gradient or a picture;
- find the main hues of a picture;
- use OKLab, luminance and the curve of sRGB in a shader, and know how near the result is to the one in Rust.

```rust
use kasane::{Srgb8, f64::{LinearRgb, Oklch}};

let navy = Srgb8::from_argb(0xff1f_3a5f);
// Lighter, with the same hue; the chroma is lowered if the screen cannot show it
let light = Oklch { l: 0.8, ..Oklch::from(navy) }.to_srgb8();
// WCAG 2.2 asks for at least 4.5 between ordinary text and its background (level AA)
let contrast = LinearRgb::from(navy).luminance().contrast_ratio(LinearRgb::from(light).luminance());
assert!(contrast > 4.5);
```

The API is young and can still change, so depend on a fixed commit. The name can change too.

## Use it

kasane is not on crates.io (the crate of that name there is another project). Depend on a commit of this repository. Replace
`<commit>` with the full hash of one from the [history of `main`](https://github.com/kamiazya/kasane/commits/main):

```toml
[dependencies]
kasane = { git = "https://github.com/kamiazya/kasane", rev = "<commit>" }
```

It needs Rust 1.97.1 or later. The library has no dependencies; with the feature `wesl`, which gives the functions for shaders
as a WESL package, it has one small one (`wesl-core`).

- [The crate](crates/kasane/README.md): examples, hues, `f32` or `f64`, and shaders.
- [The calculation](crates/kasane/SPEC.md): every formula, its rounding, its tolerance, and what a NaN gives; with
  [values](crates/kasane/vectors/color.txt) for other implementations.
- [How exact the numbers are](docs/reference/accuracy.md): the largest differences, what they are measured against, and which
  answers have no error.
- [Test vectors](test-vectors/README.md) for the linear light and the contrast, to copy into a project of your own.
- [Check a luminance or a contrast ratio yourself](docs/how-to-guides/check-contrast.md): by hand, in another language, or down
  to the proofs.
- [Check text on a gradient or a picture yourself](docs/how-to-guides/check-background.md): the worst contrast, and why the two
  ends of a gradient are not enough.
- [Check the way from sRGB to linear light and back](docs/how-to-guides/check-linear.md): how exact it is, and how to compare
  your own.
- [Where the code comes from](PROVENANCE.md).

## What belongs here

Calculations that take colours, and give colours or a number about them. How light behaves in a material (pigments, films,
refraction) and the processing of whole images are out of scope: a library for those can use kasane.

## How far it is tested

The formulas are tested against published values and by properties on random inputs, on x86-64 and ARM Linux. The functions for
shaders are compared with the Rust on Mesa lavapipe, a GPU in software; **no other GPU is tested**.
[How kasane is tested](docs/contributing/testing.md) has the details, and what is not covered.

## Contributing

Reports of problems are welcome as [issues](https://github.com/kamiazya/kasane/issues). Pull requests from outside are not
accepted for now. For a vulnerability, see [SECURITY.md](SECURITY.md).

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT) at your option.
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) lists the parts that come from others.

The files that [`test-vectors/README.md`](test-vectors/README.md) lists are under CC0-1.0 instead, so you can copy them into any
project.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined
in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. A contribution to
a file that `test-vectors/README.md` lists shall be under CC0-1.0 instead.
