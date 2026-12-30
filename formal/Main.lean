import KasaneFormal.Srgb
/-!
The reference model as a program, for the tests of the Rust code. It computes with integers only.

* `reference light`: for each step of a channel, its linear light, rounded down to 30 decimals.
* `reference contrast`: reads lines of two colours (`rrggbb rrggbb`) and writes each with the digit 1 or 0 for the limits
  3, 4.5 and 7: whether the ratio reaches it. Fails if a pair is too close to a limit to tell.
-/
open KasaneFormal

def hexDigit (c : Char) : Option Nat :=
  if '0' ≤ c ∧ c ≤ '9' then some (c.toNat - '0'.toNat)
  else if 'a' ≤ c ∧ c ≤ 'f' then some (c.toNat - 'a'.toNat + 10)
  else none

def color (text : String) : Option Nat := do
  let digits ← text.toList.mapM hexDigit
  guard (digits.length = 6)
  return digits.foldl (16 * · + ·) 0

def luminanceOf (c : Nat) : Nat := lowLuminance (c / 65536) (c / 256 % 256) (c % 256)

def contrastLine (line : String) : Except String String := do
  let [a, b] := (line.splitOn " ").filterMap color | throw s!"not two colours: {line}"
  let verdicts ← [30, 45, 70].mapM fun tenths =>
    match verdict tenths (luminanceOf a) (luminanceOf b) with
    | some answer => pure (if answer then "1" else "0")
    | none => throw s!"too close to {tenths} / 10: {line}"
  return s!"{line} {" ".intercalate verdicts}"

def main : List String → IO UInt32
  | ["light"] => do
    for v in List.range 256 do
      let digits := toString (low v)
      let padded := String.ofList (List.replicate (31 - digits.length) '0') ++ digits
      IO.println s!"{v} {padded.take 1}.{padded.drop 1}"
    return 0
  | ["contrast"] => do
    let text ← (← IO.getStdin).readToEnd
    for line in text.splitOn "\n" do
      if line ≠ "" then IO.println (← IO.ofExcept (contrastLine line))
    return 0
  | _ => do
    IO.eprintln "usage: reference light | reference contrast < pairs"
    return 2
