#!/usr/bin/env python3
"""The lowest contrast of a text colour on a gradient, by looking at the pixels. No part of it comes from the Rust.

    python3 check_background.py                          # the table of check-background.md
    python3 check_background.py 000000 ff0000 00ff00     # text, and the two ends of the gradient

Needs Python 3.9 or later, and check_contrast.py next to it. check-background.md says what the numbers mean.
"""

import re
import sys
from fractions import Fraction
from itertools import product
from math import ceil, floor

from check_contrast import contrast, of

# Text, the two ends, the lowest contrast of a pixel to 4 decimals, and that pixel
TABLE = """
000000 ff0000 00ff00  3.9141 b94500
000000 ff0000 0000ff  1.9501 4b00b3
ffffff 1971f0 286cfd  4.4857 216ff7
ffffff ff0000 00ff00  1.3721 01ff00
ffffff 1a2a6c b21f1f  6.7551 b21f1f
"""


def pixels(start, end):
    """Every colour that a pixel can have, in a gradient that is mixed in the values as they are stored, and rounded to the
    nearest 8 bits. Half way between two steps, either is the nearest."""
    ends = list(zip(bytes.fromhex(start), bytes.fromhex(end)))
    half = Fraction(1, 2)
    # The colour changes only where a channel is half way between two steps: at an odd number of halves from its start
    places = {Fraction(0), Fraction(1)}
    places |= {Fraction(2 * n - 1, 2 * abs(b - a)) for a, b in ends for n in range(1, abs(b - a) + 1)}
    colors = set()
    for place in places:
        channels = [a + (b - a) * place for a, b in ends]
        colors |= set(product(*({ceil(v - half), floor(v + half)} for v in channels)))
    return {bytes(color).hex() for color in colors}


def worst(text, start, end):
    return min((contrast(of(text), of(pixel)), pixel) for pixel in pixels(start, end))


def main(arguments):
    if arguments:
        colors = [argument.removeprefix("#").lower() for argument in arguments]
        if len(colors) != 3 or not all(re.fullmatch("[0-9a-f]{6}", color) for color in colors):
            sys.exit("give three colours of six digits: the text, and the two ends of the gradient")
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
