#!/usr/bin/env python3
"""The lowest contrast of a text colour on a gradient, by looking at the pixels. No part of it comes from the Rust.

    python3 check_background.py                          # the table of check-background.md
    python3 check_background.py 000000 ff0000 00ff00     # text, and the two ends of the gradient

Needs Python 3.9 or later, and check_contrast.py next to it. check-background.md says what the numbers mean.
"""

import sys

from check_contrast import contrast, of

# So many that between two of them at most one channel changes, except where two change at the same place
PLACES = 1 << 18

# Text, the two ends, the lowest contrast of a pixel to 4 decimals, and that pixel
TABLE = """
000000 ff0000 00ff00  3.9389 b94600
000000 ff0000 0000ff  1.9582 4b00b4
ffffff ff0000 00ff00  1.3722 00ff00
ffffff 1a2a6c b21f1f  6.7551 b21f1f
"""


def pixels(start, end):
    """The colours of a gradient that is mixed in the values as they are stored, and rounded to the nearest 8 bits."""
    ends = list(zip(bytes.fromhex(start), bytes.fromhex(end)))
    return {
        bytes((2 * (a * (PLACES - i) + b * i) + PLACES) // (2 * PLACES) for a, b in ends).hex() for i in range(PLACES + 1)
    }


def worst(text, start, end):
    return min((contrast(of(text), of(pixel)), pixel) for pixel in pixels(start, end))


def main(colors):
    if colors:
        ratio, pixel = worst(*colors)
        print(f"lowest contrast {ratio:.4f}, at #{pixel}")
        return 0
    good = True
    for text, start, end, want, where in map(str.split, TABLE.split("\n")[1:-1]):
        ratio, pixel = worst(text, start, end)
        right = f"{ratio:.4f}" == want and pixel == where
        good &= right
        print(f"#{text} on #{start} to #{end}: {ratio:.4f} at #{pixel}, {'as expected' if right else 'WRONG'}")
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
