//! Tonal Spot against Google's own test values (material-color-utilities,
//! typescript/dynamiccolor/fixed_dynamic_color_test.ts, "fixed ARGB colors in non-monochrome schemes":
//! SchemeTonalSpot, source 0xFFFF0000, dark, contrast 0.0, default spec).

use material_color::color::Rgb;
use material_color::dynamic_color::MaterialDynamicColors as M;
use material_color::hct::Hct;
use material_color::scheme::variant::SchemeTonalSpot;

#[test]
fn fixed_colors_like_google() {
    let scheme = SchemeTonalSpot::new(Hct::new(Rgb::from_u32(0xFF0000)), true, Some(0.0)).scheme;
    let expected = [
        (M::primary_fixed(), 0xFFDAD4),
        (M::primary_fixed_dim(), 0xFFB4A8),
        (M::on_primary_fixed(), 0x3A0905),
        (M::on_primary_fixed_variant(), 0x73342A),
        (M::secondary_fixed(), 0xFFDAD4),
        (M::secondary_fixed_dim(), 0xE7BDB6),
        (M::on_secondary_fixed(), 0x2C1512),
        (M::on_secondary_fixed_variant(), 0x5D3F3B),
        (M::tertiary_fixed(), 0xFBDFA6),
        (M::tertiary_fixed_dim(), 0xDEC48C),
        (M::on_tertiary_fixed(), 0x251A00),
        (M::on_tertiary_fixed_variant(), 0x564419),
    ];
    for (color, want) in expected {
        let got = color.get_rgb(&scheme);
        assert_eq!(got, Rgb::from_u32(want), "{} differs from Google", color.name());
    }
}
