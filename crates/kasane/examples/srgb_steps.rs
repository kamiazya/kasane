//! Writes `src/srgb_steps.rs`, the linear light of the 256 steps of a channel, to the standard output:
//! `cargo run --release -p kasane --example srgb_steps > steps.rs && mv steps.rs crates/kasane/src/srgb_steps.rs`
//!
//! Each number is what `srgb_to_linear(step / 255)` gives in its own precision, in the fewest digits that read back as the
//! same bits. Run it on Linux with glibc: `pow` can round in another way elsewhere.

use kasane::{f32 as single, f64 as double};
use std::fmt::Debug;

fn write(module: &str, steps: impl Iterator<Item = impl Debug>) {
    println!("\n#[rustfmt::skip]\npub mod {module} {{\n    pub static STEPS: [{module}; 256] = [");
    let steps: Vec<_> = steps.map(|v| format!("{v:?},")).collect();
    for row in steps.chunks(4) {
        println!("        {}", row.join(" "));
    }
    println!("    ];\n}}");
}

fn main() {
    println!(
        "//! The linear light of the 256 steps of a channel. Written by `examples/srgb_steps.rs`; `check.sh` compares."
    );
    println!("#![expect(clippy::unreadable_literal, reason = \"written by a program\")]");
    write(
        "f32",
        (0..=u8::MAX).map(|v| single::srgb_to_linear(f32::from(v) / 255.0)),
    );
    write(
        "f64",
        (0..=u8::MAX).map(|v| double::srgb_to_linear(f64::from(v) / 255.0)),
    );
}
