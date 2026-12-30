/-!
Facts on order that the core library has not stated in this form. They hold in every linearly ordered field, so for the
rational numbers, with which the reference model computes, and for the real numbers, in which the standard is written.
-/
open Lean.Grind Std

namespace KasaneFormal

variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α]

theorem mul_le {a b c : α} (h : a ≤ b) (hc : 0 ≤ c) : a * c ≤ b * c :=
  OrderedRing.mul_le_mul_of_nonneg_right h hc

theorem inv_nonneg {c : α} (hc : 0 < c) : 0 ≤ c⁻¹ := by
  apply Classical.byContradiction; intro h
  have h' : c⁻¹ < 0 := by grind
  have := OrderedRing.mul_neg_of_pos_of_neg hc h'
  have : c * c⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  have := OrderedRing.zero_lt_one (R := α)
  grind

theorem le_div {t a c : α} (hc : 0 < c) : t ≤ a / c ↔ t * c ≤ a := by
  have h1 : c * c⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  constructor
  · intro h; have := mul_le h (by grind : 0 ≤ c); grind
  · intro h; have := mul_le h (inv_nonneg hc); grind

theorem div_le {t a c : α} (hc : 0 < c) : a / c ≤ t ↔ a ≤ t * c := by
  have h1 : c * c⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  constructor
  · intro h; have := mul_le h (by grind : 0 ≤ c); grind
  · intro h; have := mul_le h (inv_nonneg hc); grind

/-- A larger numerator and a smaller denominator give a larger quotient. -/
theorem div_le_div {a b c d : α} (ha : 0 ≤ a) (h : a ≤ b) (hd : 0 < d) (hdc : d ≤ c) : a / c ≤ b / d := by
  have hc : 0 < c := by grind
  have h1 : 0 ≤ a / c := (le_div hc).mpr (by grind)
  have h2 : a / c * c ≤ a := (le_div hc).mp (by grind)
  have h3 := OrderedRing.mul_le_mul_of_nonneg_left hdc h1
  exact (le_div hd).mpr (by grind)

theorem pow5_le {a b : α} (ha : 0 ≤ a) (h : a ≤ b) : a ^ 5 ≤ b ^ 5 := by
  have hb : 0 ≤ b := by grind
  have pa : 0 ≤ a * a := OrderedRing.mul_nonneg ha ha
  have pb : 0 ≤ b * b := OrderedRing.mul_nonneg hb hb
  have h2 : a * a ≤ b * b := by have := mul_le h ha; have := mul_le h hb; grind
  have h4 : (a * a) * (a * a) ≤ (b * b) * (b * b) := by have := mul_le h2 pa; have := mul_le h2 pb; grind
  have p4 : 0 ≤ (b * b) * (b * b) := OrderedRing.mul_nonneg pb pb
  have := mul_le h4 ha; have := mul_le h p4
  grind

theorem pow5_lt {a b : α} (ha : 0 ≤ a) (h : a < b) : a ^ 5 < b ^ 5 := by
  have hb : 0 < b := by grind
  have pb : 0 < b * b := OrderedRing.mul_pos hb hb
  have p4 : 0 < (b * b) * (b * b) := OrderedRing.mul_pos pb pb
  have pa : 0 ≤ a * a := OrderedRing.mul_nonneg ha ha
  have h2 : a * a ≤ b * b := by
    have := mul_le (by grind : a ≤ b) ha; have := mul_le (by grind : a ≤ b) (by grind : 0 ≤ b); grind
  have h4 : (a * a) * (a * a) ≤ (b * b) * (b * b) := by
    have := mul_le h2 pa; have := mul_le h2 (by grind : 0 ≤ b * b); grind
  have := mul_le h4 ha
  have := OrderedRing.mul_lt_mul_of_pos_right h p4
  grind

/-- The fifth root keeps the order. -/
theorem le_of_pow5_le {a b : α} (hb : 0 ≤ b) (h : a ^ 5 ≤ b ^ 5) : a ≤ b := by
  apply Classical.byContradiction; intro hn
  have := pow5_lt hb (by grind : b < a)
  grind

end KasaneFormal
