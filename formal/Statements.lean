import KasaneFormal
import Lean.Elab.Command
import Lean.Util.CollectAxioms
/-!
Writes what the proofs say, declaration by declaration: the statement of a theorem and the axioms it rests on, the type and
the equations of a definition, the fields of a structure. Proofs are left out. `changes.sh` compares the text of two versions.

The text leaves out implicit arguments, and a notation can hide what it stands for. So a number after it is made from the
whole expression. If only the number changes, look for the change in the source.
-/
open Lean Meta Elab Command KasaneFormal

set_option pp.deepTerms true
set_option pp.maxSteps 1000000

run_cmd liftTermElabM do
  let env ← getEnv
  let write (e : Expr) := return (← ppExpr e).pretty 100
  -- The value of a function that calls itself names a hidden helper, so a change of its steps would not be seen
  let body (name : Name) (value : Expr) : MetaM (List Expr) := do
    let some equations ← getEqnsFor? name | return [value]
    equations.toList.mapM fun e => return (← getConstInfo e).type
  let mut lines : Array String := #[]
  let mut theorems := 0
  for (name, info) in env.constants.map₁.toList do
    let some i := env.getModuleIdxFor? name | continue
    unless env.header.moduleNames[i.toNat]!.getRoot == `KasaneFormal do continue
    if isAuxRecursor env name || isNoConfusion env name then continue
    -- What Lean adds by itself has no place in the source. But `_aux_` can be the body of an instance
    let last := (name.componentsRev.headD .anonymous).toString
    if (← findDeclarationRanges? name).isNone && !last.startsWith "_aux_" then continue
    let (kind, more, rest) ← match info with
      | .thmInfo _ => pure ("theorem", [], s!"rests on {(← collectAxioms name).qsort Name.lt |>.toList}, ")
      | .defnInfo d => pure ("def", ← body name d.value, "")
      | .axiomInfo _ => pure ("axiom", [], "")
      | .opaqueInfo _ => pure ("opaque", [], "")
      | .ctorInfo _ => pure ("constructor", [], "")
      | .inductInfo _ => pure ("type", [], "")
      | _ => continue
    if kind == "theorem" then theorems := theorems + 1
    let text ← (info.type :: more).mapM write
    let number := (info.type :: more).foldl (fun h e => mixHash h e.hash) 7
    lines := lines.push s!"{kind} {name} :\n{"\n".intercalate text}\n[{rest}{number}]"
  if theorems == 0 then throwError "found no theorems"
  for line in lines.qsort (· < ·) do IO.println (line.replace "\n" "\n  ")
