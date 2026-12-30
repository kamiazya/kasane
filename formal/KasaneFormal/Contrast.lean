import KasaneFormal.Order
/-!
The contrast ratio of WCAG 2.2, and the worst contrast against a background of which only the darkest and the lightest
luminance are known.

Rust: `Luminance::contrast_ratio` (`crates/kasane/src/lib.rs`), `LuminanceRange::worst_contrast`
(`crates/kasane/src/wcag22.rs`).
-/
open Lean.Grind Std

namespace KasaneFormal

variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α] [DecidableLE α]

/-- What a calculation does to each exact result before it goes on, and the number `c` it adds to a luminance.

Exact arithmetic is `rnd = id` and `c = 1 / 20`. For `f32` and `f64`, `rnd` is the rounding to the nearest number and `c`
the number nearest to 1 / 20. That IEEE 754 arithmetic has these four properties (for results that are neither NaN nor
infinite) is assumed here, not proved. -/
structure Arithmetic (rnd : α → α) (c : α) : Prop where
  mono : ∀ {a b}, a ≤ b → rnd a ≤ rnd b
  one : rnd 1 = 1
  same : rnd c = c
  pos : 0 < c

/-- The contrast ratio: (L1 + 0.05) / (L2 + 0.05), where L1 is the lighter of the two. -/
def ratio (rnd : α → α) (c a b : α) : α :=
  if a ≤ b then rnd (rnd (b + c) / rnd (a + c)) else rnd (rnd (a + c) / rnd (b + c))

/-- The lowest contrast of `front` against a background between `darkest` and `lightest`. -/
def worst (rnd : α → α) (c darkest lightest front : α) : α :=
  if ¬ darkest ≤ front then ratio rnd c front darkest
  else if ¬ front ≤ lightest then ratio rnd c front lightest
  else 1

omit [DecidableLE α] in
theorem Arithmetic.exact : Arithmetic (id : α → α) (1 / 20) where
  mono h := h
  one := rfl
  same := rfl
  pos := by
    have h1 := OrderedRing.zero_lt_one (R := α)
    have h2 : (20 : α) * (20 : α)⁻¹ = 1 := Field.mul_inv_cancel (by grind)
    have h3 := inv_nonneg (by grind : (0 : α) < 20)
    grind

variable {rnd : α → α} {c : α}

omit [DecidableLE α] in
theorem Arithmetic.pos_add (A : Arithmetic rnd c) {a : α} (ha : 0 ≤ a) : 0 < rnd (a + c) := by
  have := A.mono (by grind : c ≤ a + c)
  have := A.same; have := A.pos
  grind

