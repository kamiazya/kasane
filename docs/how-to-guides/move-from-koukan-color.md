# Move from `koukan-color`

kasane has the code of the crate `koukan-color` of [koukan](https://github.com/kamiazya/koukan). The formulas, the types and
the values are the same; the name, the address and the license (now `MIT OR Apache-2.0`) are new.

## 1. Change the dependency

```toml
[dependencies]
# Before
koukan-color = { git = "https://github.com/kamiazya/koukan", rev = "<commit>" }
# After
kasane = { git = "https://github.com/kamiazya/kasane", rev = "<commit>" }
```

Write the full hash of a commit. The feature `wesl` has the same name.

**If you also depend on a crate of koukan that uses kasane, take the same commit as it does.** Cargo treats two commits as two
crates: both would be built in, and a colour of one is not a colour of the other. `cargo tree -d` lists a crate that is there
twice.

## 2. Change the name in the code

| Before | After |
|---|---|
| `use koukan_color::…` | `use kasane::…` |
| `koukan_color::koukan_color::PACKAGE` (with `wesl`) | `kasane::kasane::PACKAGE` |
| `import koukan_color::color::oklab;` (in WESL) | `import kasane::color::oklab;` |

To change the Rust later, let Cargo keep the old name:

```toml
[dependencies]
koukan-color = { package = "kasane", git = "https://github.com/kamiazya/kasane", rev = "<commit>" }
```

`use koukan_color::…` then works as before. The WESL package is an exception: it is `koukan_color::kasane::PACKAGE`, and shaders
import from `kasane`.

## 3. If the hues do not compile: the angle types

Until December 2026 (commit `6a6a4e9` of koukan and before), `h` and `MainHue::hue` were
`koukan_util::units::Degrees64` (`Degrees` in `f32`). Now they are the types of this crate. No value changes, and a line that has
to change does not compile until it is.

These lines work before and after, so they can be changed first:

```rust
use kasane::{Srgb8, f64::Oklch};

let color = Oklch::from(Srgb8::from_argb(0xff1f_3a5f));
let lighter = Oklch { l: 0.8, ..color };
let mut opposite = color;
opposite.h.0 += 180.0;
let sin = color.h.0.to_radians().sin();
assert!(lighter.h == color.h && opposite.h != color.h && sin < 0.0);
```

The others change with the version:

| Before | After |
|---|---|
| `use koukan_util::units::Degrees64;` | `use kasane::f64::Degrees;` |
| `Oklch { l, c, h: Degrees64(264.0) }` | `Oklch { l, c, h: Degrees(264.0) }` |
| `color.h + Degrees64(180.0)` | `Degrees(color.h.0 + 180.0)` |
| `radians.to_degrees()`, with a `Radians64` | `Degrees(radians.0.to_degrees())` |
| `turn(color.h)`, which takes a `Degrees64` | `turn(Degrees64(color.h.0))` |

## In a shader

The text of the functions is the same. A shader that already has `koukan_art::wgsl::Shader::Color` has `oklab`, `from_oklab` and
`luma`. Plain WGSL allows a name once, so do not add them again.
