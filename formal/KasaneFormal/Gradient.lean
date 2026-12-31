import KasaneFormal.Curve
import KasaneFormal.Srgb
/-!
The luminances of a gradient between two colours that is interpolated in the encoded values and then rounded: what
`LuminanceRange::of_srgb_gradient` promises, in exact arithmetic (`crates/kasane/src/wcag22.rs`).

It moves every channel by half a step, which covers the rounding, and takes the lighter end of the lighter gradient and the
place of the darker gradient that a search finds. Both are right up to the step in the curve.
-/
open Lean.Grind Std

attribute [local instance] Semiring.natCast

namespace KasaneFormal

variable {α : Type} [Field α] [LE α] [LT α] [LawfulOrderLT α] [IsLinearOrder α] [OrderedRing α]

/-- A colour in encoded values from 0 to 1. -/
structure Encoded (α : Type) where
  r : α
  g : α
  b : α

/-- `l` is the relative luminance of the colour. -/
def Encoded.IsLight (c : Encoded α) (l : α) : Prop :=
  ∃ x y z : α, IsCurve c.r x ∧ IsCurve c.g y ∧ IsCurve c.b z ∧ l = 2126 / 10000 * x + 7152 / 10000 * y + 722 / 10000 * z

/-- For a step of 8 bits, the curve is the light of `Srgb.lean`. -/
theorem IsLinear.isCurve {v : Nat} {y : α} (h : IsLinear v y) : IsCurve ((v : α) / 255) y := by
  unfold IsLinear at h
  split at h
  · have := cast_le (α := α) (show v ≤ 10 by simp_all [straight]; omega)
    have : ((10 : Nat) : α) = 10 := Semiring.natCast_eq_ofNat _
    constructor <;> intro <;> grind [knee]
  · have := cast_le (α := α) (show 11 ≤ v by simp_all [straight]; omega)
    have : ((11 : Nat) : α) = 11 := Semiring.natCast_eq_ofNat _
    constructor <;> intro <;> grind [knee, base]

/-- **For a colour of the screen, `IsLight` is the relative luminance of `Srgb.lean`**, which the
Rust is tested against. -/
theorem IsLuminance.isLight {r g b : Nat} {l : α} (h : IsLuminance r g b l) :
    Encoded.IsLight ⟨(r : α) / 255, (g : α) / 255, (b : α) / 255⟩ l := by
  obtain ⟨x, y, z, hx, hy, hz, e⟩ := h
  exact ⟨x, y, z, hx.isCurve, hy.isCurve, hz.isCurve, e⟩

/-- The gradient from `a` to `b` at `t`, with every channel moved by `shift` -/
def mix (a b : Encoded α) (shift t : α) : Encoded α :=
  ⟨a.r + (b.r - a.r) * t + shift, a.g + (b.g - a.g) * t + shift, a.b + (b.b - a.b) * t + shift⟩

/-- No channel of `c` is larger than that of `d`. -/
def Below (c d : Encoded α) : Prop := c.r ≤ d.r ∧ c.g ≤ d.g ∧ c.b ≤ d.b

/-- What the theorems below ask of a pixel: each channel is within `half` of the gradient at `t`, as when it is rounded to the
nearest step and `half` is half a step. -/
theorem near_iff {a b c : Encoded α} {half t : α} : Below (mix a b (-half) t) c ∧ Below c (mix a b half t) ↔
    (a.r + (b.r - a.r) * t - half ≤ c.r ∧ c.r ≤ a.r + (b.r - a.r) * t + half) ∧
    (a.g + (b.g - a.g) * t - half ≤ c.g ∧ c.g ≤ a.g + (b.g - a.g) * t + half) ∧
    (a.b + (b.b - a.b) * t - half ≤ c.b ∧ c.b ≤ a.b + (b.b - a.b) * t + half) := by
  simp only [Below, mix]; grind