omit [DecidableLE α] in
/-- The quotient grows with the lighter luminance and falls with the darker one, rounded or not. -/
theorem Arithmetic.quotient_le (A : Arithmetic rnd c) {l d l' d' : α} (hd' : 0 ≤ d') (hd : d' ≤ d) (hl : 0 ≤ l)
    (h : l ≤ l') : rnd (rnd (l + c) / rnd (d + c)) ≤ rnd (rnd (l' + c) / rnd (d' + c)) := by
  have := A.pos_add hl
  exact A.mono (div_le_div (by grind) (A.mono (by grind)) (A.pos_add hd') (A.mono (by grind)))

/-- The order of the two colours does not matter. -/
theorem ratio_comm (a b : α) : ratio rnd c a b = ratio rnd c b a := by
  unfold ratio; split <;> split <;> first | rfl | (have : a = b := by grind) <;> simp_all | grind

/-- The ratio is at least 1. -/
theorem one_le_ratio (A : Arithmetic rnd c) {a b : α} (ha : 0 ≤ a) (hb : 0 ≤ b) : 1 ≤ ratio rnd c a b := by
  have key : ∀ {x y : α}, 0 ≤ x → x ≤ y → 1 ≤ rnd (rnd (y + c) / rnd (x + c)) := by
    intro x y hx h
    have h1 : 1 ≤ rnd (y + c) / rnd (x + c) :=
      (le_div (A.pos_add hx)).mpr (by have := A.mono (by grind : x + c ≤ y + c); grind)
    have := A.mono h1; have := A.one; grind
  unfold ratio; split
  · exact key ha (by assumption)
  · exact key hb (by grind)

/-- A lighter light colour raises the ratio. -/
theorem ratio_mono_light (A : Arithmetic rnd c) {a b b' : α} (ha : 0 ≤ a) (hab : a ≤ b) (h : b ≤ b') :
    ratio rnd c a b ≤ ratio rnd c a b' := by
  simp only [ratio, ite_eq_left hab, ite_eq_left (show a ≤ b' by grind)]
  exact A.quotient_le ha (by grind) (by grind) h

/-- A darker dark colour raises the ratio. -/
theorem ratio_anti_dark (A : Arithmetic rnd c) {a a' b : α} (ha' : 0 ≤ a') (h : a' ≤ a) (hab : a ≤ b) :
    ratio rnd c a b ≤ ratio rnd c a' b := by
  simp only [ratio, ite_eq_left hab, ite_eq_left (show a' ≤ b by grind)]
  exact A.quotient_le ha' h (by grind) (by grind)

/-- Black on white has the highest ratio of all luminances from 0 to 1. -/
theorem ratio_le_black_white (A : Arithmetic rnd c) {a b : α} (ha : 0 ≤ a) (ha1 : a ≤ 1) (hb : 0 ≤ b) (hb1 : b ≤ 1) :
    ratio rnd c a b ≤ ratio rnd c 0 1 := by
  have key : ∀ {x y : α}, 0 ≤ x → x ≤ y → y ≤ 1 → ratio rnd c x y ≤ ratio rnd c 0 1 := by
    intro x y hx h hy
    have h1 := ratio_mono_light A hx h hy
    have h2 := ratio_anti_dark A (by grind : (0 : α) ≤ 0) hx (by grind : x ≤ 1)
    grind
  rcases (by grind : a ≤ b ∨ b ≤ a) with h | h
  · exact key ha h hb1
  · rw [ratio_comm]; exact key hb h ha1

/-- In exact arithmetic that highest ratio is 21. -/
theorem black_white : ratio (id : α → α) (1 / 20) 0 1 = 21 := by
  have h1 := OrderedRing.zero_lt_one (R := α)
  have h2 : (20 : α) * (20 : α)⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  have h3 : (0 : α) + 1 / 20 ≠ 0 := by have := (Arithmetic.exact (α := α)).pos; grind
  have h4 := Field.mul_inv_cancel h3
  simp only [ratio, ite_eq_left (by grind : (0 : α) ≤ 1), id]
  grind

/-- What `worst_contrast` promises: no luminance of the background has less contrast. -/
theorem worst_le (A : Arithmetic rnd c) {darkest lightest front y : α} (hf : 0 ≤ front) (hd : 0 ≤ darkest)
    (h1 : darkest ≤ y) (h2 : y ≤ lightest) : worst rnd c darkest lightest front ≤ ratio rnd c front y := by
  unfold worst; split
  · exact ratio_mono_light A hf (by grind) h1
  · split
    · rw [ratio_comm front, ratio_comm front]
      exact ratio_anti_dark A (by grind) h2 (by grind)
    · exact one_le_ratio A hf (by grind)

/-- The promise is not empty: a front colour outside the range meets its worst contrast at one of the two ends. Inside
the range the answer is 1 even if no colour of the background has that luminance. -/
theorem worst_is_met {darkest lightest front : α} (h : front < darkest ∨ lightest < front) :
    worst rnd c darkest lightest front = ratio rnd c front darkest ∨
    worst rnd c darkest lightest front = ratio rnd c front lightest := by
  unfold worst; split
  · exact .inl rfl
  · split
    · exact .inr rfl
    · grind

/-- A wider range never raises the answer, so an estimate of the range that is too wide stays on the safe side. -/
theorem worst_wider (A : Arithmetic rnd c) {d l d' l' front : α} (hf : 0 ≤ front) (hd' : 0 ≤ d') (h1 : d' ≤ d)
    (hr : d ≤ l) (h2 : l ≤ l') : worst rnd c d' l' front ≤ worst rnd c d l front := by
  by_cases a : d ≤ front
  · by_cases b : front ≤ l
    · have : worst rnd c d l front = 1 := by simp [worst, a, b]
      have : worst rnd c d' l' front = 1 := by simp [worst, (by grind : d' ≤ front), (by grind : front ≤ l')]
      grind
    · have : worst rnd c d l front = ratio rnd c front l := by simp [worst, a, b]
      rw [this]; exact worst_le A hf hd' (by grind) h2
  · have : worst rnd c d l front = ratio rnd c front d := by simp [worst, a]
    rw [this]; exact worst_le A hf hd' h1 (by grind)

end KasaneFormal
