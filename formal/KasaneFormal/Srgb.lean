import KasaneFormal.Contrast
/-!
The linear light of the 256 steps of an sRGB channel, and the relative luminance of a colour, between bounds that are
proved.

The curve has the power 2.4 = 12 / 5, whose results are irrational. No real numbers are needed to say what they are: `y` is
the one number that is not negative and whose fifth power is the twelfth power of a rational number.

Rust: `srgb_to_linear`, `LinearRgb::luminance` (`crates/kasane/src/lib.rs`).
-/
open Lean.Grind Std

attribute [local instance] Semiring.natCast

namespace KasaneFormal

/-- 0.04045 as a step of 8 bits: 10 / 255 lies below it and 11 / 255 above. -/
def straight (v : Nat) : Bool := v * 100000 ≤ 4045 * 255

section Specification
variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α]

/-- `y` is the linear light of the step `v`: v / 255 / 12.92 up to 0.04045, else ((v / 255 + 0.055) / 1.055) ^ 2.4. -/
def IsLinear (v : Nat) (y : α) : Prop :=
  if straight v then y = (v : α) / 255 / (1292 / 100)
  else 0 ≤ y ∧ y ^ 5 = (((v : α) / 255 + 55 / 1000) / (1055 / 1000)) ^ 12

/-- The specification leaves no choice. -/
theorem IsLinear.unique {v : Nat} {y z : α} (hy : IsLinear v y) (hz : IsLinear v z) : y = z := by
  unfold IsLinear at hy hz
  split at hy
  · simp_all
  · simp_all only [Bool.false_eq_true, ite_false]
    have := le_of_pow5_le hz.1 (by grind : y ^ 5 ≤ z ^ 5)
    have := le_of_pow5_le hy.1 (by grind : z ^ 5 ≤ y ^ 5)
    grind

/-- `l` is the relative luminance of the colour. -/
def IsLuminance (r g b : Nat) (l : α) : Prop :=
  ∃ x y z : α, IsLinear r x ∧ IsLinear g y ∧ IsLinear b z ∧ l = 2126 / 10000 * x + 7152 / 10000 * y + 722 / 10000 * z

end Specification

/-! ## The calculation -/

/-- One unit of the bounds is 1 / `unit`. -/
def unit : Nat := 10 ^ 30

/-- The fifth root of `n`, rounded down, for roots below 2 ^ `bits`. -/
def root5 (n : Nat) : Nat → Nat → Nat
  | 0, r => r
  | bits + 1, r => root5 n bits (if (r + 2 ^ bits) ^ 5 ≤ n then r + 2 ^ bits else r)

/-- The linear light of the step `v` in units, rounded down. -/
def low (v : Nat) : Nat :=
  if straight v then 100 * v * unit / 329460 else root5 ((200 * v + 2805) ^ 12 * unit ^ 5 / 53805 ^ 12) 100 0

/-- The test of `low v` that the proof relies on: it does not matter how the number was found. -/
def lowIsRight (v low : Nat) : Bool :=
  if straight v then low * 329460 ≤ 100 * v * unit ∧ 100 * v * unit ≤ (low + 1) * 329460
  else low ^ 5 * 53805 ^ 12 ≤ (200 * v + 2805) ^ 12 * unit ^ 5 ∧
    (200 * v + 2805) ^ 12 * unit ^ 5 ≤ (low + 1) ^ 5 * 53805 ^ 12

theorem low_is_right : ∀ v < 256, lowIsRight v (low v) = true := by decide +kernel

section Correctness
variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α]

theorem cast_le {a b : Nat} (h : a ≤ b) : (a : α) ≤ (b : α) := OrderedRing.natCast_le_natCast_of_le a b h

theorem le_of_mul_le_mul {a b c : α} (hc : 0 < c) (h : a * c ≤ b * c) : a ≤ b := by
  apply Classical.byContradiction; intro hn
  have := OrderedRing.mul_lt_mul_of_pos_right (by grind : b < a) hc
  grind

theorem numeral_pos (n : Nat) (h : 0 < n) : (0 : α) < (n : α) := by
  have := OrderedRing.natCast_lt_natCast_of_lt (R := α) 0 n h
  have := Semiring.natCast_zero (α := α)
  grind

theorem mul_inv_numeral (n : Nat) (h : 0 < n) : (n : α) * (n : α)⁻¹ = 1 :=
  Field.mul_inv_cancel (by have := numeral_pos (α := α) n h; grind)

