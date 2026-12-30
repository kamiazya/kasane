import KasaneFormal.Srgb
import KasaneFormal.Gradient
/-!
What the main theorems rest on: the three axioms of Lean's own logic, and nothing else. The build fails if that changes.
-/
namespace KasaneFormal

/-- info: 'KasaneFormal.Arithmetic.exact' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms Arithmetic.exact

/-- info: 'KasaneFormal.ratio_comm' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms ratio_comm

/-- info: 'KasaneFormal.one_le_ratio' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms one_le_ratio

/-- info: 'KasaneFormal.ratio_mono_light' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms ratio_mono_light

/-- info: 'KasaneFormal.ratio_anti_dark' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms ratio_anti_dark

/-- info: 'KasaneFormal.ratio_le_black_white' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms ratio_le_black_white

/-- info: 'KasaneFormal.black_white' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms black_white

/-- info: 'KasaneFormal.worst_le' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms worst_le

/-- info: 'KasaneFormal.worst_is_met' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms worst_is_met

/-- info: 'KasaneFormal.worst_wider' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms worst_wider

/-- info: 'KasaneFormal.IsLinear.unique' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms IsLinear.unique

/-- info: 'KasaneFormal.low_bounds' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms low_bounds

/-- info: 'KasaneFormal.luminance_bounds' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms luminance_bounds

/-- info: 'KasaneFormal.verdict_right' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms verdict_right

/-- info: 'KasaneFormal.verdict_of_colors' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms verdict_of_colors

/-- info: 'KasaneFormal.lightest' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms lightest

/-- info: 'KasaneFormal.darkest' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms darkest

/-- info: 'KasaneFormal.light_mono' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms light_mono

/-- info: 'KasaneFormal.range_contains' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in #print axioms range_contains

end KasaneFormal
