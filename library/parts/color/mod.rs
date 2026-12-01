//! Color: the app's color roles (Material 3 dynamic color, style Tonal Spot), computed with material-color –
//! Google's color system rule for rule.
//!
//! Colors are the only thing the user may change. The developer sets the defaults and what the user may
//! change in `config/theme/color.toml`; the user's choice is stored in the app's data folder
//! (`color.toml`). The system provides whether it is dark and its accent color; everything else is decided
//! here. Source: https://m3.material.io/styles/color/system/how-the-system-works

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use m3e_config::toml::{self, Value};
use material_color::color::Rgb;
use material_color::dynamic_color::{DynamicScheme, Platform, Role, SpecVersion};
use material_color::hct::Hct;
use material_color::scheme::variant::SchemeTonalSpot;

// every key of the configuration file; a part uses the ones it needs
#[allow(dead_code)]
mod config {
    include!(concat!(env!("OUT_DIR"), "/config/theme/color.rs"));
}

/// The roles handed to QML: Google's color tokens (`sys.color.*`), without the internal palette key colors.
pub const ROLES: [Role; 53] = [
    Role::Background,
    Role::OnBackground,
    Role::Surface,
    Role::SurfaceDim,
    Role::SurfaceBright,
    Role::SurfaceContainerLowest,
    Role::SurfaceContainerLow,
    Role::SurfaceContainer,
    Role::SurfaceContainerHigh,
    Role::SurfaceContainerHighest,
    Role::OnSurface,
    Role::SurfaceVariant,
    Role::OnSurfaceVariant,
    Role::InverseSurface,
    Role::InverseOnSurface,
    Role::Outline,
    Role::OutlineVariant,
    Role::Shadow,
    Role::Scrim,
    Role::SurfaceTint,
    Role::Primary,
    Role::PrimaryDim,
    Role::OnPrimary,
    Role::PrimaryContainer,
    Role::OnPrimaryContainer,
    Role::InversePrimary,
    Role::Secondary,
    Role::SecondaryDim,
    Role::OnSecondary,
    Role::SecondaryContainer,
    Role::OnSecondaryContainer,
    Role::Tertiary,
    Role::TertiaryDim,
    Role::OnTertiary,
    Role::TertiaryContainer,
    Role::OnTertiaryContainer,
    Role::Error,
    Role::ErrorDim,
    Role::OnError,
    Role::ErrorContainer,
    Role::OnErrorContainer,
    Role::PrimaryFixed,
    Role::PrimaryFixedDim,
    Role::OnPrimaryFixed,
    Role::OnPrimaryFixedVariant,
    Role::SecondaryFixed,
    Role::SecondaryFixedDim,
    Role::OnSecondaryFixed,
    Role::OnSecondaryFixedVariant,
    Role::TertiaryFixed,
    Role::TertiaryFixedDim,
    Role::OnTertiaryFixed,
    Role::OnTertiaryFixedVariant,
];

/// Where the source color comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    System = 0,
    Manual = 1,
}

/// Light, dark, or as the system.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Brightness {
    Automatic = 0,
    Light = 1,
    Dark = 2,
}

/// The user's choice (defaults from the configuration).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub source: Source,
    /// 0xRRGGBB
    pub seed: u32,
    pub brightness: Brightness,
    pub amoled: bool,
}

/// What the system says.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct System {
    pub dark: bool,
    /// Accent color 0xRRGGBB, if the system has one.
    pub accent: Option<u32>,
    /// Contrast set in the system, −1 … 1 (Android 14+: UiModeManager.getContrast; elsewhere 0).
    pub contrast: f64,
    /// Android 14+: the system's own color roles (Material You), light and dark, in the order of `ROLES`.
    pub android: Option<AndroidColors>,
}

