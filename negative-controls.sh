#!/usr/bin/env bash
# Negative controls: do the tests notice a wrong formula? Each line of a table below is one small
# change to a source file. The change is made in a copy of the workspace (target/negative/copy),
# and exactly the named tests must fail there. Usage: bash negative-controls.sh cpu|gpu
#
# A line fails if the change does not apply, the copy does not build, no test fails, another set of
# tests fails than the line names (cpu), or the named test does not fail with the named text (gpu). After an intended change of a
# formula or of a test, update the line.
set -euo pipefail
cd "$(dirname "$0")"

C=crates/kasane/src CG=crates/kasane/shaders

# name | file | sed expression | crate | test file | the tests that must fail
cpu_controls=(
    "screen-luma-order|$C/lib.rs|s/0.2126 \* self.r + 0.7152 \* self.g + 0.0722 \* self.b/0.2126 * self.r + (0.7152 * self.g + 0.0722 * self.b)/|kasane|independent|the_order_of_the_sum_of_the_luminance"
    "screen-decode-end|$C/lib.rs|s/v <= 0.04045/v <= 0.0406/|kasane|independent|the_transfer_of_srgb"
    "screen-decode-table|$C/srgb_steps.rs|s/0.21586050011389915,/0.21586050011389918,/|kasane|independent|every_step_of_a_channel_is_decoded_to_the_nearest_number"
    "screen-decode-table-f32|$C/srgb_steps.rs|s/0.2158605,/0.21586052,/|kasane|independent|every_step_of_a_channel_is_decoded_to_the_nearest_number"
    "accuracy-limit|docs/reference/accuracy.md|s/3e-7/3e-8/|kasane|exhaustive|every_colour_of_the_screen"
    "screen-encode-power|$C/lib.rs|s,powf(1.0 / 2.4),powf(1.0 / 2.41),|kasane|independent|the_transfer_of_srgb"
    "screen-encode-round|$C/lib.rs|s/\* 255.0 + 0.5)/* 255.0)/|kasane|vectors|a_grid_of_oklch colors_to_oklch_and_luminance oklch_to_colors"
    "screen-encode-end|$C/lib.rs|s/v <= 0.0031308/v <= 0.0031309/|kasane|independent|the_transfer_of_srgb"
    "screen-encode-clamp|$C/lib.rs|s/let v = v.clamp(0.0, 1.0);//|kasane|independent|encoding_is_clamped"
    "screen-encode-half|$C/lib.rs|s/(v) \* 255.0 + 0.5).floor()/(v) * 255.0).round_ties_even()/|kasane|independent|a_half_is_rounded_up"
    "screen-oklab-coef|$C/lib.rs|s/0.7936177850/0.7936277850/|kasane|independent|distances_by_hand oklab_of_another_library oklab_of_greys oklab_outside_the_gamut the_digits_of_the_matrices"
    "screen-oklab-back-coef|$C/lib.rs|s/2.6097574011/2.6097674011/|kasane|independent|the_digits_of_the_matrices"
    "screen-cbrt-sign|$C/lib.rs|s/map(\$module::cbrt)/map(\$module::abs).map(\$module::cbrt)/|kasane|independent|oklab_outside_the_gamut"
    "screen-digits|$C/lib.rs|s/0.2158037573/0.2158037574/|kasane|independent|the_digits_of_the_matrices"
    "screen-luminance-weight|$C/lib.rs|s/0.7152 \* self.g + 0.0722/0.7142 * self.g + 0.0732/|kasane|independent|the_order_of_the_sum_of_the_luminance the_weights_of_the_luminance"
    "screen-contrast-flare|$C/lib.rs|s/max(other.0) + 0.05/max(other.0) + 0.04/|kasane|independent|contrasts_of_wcag numbers_that_are_nan"
    "screen-distance|$C/lib.rs|s/(l \* l + a \* a + b \* b)/(l * l + a * a - b * b)/|kasane|independent|any_finite_hue_is_an_angle distances_by_hand"
    "screen-gamut-slack|$C/lib.rs|s/(-1e-4..=1.0 + 1e-4)/(0.0..=1.0)/|kasane|independent|lightness_outside_0_to_1 the_gamut"
    "screen-gamut-high|$C/lib.rs|s/c: low, ..self/c: high, ..self/|kasane|independent|colors_that_are_not_finite lightness_outside_0_to_1 the_gamut"
    "screen-gamut-steps|$C/lib.rs|s/for _ in 0..24/for _ in 0..12/|kasane|vectors|a_grid_of_oklch oklch_to_colors"
    "screen-hue-turn|$C/lib.rs|s/if h < 360.0 { h } else { 0.0 }/h/|kasane|independent|hues_are_below_a_full_turn hues_that_are_not_finite"
    "screen-hue-infinite|$C/lib.rs|s/if !self.h.0.is_finite()/if self.h.0.is_nan()/|kasane|independent|hues_that_are_not_finite"
    "screen-hue-of-grey|$C/lib.rs|s/if v.c == 0.0 \&\& /if false \&\& /|kasane|independent|hues_that_are_not_finite"
    "hues-circle|$C/hue.rs|s/d.min(bins - d)/d/|kasane|independent|hues_counted_by_hand"
    "hues-turn|$C/hue.rs|s/ as usize % bins;/ as usize;/|kasane|independent|hues_counted_by_hand"
    "hues-order|$C/hue.rs|s/self.chroma\[b\].total_cmp(&self.chroma\[a\])/self.count[b].cmp(\&self.count[a])/|kasane|independent|hues_counted_by_hand hues_of_colors_that_are_not_finite"
    "hues-twice|$C/hue.rs|s/(2 \* each_side + 1).min(bins)/(2 * each_side + 1)/|kasane|independent|hues_counted_by_hand"
    "hues-share|$C/hue.rs|s/all.colors += 1;/all.colors += u64::from(color.c >= chromatic.min_chroma);/|kasane|independent|hues_counted_by_hand"
    "gradient-rounding|$C/wcag22.rs|s/= 0.5 \/ 255.0/= 0.0 \/ 255.0/|kasane|wcag22|ends_and_known_values the_range_contains_a_pixel_where_every_channel_is_rounded_down the_range_contains_the_drawn_gradient"
    "gradient-middle|$C/wcag22.rs|s/for _ in 0..60/for _ in 0..0/|kasane|wcag22|ends_and_known_values the_range_contains_the_drawn_gradient worst_contrasts_by_hand"
    "gradient-steps|$C/wcag22.rs|s/for _ in 0..60/for _ in 0..30/|kasane|wcag22|the_range_contains_a_pixel_where_every_channel_is_rounded_down"
    "gradient-side|$C/wcag22.rs|s/front.contrast_ratio(self.darkest)/front.contrast_ratio(self.lightest)/|kasane|wcag22|the_range_contains_the_drawn_gradient worst_contrasts_by_hand"
    "gradient-dark-text|$C/wcag22.rs|s/front.contrast_ratio(self.darkest)/1.0/|kasane|wcag22|worst_contrasts_by_hand"
    "reference-flare|$C/lib.rs|s/max(other.0) + 0.05/max(other.0) + 0.0500000000001/|kasane|reference|every_pair_of_colours whether_a_pair_reaches_a_limit"
    "reference-power|$C/lib.rs|s/powf(2.4)/powf(2.4000000000001)/|kasane|reference|the_light_of_each_step"
    "reference-table|$C/srgb_steps.rs|s/0.21586050011389915,/0.21586050011389918,/|kasane|reference|the_light_of_each_step"
    "reference-table-f32|$C/srgb_steps.rs|s/0.2158605,/0.21586052,/|kasane|reference|the_light_of_each_step"
    "reference-order|$C/lib.rs|s/(self.0.max(other.0) + 0.05)/(self.0 + 0.05)/|kasane|reference|contrast_follows_the_order whether_a_pair_reaches_a_limit"
    "over-round|$C/lib.rs|s/(1.0 - alpha) + 0.5).floor()/(1.0 - alpha)).floor()/|kasane|wcag22|ends_and_known_values"
    "exhaustive-chroma|$C/lib.rs|s/2.4285922050/2.4285922150/|kasane|exhaustive|every_colour_of_the_screen"
    "exhaustive-half|$C/lib.rs|s/(1.0 - alpha) + 0.5).floor()/(1.0 - alpha)).round_ties_even()/|kasane|exhaustive|a_half_of_a_mix_is_rounded_up"
    "screen-wgsl-oklab|$CG/from_oklab.wgsl|s/0.2158037573/0.2158037574/|kasane|wgsl|the_shaders_have_the_digits_of_the_rust"
    "screen-wgsl-curve|$CG/linear_to_srgb.wgsl|s/0.0031308/0.003131/|kasane|wgsl|the_shaders_have_the_digits_of_the_rust"
    "properties-circle|$C/hue.rs|s/d.min(bins - d)/d/|kasane|properties|turning_a_picture_turns_its_main_hues"
    "properties-gamut|$C/lib.rs|s/c: low, ..self/c: high, ..self/|kasane|properties|any_numbers_give_a_color into_the_gamut"
    "properties-hue|$C/lib.rs|s/if h < 0.0 { h + 360.0 }/if h < 0.0 { h }/|kasane|properties|any_numbers_give_a_color oklch_and_back"
    "properties-curve|$C/lib.rs|s/v <= 0.0031308/v <= 0.031308/|kasane|properties|the_curve_rises_and_comes_back"
    "properties-luminance|$C/lib.rs|s/0.0722 \* self.b/0.0 * self.b/|kasane|properties|luminance_rises_with_each_channel"
    "shader-name|$CG/luma.wgsl|s/fn luma(/fn lumen(/|kasane|shaders|every_function_validates_alone_and_from_the_package"
    "shader-syntax|$CG/oklab.wgsl|s/let r = pow/let r == pow/|kasane|shaders|every_function_validates_alone_and_from_the_package"
)