theorem channel_le {a b c t x y z : α} (h0 : 0 ≤ t) (h1 : t ≤ 1) (hc : c ≤ a + (b - a) * t) (ha : IsCurve a x)
    (hb : IsCurve b y) (h : IsCurve c z) : z ≤ (1 - t) * x + t * y + gap := by
  obtain ⟨m, m0, -, hm⟩ := line h
  have ha := OrderedRing.mul_le_mul_of_nonneg_left (hm a x ha) (by grind : 0 ≤ 1 - t)
  have hb := OrderedRing.mul_le_mul_of_nonneg_left (hm b y hb) h0
  have := OrderedRing.mul_nonneg m0 (by grind : 0 ≤ a + (b - a) * t - c)
  grind

/-- A colour that is nowhere above the mix of `a` and `b` is no lighter than the mix of their luminances. -/
theorem light_le {a b c : Encoded α} {t la lb lc : α} (h0 : 0 ≤ t) (h1 : t ≤ 1) (hc : Below c (mix a b 0 t))
    (ha : a.IsLight la) (hb : b.IsLight lb) (h : c.IsLight lc) : lc ≤ (1 - t) * la + t * lb + gap := by
  obtain ⟨ar, ag, ab, har, hag, hab, rfl⟩ := ha
  obtain ⟨br, bg, bb, hbr, hbg, hbb, rfl⟩ := hb
  obtain ⟨cr, cg, cb, hcr, hcg, hcb, rfl⟩ := h
  obtain ⟨h2, h3, h4⟩ := hc
  simp only [mix] at h2 h3 h4
  have := channel_le h0 h1 (by grind) har hbr hcr
  have := channel_le h0 h1 (by grind) hag hbg hcg
  have := channel_le h0 h1 (by grind) hab hbb hcb
  grind

/-- **No pixel is lighter than the lighter end**, with half a step added to every channel, up to `gap`. `c` is the pixel: no
channel is more than `half` above the gradient at `t`. -/
theorem lightest {a b c : Encoded α} {half t l0 l1 l : α} (h0 : 0 ≤ t) (h1 : t ≤ 1) (hc : Below c (mix a b half t))
    (ha : (mix a b half 0).IsLight l0) (hb : (mix a b half 1).IsLight l1) (h : c.IsLight l) : l ≤ l0 + gap ∨ l ≤ l1 + gap := by
  have := light_le h0 h1 (c := c) (by simp only [Below, mix] at hc ⊢; grind) ha hb h
  rcases (by grind : l0 ≤ l1 ∨ l1 ≤ l0) with h | h
  · have := mul_le h (by grind : 0 ≤ 1 - t); grind
  · have := mul_le h h0; grind

/-- A colour whose channels are all at least those of another is at least as light. -/
theorem light_mono {c d : Encoded α} {l l' : α} (h : Below c d) (hc : c.IsLight l) (hd : d.IsLight l') : l ≤ l' := by
  obtain ⟨_, _, _, h1, h2, h3, rfl⟩ := hc
  obtain ⟨_, _, _, h1', h2', h3', rfl⟩ := hd
  have := h1.mono h1' h.1
  have := h2.mono h2' h.2.1
  have := h3.mono h3' h.2.2
  grind

/-! ## The search for the darkest place -/

/-- What is left of `low` to `high` after `n` steps, as in the Rust -/
def search (light : α → α) [DecidableLE α] : Nat → α → α → α × α
  | 0, low, high => (low, high)
  | n + 1, low, high =>
    let left := low + (high - low) / 3
    let right := high - (high - low) / 3
    if light left ≤ light right then search light n low right else search light n left high

/-- The luminances of a gradient have no second valley: what `search` needs to know. -/
def OneValley (light : α → α) : Prop :=
  ∀ p q t : α, 0 ≤ t → t ≤ 1 → light (p + (q - p) * t) ≤ (1 - t) * light p + t * light q + gap

theorem one_valley {a b : Encoded α} {shift : α} {light : α → α} (h : ∀ t, (mix a b shift t).IsLight (light t)) :
    OneValley light := by
  intro p q t h0 h1
  exact light_le h0 h1 (by simp only [Below, mix]; grind) (h p) (h q) (h _)