/// The system's color roles on Android (0xAARRGGBB; `None` where Android has no such role).
#[derive(Clone, PartialEq, Debug)]
pub struct AndroidColors {
    pub light: [Option<u32>; ROLES.len()],
    pub dark: [Option<u32>; ROLES.len()],
    /// The key color of the system's primary palette (0xRRGGBB), the source of the system's scheme.
    pub key: Option<u32>,
}

/// Name of Android's color resource for a role (`android.R.color.*`, API 34): `system_<role>_light` /
/// `_dark`; the fixed roles have one value for both (`system_primary_fixed`).
/// Source: https://developer.android.com/reference/android/R.color
pub fn android_resource(role: Role, dark: bool) -> String {
    let name = role.name();
    if name.contains("fixed") { format!("system_{name}") } else { format!("system_{name}_{}", if dark { "dark" } else { "light" }) }
}

fn parse_color(text: &str) -> Option<u32> {
    text.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok())
}

fn format_color(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0xFF_FFFF)
}

/// The presets of the configuration as 0xRRGGBB.
pub fn presets() -> Vec<u32> {
    config::PRESETS.iter().filter_map(|c| parse_color(c)).collect()
}

impl Settings {
    /// The developer's defaults.
    pub fn defaults() -> Settings {
        Settings {
            source: if config::SOURCE == "manual" { Source::Manual } else { Source::System },
            seed: parse_color(config::SEED).unwrap_or(0x0B57D0),
            brightness: match config::BRIGHTNESS {
                "light" => Brightness::Light,
                "dark" => Brightness::Dark,
                _ => Brightness::Automatic,
            },
            amoled: config::AMOLED,
        }
    }

    /// Only what the configuration allows: no system colors, own colors or AMOLED if not allowed.
    pub fn allowed(self) -> Settings {
        let defaults = Settings::defaults();
        let mut s = self;
        if s.source == Source::System && !config::ALLOW_SYSTEM {
            s.source = Source::Manual;
        }
        if !config::ALLOW_CUSTOM && s.seed != defaults.seed && !presets().contains(&s.seed) {
            s.seed = defaults.seed;
        }
        if !config::ALLOW_AMOLED {
            s.amoled = defaults.amoled && s.amoled;
        }
        s
    }

    /// Reads the user's choice from `color.toml` (missing or broken: defaults; unknown values are ignored).
    pub fn load(path: &Path) -> Settings {
        let mut s = Settings::defaults();
        let Ok(text) = std::fs::read_to_string(path) else { return s };
        let Ok(table) = toml::parse(&text) else { return s };
        if let Some(Value::String(v)) = table.get("source") {
            s.source = match v.as_str() {
                "manual" => Source::Manual,
                "system" => Source::System,
                _ => s.source,
            };
        }
        if let Some(seed) = table.get("seed").and_then(|v| if let Value::String(t) = v { parse_color(t) } else { None }) {
            s.seed = seed;
        }
        if let Some(Value::String(v)) = table.get("brightness") {
            s.brightness = match v.as_str() {
                "automatic" => Brightness::Automatic,
                "light" => Brightness::Light,
                "dark" => Brightness::Dark,
                _ => s.brightness,
            };
        }
        if let Some(Value::Boolean(b)) = table.get("amoled") {
            s.amoled = *b;
        }
        s.allowed()
    }

    pub fn to_toml(self) -> String {
        format!(
            "# The user's color choice (written by the app).\nsource = \"{}\"\nseed = \"{}\"\nbrightness = \"{}\"\namoled = {}\n",
            match self.source {
                Source::System => "system",
                Source::Manual => "manual",
            },
            format_color(self.seed),
            match self.brightness {
                Brightness::Automatic => "automatic",
                Brightness::Light => "light",
                Brightness::Dark => "dark",
            },
            self.amoled
        )
    }

    /// Saves safely: first into a side file, then renamed (never half a file).
    pub fn save(self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let temp = path.with_extension("toml.new");
        if std::fs::write(&temp, self.to_toml()).is_ok() {
            let _ = std::fs::rename(&temp, path);
        }
    }
}

