import KasaneFormal
import Main
import Lean.Elab.Command
/-!
Fails if a declaration of the model, named here or not, rests on more than the three axioms of Lean's own logic, if a file of
the model is left out, or if one of the main theorems is gone. `check.sh` runs it. It is no part of the library: with the
modules of Lean that it needs, leanchecker crashed.
-/
open Lean

run_cmd
  let env ← getEnv
  for file in ← System.FilePath.walkDir "KasaneFormal" do
    unless file.extension == some "lean" do continue
    let module := (file.withExtension "").components.foldl .str .anonymous
    unless env.header.moduleNames.contains module do logError m!"{file} is not imported"
  let mut theorems := 0
  for (name, info) in env.constants.map₁.toList do
    let some i := env.getModuleIdxFor? name | continue
    unless [`KasaneFormal, `Main].contains env.header.moduleNames[i.toNat]!.getRoot do continue
    if info matches .thmInfo _ then theorems := theorems + 1
    let others := (← collectAxioms name).filter (· ∉ [``propext, ``Classical.choice, ``Quot.sound])
    unless others.isEmpty do logError m!"{name} rests on {others}"
  -- If the modules get other names, the loop must not look at nothing and pass
  if theorems < 50 then logError m!"only {theorems} theorems were looked at"

-- The main theorems are still there: a name that does not exist is an error
open KasaneFormal in
example : List Name := [
    ``Arithmetic.exact, ``ratio_comm, ``one_le_ratio, ``ratio_mono_light, ``ratio_anti_dark, ``ratio_le_black_white,
    ``black_white, ``worst_le, ``worst_is_met, ``worst_wider, ``IsLinear.unique, ``low_bounds, ``luminance_bounds,
    ``verdict_right, ``verdict_of_colors, ``IsLuminance.isLight, ``near_iff, ``lightest, ``darkest,
    ``light_mono, ``range_contains]
