//! Writes `src/srgb_steps.rs`, the linear light of the 256 steps of a channel, to the standard output:
//! `cargo run --release -p kasane --example srgb_steps > steps.rs && mv steps.rs crates/kasane/src/srgb_steps.rs`
//!
//! Each number is the nearest of its type to the light, a tie to the even one. It is read from the 30 decimals of the model
//! in `formal/`, which are rounded down; `tests/reference.rs` checks that this gives the nearest number to the light itself.
//! No power is calculated, so the result is the same on every platform.

use std::{fmt::Debug, str::FromStr};

const REFERENCE: &str = include_str!("../../../test-vectors/reference.txt");

fn write<T: FromStr<Err: Debug> + Debug>(module: &str) {
    println!("\n#[rustfmt::skip]\npub mod {module} {{\n    pub static STEPS: [{module}; 256] = [");
    let lights = REFERENCE.lines().filter(|line| line.starts_with("light "));
    let steps: Vec<_> = lights
        .map(|line| format!("{:?},", line.rsplit(' ').next().unwrap().parse::<T>().unwrap()))
        .collect();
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
    write::<f32>("f32");
    write::<f64>("f64");
}
