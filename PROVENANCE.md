# Where the code comes from

kasane began as the crate `koukan-color` of [koukan](https://github.com/kamiazya/koukan), a library for natural phenomena and
painting. Colour is a subject of its own and others need it too, so it moved to this repository, and koukan is to depend on it.
Users of `koukan-color` have [a guide](docs/how-to-guides/move-from-koukan-color.md).

| | |
|---|---|
| Repository | <https://github.com/kamiazya/koukan> |
| Commit | [`06dd0a6d7d297d0f5b9b9db176ea22ce561536fb`](https://github.com/kamiazya/koukan/tree/06dd0a6d7d297d0f5b9b9db176ea22ce561536fb) (December 2026) |
| Earlier history | [`crates/koukan-color`](https://github.com/kamiazya/koukan/commits/06dd0a6d7d297d0f5b9b9db176ea22ce561536fb/crates/koukan-color) and, before a part of it moved there, [`crates/koukan-art`](https://github.com/kamiazya/koukan/commits/06dd0a6d7d297d0f5b9b9db176ea22ce561536fb/crates/koukan-art) |

The files came as they were at that commit, without their history, in one commit. The history stays
where it was, behind the links above.

## License

In koukan these files are under AGPL-3.0-only. Their author, who holds the rights to them, licenses them here under
`MIT OR Apache-2.0`. This holds for the files in this repository only; koukan stays under AGPL-3.0-only. The parts that come from
others keep their license: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Files

| Here | In koukan | Changed |
|---|---|---|
| `src/`, `examples/vectors.rs`, `tests/vectors.rs`, `tests/wgsl.rs` and `tests/fnv/` in `crates/kasane/` | The same paths in `crates/koukan-color/` | The name of the crate |
| `shaders/` and `vectors/color.txt` in `crates/kasane/` | The same paths in `crates/koukan-color/` | Nothing |
| `crates/kasane/tests/independent.rs` | `crates/koukan-color/tests/independent.rs`, and parts of `crates/koukan-art/tests/constants.rs` | The comparison with the sample code of CSS Color 4 is left out. Added: the weights of the luminance from the primaries, the digits of the matrices, the greys, and the order of a sum |
| `crates/kasane/tests/shaders.rs` | A part of `crates/koukan-art/tests/shaders.rs` | The functions of kasane only |
| `crates/kasane/benches/color.rs` | `crates/koukan-art/benches/color.rs` | The name, and the text at the top |
| `crates/kasane/README.md`, `crates/kasane/SPEC.md` | The same paths in `crates/koukan-color/` | The name, and what was about koukan |
| `crates/kasane-gpu-check/` | `crates/koukan-gpu-check/` | The tests of colour only; the colours outside the gamut are compared with the `f64` instead of `koukan-art` |
| `memory/` | `memory/` | The same counting allocator, on the hues of a picture |
| `check.sh`, `negative-controls.sh`, `deny.toml`, `rustfmt.toml`, `.githooks/`, `.github/`, `AGENTS.md`, `SECURITY.md` | The same paths | What concerns colour, and new controls for new tests |
| `crates/kasane/tests/properties.rs`, `PROVENANCE.md`, `docs/` | | New (`docs/` with a part of the README of `koukan-color`) |

No formula and no constant changed, so no value does: `vectors/color.txt` is the same file, and the hash over the bits of OKLab
(`f32` and `f64`) of all 16,777,216 colours of the screen was the same before and after, on x86_64 Linux with Rust 1.97.1.