/-- If `q` lies between `p` and `t`, no nearer to `p` than to `t`, and `p` is no lighter than `q`, then `t` is not darker than
`p` by more than two times `gap`. -/
theorem OneValley.beyond {light : α → α} (hl : OneValley light) {p q t : α} (hd : t ≠ p) {s : α} (hs : s = (q - p) / (t - p))
    (h1 : s ≤ 1) (h2 : 1 / 2 ≤ s) (h : light p ≤ light q) : light p ≤ light t + 2 * gap := by
  have hi : (t - p) * (t - p)⁻¹ = 1 := Field.mul_inv_cancel (by grind)
  have := hl p t s (by grind) h1
  have e : p + (t - p) * s = q := by grind
  rw [e] at this
  -- s * light p ≤ s * light t + gap
  apply Classical.byContradiction; intro hn
  have g0 : (0 : α) ≤ gap := by unfold gap knee; grind
  have h3 := OrderedRing.mul_lt_mul_of_pos_left (by grind : light t + 2 * gap < light p) (by grind : 0 < s)
  have h4 := mul_le h2 g0
  grind

theorem half_way {a b : α} (hb : 0 < b) (h1 : a ≤ b) (h2 : b ≤ 2 * a) : a / b ≤ 1 ∧ 1 / 2 ≤ a / b :=
  ⟨(div_le hb).mpr (by grind), (le_div hb).mpr (by grind)⟩

/-- Each step throws away nothing that is darker by more than two times `gap` than some place it keeps. -/
theorem search_keeps {light : α → α} [DecidableLE α] (hl : OneValley light) (n : Nat) : ∀ low high t : α, low ≤ t → t ≤ high →
    ∃ u, (search light n low high).1 ≤ u ∧ u ≤ (search light n low high).2 ∧ light u ≤ light t + 2 * gap * (n : α) := by
  have g0 : (0 : α) ≤ gap := by unfold gap knee; grind
  induction n with
  | zero => intro low high t h1 h2; exact ⟨t, h1, h2, by have : ((0 : Nat) : α) = 0 := Semiring.natCast_zero; grind⟩
  | succ n ih =>
    intro low high t h1 h2
    have cast : ((n + 1 : Nat) : α) = (n : α) + 1 := Semiring.natCast_succ n
    simp only [search]
    generalize hleft : low + (high - low) / 3 = left
    generalize hright : high - (high - low) / 3 = right
    split
    · rename_i h
      rcases (by grind : t ≤ right ∨ right < t) with ht | ht
      · obtain ⟨u, h3, h4, h5⟩ := ih low right t h1 ht
        exact ⟨u, h3, h4, by grind⟩
      · obtain ⟨u, h3, h4, h5⟩ := ih low right left (by grind) (by grind)
        have ⟨h6, h7⟩ := half_way (by grind : 0 < t - left) (by grind : right - left ≤ t - left) (by grind)
        have := hl.beyond (by grind) rfl h6 h7 h
        exact ⟨u, h3, h4, by grind⟩
    · rename_i h
      rcases (by grind : left ≤ t ∨ t < left) with ht | ht
      · obtain ⟨u, h3, h4, h5⟩ := ih left high t ht h2
        exact ⟨u, h3, h4, by grind⟩
      · obtain ⟨u, h3, h4, h5⟩ := ih left high right (by grind) (by grind)
        have ⟨h6, h7⟩ := half_way (by grind : 0 < right - t) (by grind : right - left ≤ right - t) (by grind)
        have e : (right - left) / (right - t) = (left - right) / (t - right) := by
          have : (right - t) * (right - t)⁻¹ = 1 := Field.mul_inv_cancel (by grind)
          have : (t - right) * (t - right)⁻¹ = 1 := Field.mul_inv_cancel (by grind)
          grind
        have := hl.beyond (p := right) (q := left) (t := t) (by grind) e h6 h7 (by grind)
        exact ⟨u, h3, h4, by grind⟩

