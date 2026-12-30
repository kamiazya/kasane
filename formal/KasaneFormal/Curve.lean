import KasaneFormal.Order
/-!
The curve of sRGB between the 256 steps, and why the lightest place of a gradient is at an end.

The curve is not quite convex: at 0.04045 it steps up by about 2.33e-9. `gap` is a bound of that step.
-/
open Lean.Grind Std

namespace KasaneFormal

variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α]

/-- Weighted means of 5 and 7: the reason why the power 12 / 5 is convex. -/
theorem weighted_mean {s : α} (hs : 0 ≤ s) : s ^ 5 ≤ ((5 * s + 7) / 12) ^ 12 := by
  have s2 : 0 ≤ s * s := OrderedRing.mul_nonneg hs hs
  have s3 : 0 ≤ s * s * s := OrderedRing.mul_nonneg s2 hs
  have s4 : 0 ≤ s * s * s * s := OrderedRing.mul_nonneg s3 hs
  have s5 : 0 ≤ s * s * s * s * s := OrderedRing.mul_nonneg s4 hs
  have s6 : 0 ≤ s * s * s * s * s * s := OrderedRing.mul_nonneg s5 hs
  have s7 : 0 ≤ s * s * s * s * s * s * s := OrderedRing.mul_nonneg s6 hs
  have s8 : 0 ≤ s * s * s * s * s * s * s * s := OrderedRing.mul_nonneg s7 hs
  have s9 : 0 ≤ s * s * s * s * s * s * s * s * s := OrderedRing.mul_nonneg s8 hs
  have s10 : 0 ≤ s * s * s * s * s * s * s * s * s * s := OrderedRing.mul_nonneg s9 hs
  have h1 : 0 ≤ (s - 1) * (s - 1) := by
    rcases (by grind : 0 ≤ s - 1 ∨ 0 ≤ 1 - s) with h | h
    · exact OrderedRing.mul_nonneg h h
    · have := OrderedRing.mul_nonneg h h; grind
  have h2 : 0 ≤ 13841287201 + 146322178982 * s + 744887231613 * (s * s) + 2453176476744 * (s * s * s)
      + 5944951031250 * (s * s * s * s) + 2558894062500 * (s * s * s * s * s) + 871394531250 * (s * s * s * s * s * s)
      + 223828125000 * (s * s * s * s * s * s * s) + 40517578125 * (s * s * s * s * s * s * s * s)
      + 4589843750 * (s * s * s * s * s * s * s * s * s) + 244140625 * (s * s * s * s * s * s * s * s * s * s) := by grind
  have h3 := OrderedRing.mul_nonneg h1 h2
  have h4 : ((5 * s + 7) / 12) ^ 12 * 8916100448256 = (5 * s + 7) ^ 12 := by
    have e : (5 * s + 7) / 12 * 12 = 5 * s + 7 := by grind
    have : ((5 * s + 7) / 12 * 12) ^ 12 = ((5 * s + 7) / 12) ^ 12 * 12 ^ 12 := by rw [CommSemiring.mul_pow]
    rw [e] at this
    grind
  have h5 : (5 * s + 7) ^ 12 = s ^ 5 * 8916100448256 + (s - 1) * (s - 1) * (13841287201 + 146322178982 * s + 744887231613 * (s * s) + 2453176476744 * (s * s * s)
      + 5944951031250 * (s * s * s * s) + 2558894062500 * (s * s * s * s * s) + 871394531250 * (s * s * s * s * s * s)
      + 223828125000 * (s * s * s * s * s * s * s) + 40517578125 * (s * s * s * s * s * s * s * s)
      + 4589843750 * (s * s * s * s * s * s * s * s * s) + 244140625 * (s * s * s * s * s * s * s * s * s * s)) := by grind
  grind

theorem pow12_nonneg {a : α} : 0 ≤ a ^ 12 := by
  have h2 : 0 ≤ a ^ 6 * a ^ 6 := by
    rcases (by grind : 0 ≤ a ^ 6 ∨ 0 ≤ -a ^ 6) with h | h
    · exact OrderedRing.mul_nonneg h h
    · have := OrderedRing.mul_nonneg h h; grind
  grind