/// Dark? From the setting, or from the system when automatic.
pub fn is_dark(settings: Settings, system: &System) -> bool {
    match settings.brightness {
        Brightness::Automatic => system.dark,
        Brightness::Light => false,
        Brightness::Dark => true,
    }
}

/// Google blue: replaces (nearly) grey system colors, as Android does (AOSP `ColorScheme`).
const GOOGLE_BLUE: u32 = 0x1B6EF3;

/// The source color that applies: the system's key color or accent (if chosen and available), else the
/// user's color.
pub fn source_color(settings: Settings, system: &System) -> u32 {
    let system_color = system.android.as_ref().and_then(|a| a.key).or(system.accent);
    match (settings.source, system_color) {
        (Source::System, Some(accent)) => {
            if Hct::new(Rgb::from_u32(accent)).get_chroma() < 5.0 { GOOGLE_BLUE } else { accent }
        }
        _ => settings.seed,
    }
}

/// The scheme: Tonal Spot, newest spec (Google uses 2025 for Tonal Spot), phone platform everywhere – the
/// app looks the same on every system.
pub fn scheme(seed: u32, dark: bool, contrast: f64) -> DynamicScheme {
    SchemeTonalSpot::with_spec(Hct::new(Rgb::from_u32(seed)), dark, Some(contrast.clamp(-1.0, 1.0)), SpecVersion::Spec2026, Platform::Phone)
        .scheme
}

/// All roles as 0xAARRGGBB, in the order of `ROLES`. With the system's colors on Android, Android's own
/// roles take precedence (they are the system's scheme); roles Android lacks are computed from its key color.
/// With AMOLED in dark mode the background is black.
pub fn roles(settings: Settings, system: &System) -> [u32; ROLES.len()] {
    let dark = is_dark(settings, system);
    let scheme = scheme(source_color(settings, system), dark, system.contrast);
    let mut out = ROLES.map(|role| {
        let c = role.color();
        let rgb = c.get_rgb(&scheme);
        (u32::from(c.get_alpha(&scheme)) << 24) | (u32::from(rgb.red) << 16) | (u32::from(rgb.green) << 8) | u32::from(rgb.blue)
    });
    if let (Source::System, Some(android)) = (settings.source, &system.android) {
        let values = if dark { &android.dark } else { &android.light };
        for (slot, value) in out.iter_mut().zip(values) {
            if let Some(v) = value {
                *slot = *v;
            }
        }
    }
    if settings.amoled && dark {
        amoled(&mut out);
    }
    out
}

/// Extra dark (MaterialOS, not Material 3): surfaces black, containers a step darker (mixed with black).
fn amoled(roles: &mut [u32; ROLES.len()]) {
    const BLACK: u32 = 0xFF00_0000;
    let index = |role: Role| ROLES.iter().position(|r| *r == role).expect("role");
    for role in [Role::Background, Role::Surface, Role::SurfaceDim, Role::SurfaceContainerLowest] {
        roles[index(role)] = BLACK;
    }
    for (role, share) in [
        (Role::SurfaceContainerLow, 0.55),
        (Role::SurfaceContainer, 0.7),
        (Role::SurfaceContainerHigh, 0.8),
        (Role::SurfaceContainerHighest, 0.85),
    ] {
        let i = index(role);
        roles[i] = mix(BLACK, roles[i], share);
    }
}

/// Mixes two colors (0xAARRGGBB) channel by channel; `t` 0 … 1.
fn mix(a: u32, b: u32, t: f64) -> u32 {
    let channel = |shift: u32| {
        let (x, y) = (f64::from((a >> shift) & 0xFF), f64::from((b >> shift) & 0xFF));
        ((x + (y - x) * t).round() as u32) << shift
    };
    channel(24) | channel(16) | channel(8) | channel(0)
}

// ── State of the running app ──

