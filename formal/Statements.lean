import KasaneFormal
import Lean.Elab.Command
import Lean.Util.CollectAxioms
/-!
Writes what the proofs say, declaration by declaration: the statement of a theorem and the axioms it rests on, the
equations of a definition, the fields of a structure. Proofs are left out. `changes.sh` compares the text of two versions.
-/
open Lean Meta Elab Command KasaneFormal

run_cmd liftTermElabM do
  let env ← getEnv
  let write (e : Expr) := return (← ppExpr e).pretty 100
  -- The value of a function that calls itself names a hidden helper, so a change of its steps would not be seen
  let body (name : Name) (value : Expr) : MetaM String := do
    let some equations ← getEqnsFor? name | write value
    return "; ".intercalate (← equations.toList.mapM fun e => do write (← getConstInfo e).type)
  let mut lines : Array String := #[]
  let mut theorems := 0
  for (name, info) in env.constants.map₁.toList do
    let some i := env.getModuleIdxFor? name | continue
    unless env.header.moduleNames[i.toNat]!.getRoot == `KasaneFormal do continue
    -- What Lean adds by itself
    let short := privateToUserName name
    if short.isInternalDetail || isAuxRecursor env name || isNoConfusion env name || isReservedName env name then continue
    if [`inj, `injEq, `sizeOf_spec, `ctorIdx, `noConfusionType].contains (short.componentsRev.headD .anonymous) then continue
    let type ← write info.type
    match info with
    | .thmInfo _ =>
      theorems := theorems + 1
      let axioms := (← collectAxioms name).qsort Name.lt
      lines := lines.push s!"theorem {name} :\n{type}\n[rests on {", ".intercalate (axioms.toList.map toString)}]"
    | .defnInfo d => lines := lines.push s!"def {name} :\n{← body name d.value}"
    | .axiomInfo _ => lines := lines.push s!"axiom {name} :\n{type}"
    | .opaqueInfo _ => lines := lines.push s!"opaque {name} :\n{type}"
    | .ctorInfo _ => lines := lines.push s!"constructor {name} :\n{type}"
    | .inductInfo _ => lines := lines.push s!"type {name} :\n{type}"
    | _ => continue
  if theorems == 0 then throwError "found no theorems"
  for line in lines.qsort (· < ·) do IO.println (line.replace "\n" "\n  ")
