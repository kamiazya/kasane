# How kasane is tested

`bash check.sh`, or one step of it: `cpu`, `neg-cpu`, `gpu`, `neg-gpu`. What the tests compare with:

- **Values that do not come from this code**: the primaries of Rec. 709, the published digits of OKLab, the contrasts that WCAG
  names, and pictures counted by hand. OKLab is not yet compared with matrices from a second source here.
- **Properties** on random inputs: the way there and back, a gamut that holds, a luminance that rises, any number at all, and
  the range of a gradient against 2,049 pixels drawn from it.
- **Values recorded from the code itself** (`crates/kasane/vectors/color.txt`): they show that a value changed, not that it is right.
- **The GPU against the CPU**, within the largest differences measured on Mesa lavapipe, a GPU in software. No other GPU is
  tested.
- **The heap** (`memory/`): how much the main hues of a picture allocate, exactly.

CI runs all of this on x86-64 Linux, and the CPU tests in release also on ARM Linux.

The two `neg-` steps check the tests themselves: `negative-controls.sh` makes small wrong changes to the formulas, each in a
copy, and requires the named tests to fail. When you add a formula, add such a line.

`cargo bench -p kasane --bench color` measures the time on your computer.
