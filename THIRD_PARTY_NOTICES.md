# Third-party notices

kasane is licensed under the Apache License, Version 2.0 or the MIT license, at your option, except for the files
that [test-vectors/README.md](test-vectors/README.md) lists, which are under CC0-1.0. The part
below comes from the work of others.

| Part | From | License |
|---|---|---|
| `crates/kasane/src/lib.rs`, `crates/kasane/shaders/`, `crates/kasane/tests/independent.rs` and `crates/kasane-gpu-check/tests/gpu.rs`: the matrices of OKLab | Björn Ottosson, `ok_color.h` (the same constants). Copyright (c) 2021 Björn Ottosson | MIT ([text](LICENSES/MIT-Ottosson.txt)) |

## Algorithms and standards

These are named, and no text is copied from them:

- OKLab: Björn Ottosson (2020).
- The transfer curve of sRGB: IEC 61966-2-1. The primaries and the white of sRGB: ITU-R BT.709. Relative luminance and
  contrast ratio: WCAG 2.2 (W3C).
- FNV-1a, a hash for the tests: Glenn Fowler, Landon Curt Noll and Kiem-Phong Vo.
