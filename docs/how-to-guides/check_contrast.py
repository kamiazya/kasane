#!/usr/bin/env python3
"""Compares an implementation of the luminance and the contrast ratio of WCAG 2.2 with the values of kasane.

    python3 check_contrast.py

To check your own, put it in place of the three functions below, or call it from them. Needs Python 3.9 or later and
nothing else. check-contrast.md, next to this file, says what the values are and how far to trust them.
"""

import sys
from pathlib import Path


def linear(step):
    """The linear light of one channel of 8 bits (SPEC.md, step 1)."""
    s = step / 255
    return s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4


def luminance(red, green, blue):
    """The relative luminance (SPEC.md, step 5): 0 for black, 1 for white."""
    return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)


def contrast(one, other):
    """The contrast ratio of two luminances (SPEC.md, step 5), 1 to 21."""
    return (max(one, other) + 0.05) / (min(one, other) + 0.05)


ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "test-vectors" / "reference.txt"
COLOR = ROOT / "crates" / "kasane" / "vectors" / "color.txt"


def records(file, kind, count):
    rows = [line.split() for line in file.read_text(encoding="utf-8").splitlines()]
    rows = [row[1:] for row in rows if row and row[0] == kind]
    if len(rows) != count:
        sys.exit(f"{file.name} has {len(rows)} lines of {kind}, not {count}")
    return rows


def of(color):
    return luminance(*bytes.fromhex(color))


def main():
    tolerance = float(records(COLOR, "tolerance", 1)[0][0])
    far = {
        "linear light of a channel (from the model)": [
            (abs(linear(int(step)) - float(want)), step) for step, want in records(REFERENCE, "light", 256)
        ],
        "luminance (from the Rust)": [(abs(of(row[0]) - float(row[4])), row[0]) for row in records(COLOR, "of", 313)],
        "contrast (from the Rust)": [
            (abs(contrast(of(a), of(b)) - float(want)), f"{a} {b}") for a, b, want in records(COLOR, "contrast", 7)
        ],
    }
    good = True
    for name, differences in far.items():
        # `not <=`, so that a NaN is noticed too
        wrong = [where for difference, where in differences if not difference <= tolerance]
        good &= not wrong
        print(f"{name}: {len(differences)} values, largest difference {max(differences)[0]:.1e}, wrong: {wrong or 'none'}")

    pairs, wrong = records(REFERENCE, "contrast", 189), []
    for a, b, *want in pairs:
        ratio = contrast(of(a), of(b))
        got = [str(int(ratio >= limit)) for limit in (3, 4.5, 7)]
        if got != want:
            wrong.append(f"{a} {b}")
    good &= not wrong
    print(f"does it reach 3, 4.5 and 7 (from the model): {len(pairs)} pairs, wrong: {wrong or 'none'}")
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main())
