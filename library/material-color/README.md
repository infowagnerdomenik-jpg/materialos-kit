# material-color

Material Color Utilities in Rust – the color system of Material 3 (HCT color space, tonal palettes, dynamic
color schemes for every variant and spec version 2021/2025/2026), rule for rule as in Google's
[material-color-utilities](https://github.com/material-foundation/material-color-utilities).

Part of MaterialOS Kit. Based on the Rust port [`material-colors`](https://github.com/Aiving/material-colors)
0.5.0 (MIT OR Apache-2.0, see `LICENSE-MIT` and `LICENSE-APACHE`). Reduced to what the kit needs:

- removed: image quantization and scoring (`quantize`, `score`, `image`), the theme builder (`theme`),
  color blending (`blend`), `serde`, the `no_std`/`libm` float backends and every third-party crate
  (also in the tests: `float_cmp` is replaced by `tests/support/approx.rs`);
- kept complete: the dynamic color rules of all variants and spec versions, because Google's code shares
  them across variants.

Tests: the original test suite plus `tests/google_tonal_spot.rs`, which checks Tonal Spot against the values
in Google's own tests (`fixed_dynamic_color_test.ts`).
