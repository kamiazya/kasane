# kasane

Colour science in Rust for the CPU and WGSL for the GPU. Now it has sRGB, OKLab and OKLCH, gamut mapping, relative luminance and
contrast, and the main hues of a picture; and for shaders the same OKLab, luminance and curve of sRGB.

```rust
use kasane::{Srgb8, f64::{LinearRgb, Oklch}};

let navy = Srgb8::from_argb(0xff1f_3a5f);
// Lighter, with the same hue; the chroma is lowered if the screen cannot show it
let light = Oklch { l: 0.8, ..Oklch::from(navy) }.to_srgb8();
// Can text be read on it?
let contrast = LinearRgb::from(navy).luminance().contrast_ratio(LinearRgb::from(light).luminance());
assert!(contrast > 4.5);
```

The API is young and can still change; a commit does not. The name is a working name.

## Use it

kasane is not on crates.io (the crate of that name there is another project). Depend on a commit of this repository, with its
full hash:

```toml
[dependencies]
kasane = { git = "https://github.com/kamiazya/kasane", rev = "<commit>" }
```

It needs Rust 1.97.1 or later. The library has no dependencies; with the feature `wesl`, which gives the functions for shaders
as a WESL package, it has one small one (`wesl-core`).

- [The crate](crates/kasane/README.md): examples, hues, `f32` or `f64`, and shaders.
- [The calculation](crates/kasane/SPEC.md): every formula, its rounding, its tolerance, and what a NaN gives; with
  [values](crates/kasane/vectors/color.txt) for other implementations.
- [Move from `koukan-color`](docs/how-to-guides/move-from-koukan-color.md): the crate of
  [koukan](https://github.com/kamiazya/koukan) that kasane began as.
- [Where the code comes from](PROVENANCE.md).

## What belongs here

Calculations with colour that are not about one use. Not the models of materials and light in nature (pigments, films,
refraction, the sky), and not the processing of images: those can use kasane, and kasane does not depend on them.

## Tests

`bash check.sh`, or one step of it: `cpu`, `neg-cpu`, `gpu`, `neg-gpu`. What the tests compare with:

- **Values that do not come from this code**: the primaries of Rec. 709, the published digits of OKLab, the contrasts that WCAG
  names, and pictures counted by hand. OKLab is not yet compared with matrices from a second source here.
- **Properties** on random inputs: the way there and back, a gamut that holds, a luminance that rises, any number at all.
- **Values recorded from the code itself** (`vectors/color.txt`): they show that a value changed, not that it is right.
- **The GPU against the CPU**, within the largest differences measured on Mesa lavapipe, a GPU in software. No other GPU is
  tested.
- **The heap** (`memory/`): how much the main hues of a picture allocate, exactly.

The two `neg-` steps check the tests themselves: `negative-controls.sh` makes small wrong changes to the formulas, each in a
copy, and requires the named tests to fail. When you add a formula, add such a line.

`cargo bench -p kasane --bench color` measures the time on your computer.

## Contributing

Reports of problems are welcome as [issues](https://github.com/kamiazya/kasane/issues). Pull requests from outside are not
accepted for now. For a vulnerability, see [SECURITY.md](SECURITY.md).

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT) at your option.
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) lists the parts that come from others.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined
in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