# name | file | sed expression | the test that must fail | the text its failure must contain
gpu_controls=(
    "gpu-color-oklab|$CG/oklab.wgsl|s/0.7936177850/0.7936277850/|colors_of_the_screen_agree_with_the_rust|beyond the tolerance: oklab"
    "gpu-color-back|$CG/from_oklab.wgsl|s/1.7076147010/1.7176147010/|colors_of_the_screen_agree_with_the_rust|beyond the tolerance: oklab"
    "gpu-color-luma|$CG/luma.wgsl|s/0.7152/0.7153/|colors_of_the_screen_agree_with_the_rust|beyond the tolerance: oklab"
    "gpu-color-cbrt-sign|$CG/oklab.wgsl|s/let r = pow/let r = -pow/|colors_of_the_screen_agree_with_the_rust|beyond the tolerance: oklab"
    "gpu-clamp-cones|$CG/oklab.wgsl|s/max(lms, vec3(0.0))/abs(lms)/|colors_outside_the_gamut_are_clamped|beyond the tolerance: clamped oklab"
    "gpu-clamp-back|$CG/from_oklab.wgsl|s/vec3(0.0));/vec3(-0.01));/|colors_outside_the_gamut_are_clamped|beyond the tolerance: clamped oklab"
    "gpu-curve-decode|$CG/srgb_to_linear.wgsl|s/vec3(2.4)/vec3(2.41)/|the_curve_of_srgb_agrees_with_the_rust|beyond the tolerance: decoding"
    "gpu-curve-encode|$CG/linear_to_srgb.wgsl|s/12.92 \* c/12.93 * c/|the_curve_of_srgb_agrees_with_the_rust|beyond the tolerance: decoding"
)