/-- What is left after `n` steps is `(2 / 3) ^ n` as wide. -/
theorem search_width {light : α → α} [DecidableLE α] (n : Nat) : ∀ low high : α,
    (search light n low high).2 - (search light n low high).1 = (2 / 3) ^ n * (high - low) := by
  induction n with
  | zero => intro low high; simp only [search]; grind
  | succ n ih =>
    intro low high
    simp only [search]
    split
    · rw [ih, Semiring.pow_succ]; grind
    · rw [ih, Semiring.pow_succ]; grind

/-- No channel is above 1 (white). -/
def Encoded.UpToWhite (c : Encoded α) : Prop := c.r ≤ 1 ∧ c.g ≤ 1 ∧ c.b ≤ 1

theorem channel_ge {a b shift t u w c x z : α} (hw : t - u ≤ w) (hw' : u - t ≤ w) (hd : b - a ≤ 1) (hd' : a - b ≤ 1)
    (hu : a + (b - a) * u + shift ≤ 1) (hc : a + (b - a) * t + shift ≤ c) (h : IsCurve (a + (b - a) * u + shift) x)
    (h' : IsCurve c z) : x ≤ z + gap + 5 / 2 * w := by
  obtain ⟨m, m0, m1, hm⟩ := line h
  have m1 := m1 hu
  have h1 := hm c z h'
  have h2 := OrderedRing.mul_le_mul_of_nonneg_left hc m0
  -- (b - a) * (u - t) ≤ w
  have h3 : (b - a) * (u - t) ≤ w := by
    rcases (by grind : 0 ≤ u - t ∨ 0 ≤ t - u) with h | h
    · have := mul_le hd h; grind
    · have := mul_le hd' h; grind
  have h4 := OrderedRing.mul_le_mul_of_nonneg_left h3 m0
  have h5 := mul_le m1 (by grind : 0 ≤ w)
  grind

/-- The luminance at `u` is not above that of a colour `c` that is nowhere below the gradient at `t`, up to `gap` and 5 / 2
times the distance from `u` to `t`. -/
theorem light_ge {a b c : Encoded α} {shift t u w l l' : α} (hw : t - u ≤ w) (hw' : u - t ≤ w)
    (hd : b.r - a.r ≤ 1 ∧ b.g - a.g ≤ 1 ∧ b.b - a.b ≤ 1) (hd' : a.r - b.r ≤ 1 ∧ a.g - b.g ≤ 1 ∧ a.b - b.b ≤ 1)
    (hu : (mix a b shift u).UpToWhite) (hc : Below (mix a b shift t) c) (h : (mix a b shift u).IsLight l) (h' : c.IsLight l') :
    l ≤ l' + gap + 5 / 2 * w := by
  obtain ⟨xr, xg, xb, hxr, hxg, hxb, rfl⟩ := h
  obtain ⟨cr, cg, cb, hcr, hcg, hcb, rfl⟩ := h'
  have := channel_ge hw hw' hd.1 hd'.1 hu.1 hc.1 hxr hcr
  have := channel_ge hw hw' hd.2.1 hd'.2.1 hu.2.1 hc.2.1 hxg hcg
  have := channel_ge hw hw' hd.2.2 hd'.2.2 hu.2.2 hc.2.2 hxb hcb
  grind

/-- A channel of a colour of the screen -/
def Encoded.OnScreen (c : Encoded α) : Prop := 0 ≤ c.r ∧ c.r ≤ 1 ∧ 0 ≤ c.g ∧ c.g ≤ 1 ∧ 0 ≤ c.b ∧ c.b ≤ 1

theorem mix_le_one {a b t : α} (ha : a ≤ 1) (hb : b ≤ 1) (h0 : 0 ≤ t) (h1 : t ≤ 1) : a + (b - a) * t ≤ 1 := by
  have := mul_le ha (by grind : 0 ≤ 1 - t)
  have := mul_le hb h0
  grind

/-- **No pixel is darker than the place that the search finds**, with half a step taken from every channel, up to 3e-7: the
search has 60 steps, each may lose two times `gap`, and the place is off by up to half of what is left. `c` is the pixel: no
channel is more than `half` below the gradient at `t`. -/
theorem darkest {a b c : Encoded α} {half t l : α} {light : α → α} [DecidableLE α] (ha : a.OnScreen) (hb : b.OnScreen)
    (hh : 0 ≤ half) (hlight : ∀ u, (mix a b (-half) u).IsLight (light u)) (h0 : 0 ≤ t) (h1 : t ≤ 1)
    (hc : Below (mix a b (-half) t) c) (h : c.IsLight l) :
    light (((search light 60 0 1).1 + (search light 60 0 1).2) / 2) ≤ l + 3 / 10000000 := by
  obtain ⟨u, h2, h3, h4⟩ := search_keeps (one_valley hlight) 60 0 1 t h0 h1
  have width := search_width (light := light) 60 0 1
  have inside : ∀ n low high, (0 : α) ≤ low → low ≤ high → high ≤ 1 → 0 ≤ (search light n low high).1 ∧ (search light n low high).2 ≤ 1 := by
    intro n
    induction n with
    | zero => intro low high; simp only [search]; grind
    | succ n ih => intro low high h1 h2 h3; simp only [search]; split <;> exact ih _ _ (by grind) (by grind) (by grind)
  have ⟨i0, i1⟩ := inside 60 0 1 (by grind) (by grind) (by grind)
  generalize (search light 60 0 1).1 = low at *
  generalize (search light 60 0 1).2 = high at *
  obtain ⟨a1, a2, a3, a4, a5, a6⟩ := ha
  obtain ⟨b1, b2, b3, b4, b5, b6⟩ := hb
  have white : ∀ v, 0 ≤ v → v ≤ 1 → (mix a b (-half) v).UpToWhite := by
    intro v v0 v1
    have := mix_le_one a2 b2 v0 v1
    have := mix_le_one a4 b4 v0 v1
    have := mix_le_one a6 b6 v0 v1
    simp only [mix, Encoded.UpToWhite]
    grind
  have h5 := light_ge (w := high - low) (by grind) (by grind) (by grind) (by grind) (white ((low + high) / 2) (by grind) (by grind))
    (by simp only [Below]; grind : Below (mix a b (-half) u) (mix a b (-half) u)) (hlight _) (hlight u)
  have h6 := light_ge (w := 0) (by grind) (by grind) (by grind) (by grind) (white t h0 h1) hc (hlight t) h
  have cast : ((60 : Nat) : α) = 60 := Semiring.natCast_eq_ofNat _
  rw [cast] at h4
  have g : (gap : α) ≤ 235 / 100000000000 := by unfold gap knee; grind
  have w : (2 / 3 : α) ^ 60 ≤ 3 / 100000000000 := by grind
  grind

/-- **The two ends of the range together**, as the Rust puts them: the darkest is the larger of two bounds, the lightest the
smaller of two, of which one is the larger luminance of two ends. `c` is a pixel: no channel is more than `half` from the
gradient at `t`, or outside the channels of `a` and `b`, whose lower and upper ones are `low` and `high`. -/
theorem range_contains {a b c low high : Encoded α} {half t l l0 l1 lmin lmax : α} {light : α → α} [DecidableLE α]
    (ha : a.OnScreen) (hb : b.OnScreen) (hh : 0 ≤ half) (hlight : ∀ u, (mix a b (-half) u).IsLight (light u))
    (h0 : 0 ≤ t) (h1 : t ≤ 1) (hdown : Below (mix a b (-half) t) c) (hup : Below c (mix a b half t))
    (hlow : Below low c) (hhigh : Below c high) (h : c.IsLight l) (hl0 : (mix a b half 0).IsLight l0)
    (hl1 : (mix a b half 1).IsLight l1) (hmin : low.IsLight lmin) (hmax : high.IsLight lmax) :
    (light (((search light 60 0 1).1 + (search light 60 0 1).2) / 2) ≤ l + 3 / 10000000 ∧ lmin ≤ l) ∧
      ((l ≤ l0 + gap ∨ l ≤ l1 + gap) ∧ l ≤ lmax) :=
  ⟨⟨darkest ha hb hh hlight h0 h1 hdown h, light_mono hlow hmin h⟩, lightest h0 h1 hup hl0 hl1 h, light_mono hhigh h hmax⟩

end KasaneFormal