struct State {
    settings: Settings,
    system: System,
    file: Option<PathBuf>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = state();
    let s = guard.get_or_insert_with(|| State { settings: Settings::defaults(), system: System::default(), file: None });
    f(s)
}

/// The roles of the running app right now (0xAARRGGBB, order of `ROLES`) – for parts that compare colors,
/// e.g. the contrast of a surface to what it lies on.
pub fn current_roles() -> [u32; ROLES.len()] {
    with_state(|s| roles(s.settings, &s.system))
}

/// Index of a role in `ROLES` by its name (`surface_container_highest`); None if there is no such role.
pub fn role_index(name: &str) -> Option<usize> {
    ROLES.iter().position(|r| r.name() == name)
}

// ── C interface ──

/// Starts the colors: data folder of the app (UTF-8; empty = do not store) and what the system says.
///
/// # Safety
/// `dir` points to `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_start(dir: *const u8, len: usize, system: SystemC) {
    let dir = unsafe { std::str::from_utf8(std::slice::from_raw_parts(dir, len)) }.unwrap_or("");
    let file = (!dir.is_empty()).then(|| Path::new(dir).join("color.toml"));
    let settings = file.as_deref().map_or_else(Settings::defaults, Settings::load);
    *state() = Some(State { settings, system: system.apply(System::default()), file });
}

/// What the system says, for the bridge (`has_accent` = 0: no accent color).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemC {
    pub dark: bool,
    pub has_accent: bool,
    pub accent: u32,
}

impl SystemC {
    /// The desktop's values on top of what is known (Android's colors and the contrast stay).
    fn apply(self, base: System) -> System {
        System { dark: self.dark, accent: self.has_accent.then_some(self.accent & 0xFF_FFFF), ..base }
    }
}

/// The system changed (dark/light, accent color). True if the colors change.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_set_system(system: SystemC) -> bool {
    with_state(|s| {
        let before = roles(s.settings, &s.system);
        s.system = system.apply(s.system.clone());
        roles(s.settings, &s.system) != before
    })
}

/// Android 14+: the system's color roles (`light`/`dark`: `count` values in the order of `ROLES`, 0 = Android
/// has no such role), the key color of its primary palette (0 = none) and its contrast (−1 … 1).
/// True if the colors change.
///
/// # Safety
/// `light` and `dark` point to `count` values each.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_set_android(light: *const u32, dark: *const u32, count: usize, key: u32, contrast: f64) -> bool {
    let read = |ptr: *const u32| {
        let values = unsafe { std::slice::from_raw_parts(ptr, count.min(ROLES.len())) };
        let mut out = [None; ROLES.len()];
        for (slot, v) in out.iter_mut().zip(values) {
            *slot = (*v != 0).then_some(*v);
        }
        out
    };
    let android = AndroidColors { light: read(light), dark: read(dark), key: (key != 0).then_some(key & 0xFF_FFFF) };
    with_state(|s| {
        let before = roles(s.settings, &s.system);
        s.system.android = Some(android);
        s.system.contrast = if contrast.is_finite() { contrast.clamp(-1.0, 1.0) } else { 0.0 };
        roles(s.settings, &s.system) != before
    })
}

/// Name of Android's color resource for the role at `index` of `ROLES` (UTF-8 into `buf`, returns the length;
/// 0 for an unknown index). The bridge asks Android for exactly these.
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_android_resource(index: usize, dark: bool, buf: *mut u8, cap: usize) -> usize {
    let Some(role) = ROLES.get(index) else { return 0 };
    let name = android_resource(*role, dark);
    let n = name.len().min(cap);
    unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), buf, n) };
    name.len()
}

/// All roles (0xAARRGGBB) in the order of `ROLES` into `out` (room for `ROLES.len()`).
///
/// # Safety
/// `out` has room for `count` values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_roles(out: *mut u32, count: usize) {
    let values = with_state(|s| roles(s.settings, &s.system));
    let n = count.min(values.len());
    unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), out, n) };
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_dark() -> bool {
    with_state(|s| is_dark(s.settings, &s.system))
}

