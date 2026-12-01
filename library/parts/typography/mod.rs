//! Typography: Google Sans Flex (variable font, SIL OFL 1.1) and Google's 15 type roles with their
//! emphasized styles. The font file is in this directory and only goes into the program when the app selects
//! the part; it is loaded in QML (M3Font).
//!
//! Source: Jetpack Compose `TypeScaleTokens`, `TypefaceTokens`, `TypographyTokens` (token version 41.1.19);
//! https://m3.material.io/styles/typography/type-scale-tokens. Sizes, line heights and tracking in px (= sp).
//! Google still marks the emphasized styles as placeholders ("TODO update with the generated tokens").

/// The 15 type roles of Material 3, in the order of `M3Font` in QML.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    DisplayLarge = 0,
    DisplayMedium = 1,
    DisplaySmall = 2,
    HeadlineLarge = 3,
    HeadlineMedium = 4,
    HeadlineSmall = 5,
    TitleLarge = 6,
    TitleMedium = 7,
    TitleSmall = 8,
    BodyLarge = 9,
    BodyMedium = 10,
    BodySmall = 11,
    LabelLarge = 12,
    LabelMedium = 13,
    LabelSmall = 14,
}

impl Role {
    pub const ALL: [Role; 15] = [
        Role::DisplayLarge,
        Role::DisplayMedium,
        Role::DisplaySmall,
        Role::HeadlineLarge,
        Role::HeadlineMedium,
        Role::HeadlineSmall,
        Role::TitleLarge,
        Role::TitleMedium,
        Role::TitleSmall,
        Role::BodyLarge,
        Role::BodyMedium,
        Role::BodySmall,
        Role::LabelLarge,
        Role::LabelMedium,
        Role::LabelSmall,
    ];

    pub fn from_index(i: u32) -> Option<Role> {
        Role::ALL.get(i as usize).copied()
    }
}

/// `TypefaceTokens`: WeightRegular, WeightMedium, WeightBold.
pub const REGULAR: u32 = 400;
pub const MEDIUM: u32 = 500;
pub const BOLD: u32 = 700;

/// A text style: size, line height, tracking (letter spacing) in px, weight (100 … 900).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub size: f64,
    pub line_height: f64,
    pub tracking: f64,
    pub weight: u32,
}

const fn style(size: f64, line_height: f64, tracking: f64, weight: u32) -> Style {
    Style { size, line_height, tracking, weight }
}

/// `TypeScaleTokens.<Role>{Size,LineHeight,Tracking,Weight}`, in the order of `Role`.
const SCALE: [Style; 15] = [
    style(57.0, 64.0, -0.25, REGULAR),
    style(45.0, 52.0, 0.0, REGULAR),
    style(36.0, 44.0, 0.0, REGULAR),
    style(32.0, 40.0, 0.0, REGULAR),
    style(28.0, 36.0, 0.0, REGULAR),
    style(24.0, 32.0, 0.0, REGULAR),
    style(22.0, 28.0, 0.0, REGULAR),
    style(16.0, 24.0, 0.15, MEDIUM),
    style(14.0, 20.0, 0.1, MEDIUM),
    style(16.0, 24.0, 0.5, REGULAR),
    style(14.0, 20.0, 0.25, REGULAR),
    style(12.0, 16.0, 0.4, REGULAR),
    style(14.0, 20.0, 0.1, MEDIUM),
    style(12.0, 16.0, 0.5, MEDIUM),
    style(11.0, 16.0, 0.5, MEDIUM),
];

/// The style of a role; emphasized: same measures, heavier (`<Role>EmphasizedWeight`: regular → medium,
/// medium → bold).
pub fn style_of(role: Role, emphasized: bool) -> Style {
    let mut s = SCALE[role as usize];
    if emphasized {
        s.weight = if s.weight == REGULAR { MEDIUM } else { BOLD };
    }
    s
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_typography_style(role: u32, emphasized: bool) -> Style {
    style_of(Role::from_index(role).unwrap_or(Role::BodyMedium), emphasized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_type_scale() {
        assert_eq!(style_of(Role::BodyLarge, false), style(16.0, 24.0, 0.5, 400));
        assert_eq!(style_of(Role::LabelSmall, false), style(11.0, 16.0, 0.5, 500));
        assert_eq!(style_of(Role::DisplayLarge, false).tracking, -0.25);
        // emphasized: display … body regular → medium, title medium/small and labels medium → bold
        assert_eq!(style_of(Role::TitleLarge, true).weight, 500);
        assert_eq!(style_of(Role::BodyMedium, true).weight, 500);
        assert_eq!(style_of(Role::TitleMedium, true).weight, 700);
        assert_eq!(style_of(Role::LabelLarge, true), style(14.0, 20.0, 0.1, 700));
        assert_eq!(Role::from_index(14), Some(Role::LabelSmall));
    }
}