/-- The linear light of every step lies between `low v` and `low v + 1` units. -/
theorem low_bounds {v : Nat} (hv : v < 256) {y : α} (h : IsLinear v y) :
    (low v : α) ≤ y * (unit : α) ∧ y * (unit : α) ≤ (low v : α) + 1 := by
  have hr := low_is_right v hv
  have hu : (0 : α) < (unit : α) := numeral_pos unit (by decide)
  unfold lowIsRight at hr; unfold IsLinear at h
  generalize low v = L at hr ⊢
  generalize unit = U at hr hu ⊢
  have e1 : ((L + 1 : Nat) : α) = (L : α) + 1 := by rw [Semiring.natCast_add, Semiring.natCast_one]
  have lit : ∀ n : Nat, 0 < n → (0 : α) < OfNat.ofNat n ∧ OfNat.ofNat n * (OfNat.ofNat n : α)⁻¹ = 1 := by
    intro n hn; have e := Semiring.natCast_eq_ofNat (α := α) n
    exact ⟨e ▸ numeral_pos n hn, e ▸ mul_inv_numeral n hn⟩
  split at hr
  · simp_all only [ite_true, decide_eq_true_eq]
    have h1 := cast_le (α := α) hr.1
    have h2 := cast_le (α := α) hr.2
    have k : ((329460 : Nat) : α) = 329460 := Semiring.natCast_eq_ofNat _
    have k' : ((100 : Nat) : α) = 100 := Semiring.natCast_eq_ofNat _
    simp only [Semiring.natCast_mul, e1, k, k'] at h1 h2
    have hy : (v : α) / 255 / (1292 / 100) * 329460 = 100 * (v : α) := by
      have a : (255 : α) * (255 : α)⁻¹ = 1 := (lit 255 (by decide)).2
      have b : (100 : α) * (100 : α)⁻¹ = 1 := (lit 100 (by decide)).2
      have c : (1292 : α) * (1292 : α)⁻¹ = 1 := (lit 1292 (by decide)).2
      grind
    have hp : (0 : α) < 329460 := (lit 329460 (by decide)).1
    generalize (v : α) / 255 / (1292 / 100) = y at hy ⊢
    exact ⟨le_of_mul_le_mul hp (by grind), le_of_mul_le_mul hp (by grind)⟩
  · simp_all only [Bool.false_eq_true, ite_false, decide_eq_true_eq]
    have h1 := cast_le (α := α) hr.1
    have h2 := cast_le (α := α) hr.2
    have k : ((53805 : Nat) : α) = 53805 := Semiring.natCast_eq_ofNat _
    have k' : ((200 : Nat) : α) = 200 := Semiring.natCast_eq_ofNat _
    have k'' : ((2805 : Nat) : α) = 2805 := Semiring.natCast_eq_ofNat _
    simp only [Semiring.natCast_mul, Semiring.natCast_add, Semiring.natCast_pow, e1, k, k', k''] at h1 h2
    obtain ⟨hy0, hy⟩ := h
    have hx : ((v : α) / 255 + 55 / 1000) / (1055 / 1000) * 53805 = 200 * (v : α) + 2805 := by
      have a : (255 : α) * (255 : α)⁻¹ = 1 := (lit 255 (by decide)).2
      have b : (1000 : α) * (1000 : α)⁻¹ = 1 := (lit 1000 (by decide)).2
      have c : (1055 : α) * (1055 : α)⁻¹ = 1 := (lit 1055 (by decide)).2
      grind
    have hp : (0 : α) < ((53805 ^ 12 : Nat) : α) := numeral_pos _ (by decide)
    rw [Semiring.natCast_pow, k] at hp
    rw [← hx, CommSemiring.mul_pow, ← hy] at h1 h2
    generalize (53805 : α) ^ 12 = D at h1 h2 hp
    have e : (y * (U : α)) ^ 5 = y ^ 5 * (U : α) ^ 5 := CommSemiring.mul_pow ..
    have hL : (0 : α) ≤ (L : α) := OrderedRing.natCast_nonneg
    have := OrderedRing.zero_lt_one (R := α)
    have hyU : 0 ≤ y * (U : α) := OrderedRing.mul_nonneg hy0 (by grind)
    exact ⟨le_of_pow5_le hyU (le_of_mul_le_mul hp (by grind)), le_of_pow5_le (by grind) (le_of_mul_le_mul hp (by grind))⟩

/-- A lower bound of the relative luminance, in units of 1 / (10000 `unit`). The upper bound is 10000 more. -/
def lowLuminance (r g b : Nat) : Nat := 2126 * low r + 7152 * low g + 722 * low b

theorem luminance_bounds {r g b : Nat} (hr : r < 256) (hg : g < 256) (hb : b < 256) {l : α}
    (h : IsLuminance r g b l) :
    (lowLuminance r g b : α) ≤ l * (10000 * (unit : α)) ∧
      l * (10000 * (unit : α)) ≤ (lowLuminance r g b : α) + 10000 := by
  obtain ⟨x, y, z, hx, hy, hz, rfl⟩ := h
  have ⟨x1, x2⟩ := low_bounds hr hx
  have ⟨y1, y2⟩ := low_bounds hg hy
  have ⟨z1, z2⟩ := low_bounds hb hz
  have k1 : ((2126 : Nat) : α) = 2126 := Semiring.natCast_eq_ofNat _
  have k2 : ((7152 : Nat) : α) = 7152 := Semiring.natCast_eq_ofNat _
  have k3 : ((722 : Nat) : α) = 722 := Semiring.natCast_eq_ofNat _
  simp only [lowLuminance, Semiring.natCast_add, Semiring.natCast_mul, k1, k2, k3]
  generalize (unit : α) = U at *
  have e : (2126 / 10000 * x + 7152 / 10000 * y + 722 / 10000 * z) * (10000 * U) =
      2126 * (x * U) + 7152 * (y * U) + 722 * (z * U) := by
    have : (10000 : α) * (10000 : α)⁻¹ = 1 := by
      have e := Semiring.natCast_eq_ofNat (α := α) 10000
      exact e ▸ mul_inv_numeral 10000 (by decide)
    grind
  rw [e]
  constructor <;> grind

end Correctness

/-! ## The verdict -/

/-- Whether the contrast ratio of two colours reaches `tenths` / 10, or `none` if the bounds are too wide to tell.
The arguments are `lowLuminance` of the two colours. -/
def verdict (tenths a b : Nat) : Option Bool :=
  let c := 500 * unit
  let reaches (light dark : Nat) : Bool := tenths * (dark + c) ≤ 10 * (light + c)
  if reaches a (b + 10000) || reaches b (a + 10000) then some true
  else if reaches (a + 10000) b || reaches (b + 10000) a then none
  else some false

section
variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α] [DecidableLE α]

omit [DecidableLE α] in
/-- The comparison of `verdict` is that of the bounds as numbers of `α`. -/
theorem reaches_cast (t l d c : Nat) : t * (d + c) ≤ 10 * (l + c) ↔
    (t : α) * ((d : α) + (c : α)) ≤ 10 * ((l : α) + (c : α)) := by
  have k : ((10 : Nat) : α) = 10 := Semiring.natCast_eq_ofNat _
  simp only [← k, ← Semiring.natCast_add, ← Semiring.natCast_mul]
  exact ⟨cast_le, OrderedRing.le_of_natCast_le_natCast _ _⟩

/-- The ratio reaches a limit when one of the two colours is that much lighter than the other. -/
theorem reaches_ratio {t w x y : α} (hw : 0 < w) (ht : 10 ≤ t) (hx : 0 ≤ x) (hy : 0 ≤ y) :
    t / 10 ≤ ratio id (1 / 20) x y ↔
      t * (y * w + w / 20) ≤ 10 * (x * w + w / 20) ∨ t * (x * w + w / 20) ≤ 10 * (y * w + w / 20) := by
  have hc := (Arithmetic.exact (α := α)).pos
  have ten : (10 : α) * (10 : α)⁻¹ = 1 := Field.mul_inv_cancel (by have := OrderedRing.zero_lt_one (R := α); grind)
  have one : ∀ {l d : α}, 0 ≤ d →
      (t / 10 ≤ (l + 1 / 20) / (d + 1 / 20) ↔ t * (d * w + w / 20) ≤ 10 * (l * w + w / 20)) := by
    intro l d hd
    rw [le_div (by grind)]
    have e1 : t * (d * w + w / 20) = t / 10 * (d + 1 / 20) * (10 * w) := by grind
    have e2 : 10 * (l * w + w / 20) = (l + 1 / 20) * (10 * w) := by grind
    have hw' : 0 < 10 * w := by grind
    rw [e1, e2]
    exact ⟨fun h => mul_le h (by grind), le_of_mul_le_mul hw'⟩
  -- The darker one cannot be the lighter one: a limit is at least 1
  have other : ∀ {l d : α}, 0 ≤ d → d ≤ l → t * (l * w + w / 20) ≤ 10 * (d * w + w / 20) →
      t * (d * w + w / 20) ≤ 10 * (l * w + w / 20) := by
    intro l d hd hdl h
    have a := mul_le hdl (by grind : 0 ≤ w)
    have b := OrderedRing.mul_le_mul_of_nonneg_left (by grind : d * w + w / 20 ≤ l * w + w / 20) (by grind : 0 ≤ t)
    grind
  unfold ratio
  split
  · rw [show (id (id (y + 1 / 20) / id (x + 1 / 20))) = (y + 1 / 20) / (x + 1 / 20) from rfl, one hx]
    exact ⟨.inr, fun h => h.elim (other hx (by assumption)) id⟩
  · rw [show (id (id (x + 1 / 20) / id (y + 1 / 20))) = (x + 1 / 20) / (y + 1 / 20) from rfl, one hy]
    exact ⟨.inl, fun h => h.elim id (other hy (by grind))⟩

/-- An answer of `verdict` is the answer of the standard, in exact arithmetic. -/
theorem verdict_right {tenths a b : Nat} (ht : 10 ≤ tenths) {x y : α} (hx0 : 0 ≤ x) (hy0 : 0 ≤ y)
    (hx : (a : α) ≤ x * (10000 * (unit : α)) ∧ x * (10000 * (unit : α)) ≤ (a : α) + 10000)
    (hy : (b : α) ≤ y * (10000 * (unit : α)) ∧ y * (10000 * (unit : α)) ≤ (b : α) + 10000)
    {answer : Bool} (h : verdict tenths a b = some answer) :
    answer = true ↔ (tenths : α) / 10 ≤ ratio id (1 / 20) x y := by
  have hu : (0 : α) < (unit : α) := numeral_pos unit (by decide)
  have h20 : (20 : α) * (20 : α)⁻¹ = 1 := Field.mul_inv_cancel (by have := OrderedRing.zero_lt_one (R := α); grind)
  have hT : (10 : α) ≤ (tenths : α) := by
    have := cast_le (α := α) ht
    rwa [show ((10 : Nat) : α) = 10 from Semiring.natCast_eq_ofNat _] at this
  rw [reaches_ratio (w := 10000 * (unit : α)) (by grind) hT hx0 hy0]
  unfold verdict at h
  have k5 : ((500 : Nat) : α) = 500 := Semiring.natCast_eq_ofNat _
  have k10 : ((10000 : Nat) : α) = 10000 := Semiring.natCast_eq_ofNat _
  simp only [Bool.or_eq_true, decide_eq_true_eq, reaches_cast (α := α), Semiring.natCast_add, Semiring.natCast_mul,
    k5, k10] at h
  have c : 10000 * (unit : α) / 20 = 500 * (unit : α) := by grind
  rw [c]
  generalize x * (10000 * (unit : α)) = X at *
  generalize y * (10000 * (unit : α)) = Y at *
  generalize 500 * (unit : α) = C at *
  generalize (tenths : α) = T at *
  have hT0 : 0 ≤ T := by grind
  have m : ∀ {p q : α}, p ≤ q → T * p ≤ T * q := fun h => OrderedRing.mul_le_mul_of_nonneg_left h hT0
  have a1 := m hx.1; have a2 := m hx.2; have b1 := m hy.1; have b2 := m hy.2
  split at h
  · simp only [Option.some.injEq] at h; subst h
    simp only [true_iff]
    rename_i g; rcases g with g | g
    · left; grind
    · right; grind
  · split at h
    · simp at h
    · simp only [Option.some.injEq] at h; subst h
      simp only [Bool.false_eq_true, false_iff]
      grind

/-- From the standard to the answer: `x` and `y` are the relative luminances of two colours of 8 bits a channel, as the
standard defines them. An answer of `verdict` then says whether their contrast ratio reaches the limit. -/
theorem verdict_of_colors {r g b r' g' b' tenths : Nat} {x y : α} (hx : IsLuminance r g b x) (hy : IsLuminance r' g' b' y)
    (hr : r < 256) (hg : g < 256) (hb : b < 256) (hr' : r' < 256) (hg' : g' < 256) (hb' : b' < 256)
    (ht : 10 ≤ tenths) {answer : Bool}
    (h : verdict tenths (lowLuminance r g b) (lowLuminance r' g' b') = some answer) :
    answer = true ↔ (tenths : α) / 10 ≤ ratio id (1 / 20) x y := by
  have hu : (0 : α) < 10000 * (unit : α) := by have := numeral_pos (α := α) unit (by decide); grind
  have pos : ∀ {l : α} (n : Nat), (n : α) ≤ l * (10000 * (unit : α)) → 0 ≤ l := by
    intro l n h
    have : (0 : α) ≤ (n : α) := OrderedRing.natCast_nonneg
    exact le_of_mul_le_mul hu (by grind)
  have hx' := luminance_bounds hr hg hb hx
  have hy' := luminance_bounds hr' hg' hb' hy
  exact verdict_right ht (pos _ hx'.1) (pos _ hy'.1) hx' hy' h
end
end KasaneFormal
