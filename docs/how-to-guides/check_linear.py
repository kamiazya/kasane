#!/usr/bin/env python3
"""Compares an implementation of the way from sRGB to linear light and back with values that do not come from kasane's Rust.

    python3 check_linear.py

To check your own, put it in place of `linear` in check_contrast.py and of `step` below; `linear` is also called between two
steps. Needs Python 3.9 or later, and
check_contrast.py next to it. check-linear.md says what the values are.
"""

import sys
from math import floor

from check_contrast import REFERENCE, linear, records


def step(light):
    """The nearest step of 8 bits of one channel (SPEC.md, step 2); a half is rounded up."""
    v = min(max(light, 0.0), 1.0)
    return floor((12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055) * 255 + 0.5)


def main():
    model = [(int(at), float(light)) for at, light in records(REFERENCE, "light", 256)]
    there = [at for at, light in model if not abs(linear(at) - light) <= 1e-9]
    back = [at for at, light in model if step(light) != at]
    # The answer has to change half way between two steps. The place comes from the way there, so an error in one of the two
    # formulas shows
    near = 1e-6
    borders = [n for n in range(255) if (step(linear(n + 0.5 - near)), step(linear(n + 0.5 + near))) != (n, n + 1)]
    for name, count, wrong in [
        ("step to light (from the model)", 256, there),
        ("light to step (from the model)", 256, back),
        ("where the step changes", 255, borders),
    ]:
        print(f"{name}: {count} values, wrong: {wrong or 'none'}")
    return 1 if there or back or borders else 0


if __name__ == "__main__":
    sys.exit(main())