/// The user's choice, for the bridge.
#[repr(C)]
pub struct SettingsC {
    pub source: u32,
    pub seed: u32,
    pub brightness: u32,
    pub amoled: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_settings() -> SettingsC {
    with_state(|s| SettingsC {
        source: s.settings.source as u32,
        seed: s.settings.seed,
        brightness: s.settings.brightness as u32,
        amoled: s.settings.amoled,
    })
}

/// Changes the user's choice (only within what the configuration allows) and stores it. True if it changed.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_set_settings(settings: SettingsC) -> bool {
    let wanted = Settings {
        source: if settings.source == Source::Manual as u32 { Source::Manual } else { Source::System },
        seed: settings.seed & 0xFF_FFFF,
        brightness: match settings.brightness {
            1 => Brightness::Light,
            2 => Brightness::Dark,
            _ => Brightness::Automatic,
        },
        amoled: settings.amoled,
    }
    .allowed();
    with_state(|s| {
        if wanted == s.settings {
            return false;
        }
        s.settings = wanted;
        if let Some(file) = &s.file {
            wanted.save(file);
        }
        true
    })
}

/// What the user may change: allow_system, allow_custom, allow_amoled.
#[repr(C)]
pub struct AllowedC {
    pub system: bool,
    pub custom: bool,
    pub amoled: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_allowed() -> AllowedC {
    AllowedC { system: config::ALLOW_SYSTEM, custom: config::ALLOW_CUSTOM, amoled: config::ALLOW_AMOLED }
}

/// Presets (0xRRGGBB) into `out`; returns how many there are.
///
/// # Safety
/// `out` has room for `count` values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_presets(out: *mut u32, count: usize) -> usize {
    let p = presets();
    let n = count.min(p.len());
    unsafe { std::ptr::copy_nonoverlapping(p.as_ptr(), out, n) };
    p.len()
}