copy=target/negative/copy
logs=target/negative/logs
export CARGO_TARGET_DIR="$PWD/target/negative/build"
rm -rf "$copy" "$logs"
mkdir -p "$copy" "$logs"
cp -r Cargo.toml Cargo.lock crates docs test-vectors "$copy/"

failed=0
miss() {
    echo "negative control $1: $2 (see $logs/$1.txt)" >&2
    failed=1
}

# change NAME FILE EXPRESSION: changes the copy; restore FILE: puts the file back.
change() {
    sed "$3" "$2" > "$copy/$2"
    if cmp -s "$2" "$copy/$2"; then
        miss "$1" "the change did not apply"
        return 1
    fi
}
restore() { cp "$1" "$copy/$1"; }

cpu() {
    local line name file expr crate test want got
    for line in "${cpu_controls[@]}"; do
        IFS='|' read -r name file expr crate test want <<< "$line"
        change "$name" "$file" "$expr" || continue
        cargo test --locked --release --manifest-path "$copy/Cargo.toml" -p "$crate" --all-features \
            --test "$test" > "$logs/$name.txt" 2>&1 || true
        restore "$file"
        got=$(sed -nE 's/^test ([a-z0-9_:]+) .*FAILED$/\1/p' "$logs/$name.txt" | sort | tr '\n' ' ')
        if ! grep -q '^test result: ' "$logs/$name.txt"; then
            miss "$name" "the tests did not run"
        elif [ "${got% }" != "$want" ]; then
            miss "$name" "failing tests '${got% }', expected '$want'"
        else
            echo "negative control $name: detected ($want)"
        fi
    done
    echo "${#cpu_controls[@]} CPU negative controls"
}

gpu() {
    local line name file expr test want
    export VK_ICD_FILENAMES="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
    for line in "${gpu_controls[@]}"; do
        IFS='|' read -r name file expr test want <<< "$line"
        change "$name" "$file" "$expr" || continue
        cargo test --locked --release --manifest-path "$copy/Cargo.toml" -p kasane-gpu-check \
            --test gpu "$test" -- --exact > "$logs/$name.txt" 2>&1 || true
        restore "$file"
        if ! grep -q "^test $test .*FAILED$" "$logs/$name.txt"; then
            miss "$name" "$test did not fail"
        elif ! grep -qF -- "$want" "$logs/$name.txt"; then
            miss "$name" "the failure does not say '$want'"
        else
            echo "negative control $name: detected ($want)"
        fi
    done
    echo "${#gpu_controls[@]} GPU negative controls"
}

case "${1:-}" in
    cpu | gpu) "$1" ;;
    *) echo "usage: bash negative-controls.sh cpu|gpu" >&2; exit 2 ;;
esac
exit "$failed"