/-- The power 12 / 5 lies above its tangents. `q0` may be less than the power of `p0`. -/
theorem tangent {p0 q0 p q : α} (hp0 : 0 < p0) (hq0 : 0 < q0) (h0 : q0 ^ 5 ≤ p0 ^ 12) (hq : 0 ≤ q) (h : p ^ 12 ≤ q ^ 5) :
    q0 + 12 / 5 * (q0 / p0) * (p - p0) ≤ q := by
  have hi : p0 * p0⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  generalize hs : 1 + 12 / 5 * (p * p0⁻¹ - 1) = s
  have e : q0 + 12 / 5 * (q0 / p0) * (p - p0) = q0 * s := by grind
  rw [e]
  rcases (by grind : 0 ≤ s ∨ 0 ≤ -s) with h' | h'
  · apply le_of_pow5_le hq
    have h1 := weighted_mean h'
    have h2 : p0 * ((5 * s + 7) / 12) = p := by grind
    have h3 := OrderedRing.mul_le_mul_of_nonneg_left h1 (pow12_nonneg (a := p0))
    have h4 : 0 ≤ s ^ 5 := by have := pow5_le (a := (0 : α)) (by grind) h'; grind
    have h5 := mul_le h0 h4
    have h6 : p0 ^ 12 * ((5 * s + 7) / 12) ^ 12 = p ^ 12 := by rw [← CommSemiring.mul_pow, h2]
    rw [CommSemiring.mul_pow]
    grind
  · have := OrderedRing.mul_nonneg (by grind : 0 ≤ q0) h'
    grind

/-- 0.04045, where the two parts of the curve meet -/
def knee : α := 4045 / 100000

/-- The base of the power 2.4 -/
def base (x : α) : α := (x + 55 / 1000) / (1055 / 1000)

/-- `y` is the linear light of the encoded value `x`. Below 0, where no colour is, the straight part goes on. -/
def IsCurve (x y : α) : Prop :=
  (x ≤ knee → y = x / (1292 / 100)) ∧ (knee < x → 0 ≤ y ∧ y ^ 5 = base x ^ 12)

/-- A bound of the step at `knee` -/
def gap : α := 31308073 / 10000000000 - knee / (1292 / 100)