/// Accent color of the desktop portal: (r, g, b) each 0 … 1 → 0xRRGGBB; outside (the portal's "unset") →
/// false. Source: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html
///
/// # Safety
/// `out` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_color_accent_from_unit(r: f64, g: f64, b: f64, out: *mut u32) -> bool {
    if [r, g, b].iter().any(|x| !(0.0..=1.0).contains(x)) {
        return false;
    }
    let c = |x: f64| (x * 255.0).round() as u32;
    unsafe { *out = (c(r) << 16) | (c(g) << 8) | c(b) };
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(values: &[u32; ROLES.len()], r: Role) -> u32 {
        values[ROLES.iter().position(|x| *x == r).unwrap()]
    }

    #[test]
    fn defaults_from_example_configuration() {
        let d = Settings::defaults();
        assert_eq!(d, Settings { source: Source::System, seed: 0x0B57D0, brightness: Brightness::Automatic, amoled: false });
        assert_eq!(presets().len(), 8);
    }

    #[test]
    fn source_and_brightness() {
        let manual = Settings { source: Source::Manual, ..Settings::defaults() };
        let system = System { dark: true, accent: Some(0xFF0000), ..System::default() };
        assert_eq!(source_color(manual, &system), 0x0B57D0);
        assert_eq!(source_color(Settings::defaults(), &system), 0xFF0000);
        // no accent: the app's own color
        assert_eq!(source_color(Settings::defaults(), &System::default()), 0x0B57D0);
        // grey accent: Google blue, like Android
        assert_eq!(source_color(Settings::defaults(), &System { accent: Some(0x808080), ..System::default() }), GOOGLE_BLUE);
        assert!(is_dark(Settings::defaults(), &system));
        assert!(!is_dark(Settings { brightness: Brightness::Light, ..Settings::defaults() }, &system));
    }

    #[test]
    fn newest_spec_is_googles_2025_for_tonal_spot() {
        // Google (dynamic_scheme.ts, maybeFallbackSpecVersion): Tonal Spot asked for 2026 uses 2025
        for seed in [0x0B57D0, 0xFF0000, 0x34A853, 0x6750A4] {
            for dark in [false, true] {
                let ours = scheme(seed, dark, 0.0);
                let google = SchemeTonalSpot::with_spec(Hct::new(Rgb::from_u32(seed)), dark, Some(0.0), SpecVersion::Spec2025, Platform::Phone).scheme;
                for role in ROLES {
                    assert_eq!(role.color().get_rgb(&ours), role.color().get_rgb(&google), "{}", role.name());
                }
            }
        }
    }

    #[test]
    fn wiring_matches_googles_reference() {
        // Google's own values (fixed_dynamic_color_test.ts) are for spec 2021: same call, spec 2021
        let s = SchemeTonalSpot::with_spec(Hct::new(Rgb::from_u32(0xFF0000)), true, Some(0.0), SpecVersion::Spec2021, Platform::Phone).scheme;
        assert_eq!(Role::PrimaryFixed.color().get_rgb(&s), Rgb::from_u32(0xFFDAD4));
        assert_eq!(Role::OnTertiaryFixedVariant.color().get_rgb(&s), Rgb::from_u32(0x564419));
        let r = roles(Settings { source: Source::Manual, seed: 0xFF0000, brightness: Brightness::Dark, amoled: false }, &System::default());
        assert!(r.iter().all(|c| c >> 24 == 0xFF));
        assert_eq!(role(&r, Role::Surface), {
            let rgb = Role::Surface.color().get_rgb(&scheme(0xFF0000, true, 0.0));
            0xFF00_0000 | (u32::from(rgb.red) << 16) | (u32::from(rgb.green) << 8) | u32::from(rgb.blue)
        });
    }

    #[test]
    fn amoled_only_in_dark() {
        let dark = Settings { source: Source::Manual, brightness: Brightness::Dark, amoled: true, ..Settings::defaults() };
        assert_eq!(role(&roles(dark, &System::default()), Role::Surface), 0xFF00_0000);
        let light = Settings { brightness: Brightness::Light, ..dark };
        assert_ne!(role(&roles(light, &System::default()), Role::Surface), 0xFF00_0000);
    }

    #[test]
    fn android_roles_take_precedence() {
        let mut light = [None; ROLES.len()];
        light[ROLES.iter().position(|r| *r == Role::Primary).unwrap()] = Some(0xFF11_2233);
        let android = AndroidColors { light, dark: [None; ROLES.len()], key: Some(0x34A853) };
        let system = System { android: Some(android), ..System::default() };
        let light_system = Settings { brightness: Brightness::Light, ..Settings::defaults() };
        let r = roles(light_system, &system);
        assert_eq!(role(&r, Role::Primary), 0xFF11_2233);
        // the rest from Android's key color
        assert_eq!(source_color(light_system, &system), 0x34A853);
        // own color chosen: Android's roles do not apply
        let own = Settings { source: Source::Manual, ..light_system };
        assert_ne!(role(&roles(own, &system), Role::Primary), 0xFF11_2233);
        assert_eq!(android_resource(Role::OnPrimaryContainer, true), "system_on_primary_container_dark");
        assert_eq!(android_resource(Role::PrimaryFixedDim, false), "system_primary_fixed_dim");
    }

    #[test]
    fn settings_file_round_trip() {
        let s = Settings { source: Source::Manual, seed: 0x34A853, brightness: Brightness::Dark, amoled: true };
        let dir = std::env::temp_dir().join(format!("m3e-color-test-{}", std::process::id()));
        let file = dir.join("color.toml");
        s.save(&file);
        assert_eq!(Settings::load(&file), s);
        std::fs::write(&file, "seed = \"oops\"\nbrightness = \"purple\"\n").unwrap();
        assert_eq!(Settings::load(&file), Settings::defaults());
        let _ = std::fs::remove_dir_all(dir);
    }
}