/-- Every point of the curve has a line through it that rises, by at most 5 / 2 up to white, and that the curve never falls
below by more than `gap`. -/
theorem line {x y : α} (h : IsCurve x y) : ∃ m : α, 0 ≤ m ∧ (x ≤ 1 → m ≤ 5 / 2) ∧ ∀ z w : α, IsCurve z w → y + m * (z - x) ≤ w + gap := by
  have b0 : (0 : α) < base knee := by unfold base knee; grind
  have low : (31308072 / 10000000000 : α) ^ 5 ≤ base knee ^ 12 := by unfold base knee; grind
  have high : base knee ^ 12 ≤ (31308073 / 10000000000 : α) ^ 5 := by unfold base knee; grind
  have base_sub : ∀ u v : α, base u - base v = (u - v) / (1055 / 1000) := by intro u v; unfold base; grind
  rcases (by grind : x ≤ knee ∨ knee < x) with hx | hx
  · -- On the straight part: that part itself
    have hy := h.1 hx
    refine ⟨100 / 1292, by grind, by grind, fun z w hw => ?_⟩
    have g0 : (0 : α) ≤ gap := by unfold gap knee; grind
    rcases (by grind : z ≤ knee ∨ knee < z) with hz | hz
    · have := hw.1 hz; grind
    · have ⟨w0, hw⟩ := hw.2 hz
      have t := tangent b0 (by grind) low w0 (by grind : base z ^ 12 ≤ w ^ 5)
      rw [base_sub] at t
      have steep : (100 / 1292 : α) ≤ 12 / 5 * (31308072 / 10000000000 / base knee) / (1055 / 1000) := by
        unfold base knee; grind
      have := mul_le steep (by grind : 0 ≤ z - knee)
      have : (knee : α) * (100 / 1292) ≤ 31308072 / 10000000000 := by unfold knee; grind
      grind
  · -- On the power: its tangent
    have ⟨y0, hy⟩ := h.2 hx
    have hb : base knee < base x := by have := base_sub x knee; grind
    have bx : 0 < base x := by grind
    -- y is at least 0.0346 times the base, so the tangent is steeper than the straight part
    have hr : 346 / 10000 * base x ≤ y := by
      apply le_of_pow5_le y0
      have r7 : (346 / 10000 : α) ^ 5 ≤ base knee ^ 7 := by unfold base knee; grind
      have k7 : base knee ^ 7 ≤ base x ^ 7 := by
        have h5 := pow5_le (by grind : 0 ≤ base (knee : α)) (by grind : base knee ≤ base x)
        have h2 : base (knee : α) * base knee ≤ base x * base x := by
          have := mul_le (by grind : base knee ≤ base x) (by grind : 0 ≤ base (knee : α))
          have := mul_le (by grind : base knee ≤ base x) (by grind : 0 ≤ base x)
          grind
        have p5 : 0 ≤ base x ^ 5 := by have := pow5_le (a := (0 : α)) (by grind) (by grind : 0 ≤ base x); grind
        have := mul_le h5 (OrderedRing.mul_nonneg (by grind : 0 ≤ base (knee : α)) (by grind : 0 ≤ base (knee : α)))
        have := mul_le h2 p5
        grind
      have p5 : 0 ≤ base x ^ 5 := by have := pow5_le (a := (0 : α)) (by grind) (by grind : 0 ≤ base x); grind
      have := mul_le (by grind : (346 / 10000 : α) ^ 5 ≤ base x ^ 7) p5
      rw [CommSemiring.mul_pow]
      grind
    have yp : 0 < y := by grind
    have hq : 346 / 10000 ≤ y / base x := (le_div bx).mpr hr
    have flat : x ≤ 1 → y / base x ≤ 1 := by
      intro h1
      rw [div_le bx]
      apply le_of_pow5_le (by grind)
      have b1 : base x ≤ 1 := by have := base_sub 1 x; have : base (1 : α) = 1 := by unfold base; grind
                                 grind
      have b2 : base x * base x ≤ 1 := by have := mul_le b1 (by grind : 0 ≤ base x); grind
      have b2' : 0 ≤ base x * base x := OrderedRing.mul_nonneg (by grind) (by grind)
      have b4 : base x ^ 4 ≤ 1 := by have := mul_le b2 b2'; grind
      have b4' : 0 ≤ base x ^ 4 := by have := OrderedRing.mul_nonneg b2' b2'; grind
      have b6 : base x ^ 6 ≤ 1 := by have := mul_le b4 b2'; grind
      have b7 : base x ^ 7 ≤ 1 := by have := mul_le b6 (by grind : 0 ≤ base x); grind
      have := mul_le b7 (OrderedRing.mul_nonneg b4' (by grind : 0 ≤ base x))
      grind
    refine ⟨12 / 5 * (y / base x) / (1055 / 1000), by grind, by grind, fun z w hw => ?_⟩
    rcases (by grind : z ≤ knee ∨ knee < z) with hz | hz
    · have hw := hw.1 hz
      have t := tangent bx yp (by grind) (by grind : (0 : α) ≤ 31308073 / 10000000000) high
      rw [base_sub] at t
      have := mul_le (by grind : (100 / 1292 : α) ≤ 12 / 5 * (y / base x) / (1055 / 1000)) (by grind : 0 ≤ knee - z)
      unfold gap
      grind
    · have ⟨w0, hw⟩ := hw.2 hz
      have t := tangent bx yp (by grind) w0 (by grind : base z ^ 12 ≤ w ^ 5)
      rw [base_sub] at t
      have g0 : (0 : α) ≤ gap := by unfold gap knee; grind
      grind

/-- The curve rises, also at its step. -/
theorem IsCurve.mono {x x' y y' : α} (h : IsCurve x y) (h' : IsCurve x' y') (hx : x ≤ x') : y ≤ y' := by
  have base_le : ∀ {u v : α}, u ≤ v → base u ≤ base v := by intro u v h; unfold base; grind
  have b0 : (0 : α) < base knee := by unfold base knee; grind
  rcases (by grind : x' ≤ knee ∨ knee < x') with h1 | h1
  · have := h.1 (by grind); have := h'.1 h1; grind
  · have ⟨y0, hy⟩ := h'.2 h1
    have p12 : ∀ {u v : α}, 0 ≤ u → u ≤ v → u ^ 12 ≤ v ^ 12 := by
      intro u v h0 h
      have u2 : 0 ≤ u * u := OrderedRing.mul_nonneg h0 h0
      have h2 : u * u ≤ v * v := by have := mul_le h h0; have := mul_le h (by grind : 0 ≤ v); grind
      have h10 := pow5_le u2 h2
      have p10 : 0 ≤ (v * v) ^ 5 := by have := pow5_le (a := (0 : α)) (by grind) (by grind : 0 ≤ v * v); grind
      have := mul_le h10 u2
      have := mul_le h2 p10
      grind
    rcases (by grind : x ≤ knee ∨ knee < x) with h2 | h2
    · have := h.1 h2
      have : (31308072 / 10000000000 : α) ≤ y' := by
        apply le_of_pow5_le y0
        have : (31308072 / 10000000000 : α) ^ 5 ≤ base knee ^ 12 := by unfold base knee; grind
        have := p12 (by grind) (base_le (by grind : knee ≤ x'))
        grind
      have : (knee : α) * (100 / 1292) ≤ 31308072 / 10000000000 := by unfold knee; grind
      grind
    · have ⟨_, hy'⟩ := h.2 h2
      apply le_of_pow5_le y0
      have := p12 (by have := base_le (by grind : knee ≤ x); grind) (base_le hx)
      grind

end KasaneFormal
