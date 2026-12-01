# MaterialOS Kit

Deutsch: [README.de.md](README.de.md)

The **M3E** library (Material 3 Expressive) for all MaterialOS apps – and the catalog app it is developed in.
Only Rust and Qt: C++ only where Qt strictly requires it, and then as little as possible.

**Platforms:** Linux, Windows, Android 14+ (API level 34). Older Android versions are not supported.

```
library/              the M3E library
  material-color/     Google's color system in Rust (HCT, palettes, dynamic color) – based on
                      material-colors 0.5.0 (MIT/Apache), reduced to what the kit needs, no third-party crates
  CMakeLists.txt      register parts (m3e_part) and build them into an app (m3e_use)
  config/             m3e-config: reads the app's configuration (TOML) and checks it against the schemas
    schemas/          what an app may set in config/ – keys, allowed values, defaults, docs (en + de)
    example/          an example app configuration (config/ and icon/) with every key – also used by the tests
  native/             Rust crate m3e: Cargo.toml lists all parts as features (with their dependencies);
                      build.rs includes the mod.rs of every part
  parts/<name>/       one part, complete: mod.rs (Rust), Qt files (QML, bridge), part.cmake
    app/              who the app is: id, name, version (from config/app.toml) – every app has it
    theme/            M3Theme: the system tokens every part takes its values from – corner scale,
                      edge of the app, state layers (Material 3 "sys" tokens)
    color/            M3Color: the 53 color roles of Material 3 (Tonal Spot), system or own color,
                      light/dark, AMOLED – the only thing the user may change
    motion/           M3Motion, M3Spring: every movement is a spring of the app's motion scheme
                      (expressive or standard); follows the system's animation speed
    interaction/      M3Interaction: states, pointer/touch/keyboard, long press, accessibility, ripple,
                      haptic feedback – the building block every element uses for being operated
    surface/          M3Surface: the area of every element – color role by contrast to what it lies on,
                      content colors, shadows, blur option, outline, state layer, ripples, focus
    shape/            M3Corners: corners one by one – a style of the scale or own px, animated
    overlay/          a window's layer for pop-ups (menus): window and pop-ups find each other through it
    blur/             M3Blur: a softened view of what lies behind – only ever an option of an element
    menu/             M3Menu, M3MenuGroup, M3MenuItem, M3MenuDivider: Google's expressive menu
    window/           standard window M3Window: title bar on top, main page below, in a shared frame
                      with round corners (square when it fills the screen)
    title_bar/        the app's own title bar M3TitleBar (replaces the system's): moving, window buttons
                      by system, setting and writing direction; the app's buttons from config/title_bar.toml
                      with overflow menu ⋮ (Google's app bar rules); icon buttons extra small
    icon_button/      M3IconButton: Google's icon button – five sizes, three widths, round or square,
                      standard/filled/tonal/outlined, toggle; shape changes when pressed
    tooltip/          M3Tooltip: a short text after hovering for a while
    language/         80 languages: system language, writing direction, texts via qsTr("key")
    icons/            M3Icon: Material Symbols Rounded (8608 original SVGs, outlined + filled,
                      Apache 2.0) – only registered icons go into the program
    typography/       M3Font: Google Sans Flex (SIL OFL 1.1) and Google's 15 type roles (+ emphasized)
app/                  the catalog app
  CMakeLists.txt      builds the library into the app (m3e_use) – nothing else to set there
  config/             the app's configuration (TOML):
    app.toml          id, name, version, icon
    parts.toml        the parts the app uses
    icons.toml        icons the app draws itself (optional)
    title_bar.toml    the buttons of the title bar: text key and icon (optional)
    theme/shape.toml  corner radius scale and edge of the app (optional, defaults = Google)
    theme/color.toml  default colors and what the user may change (optional)
    theme/motion.toml motion scheme and whether to follow the system's animation speed (optional)
  languages/          the app's own texts, <tag>.txt with keys app.… (optional)
  icon/               the app's icon (SVGs on the adaptive icon grid, see below)
tools/
  install-linux.sh    build and add the app to your start menu (no root; --remove)
  build-android.sh    build the APK (arm64, Android 14+, debug key) → target/
  native/             Rust side of the app (the only static Rust library in the program)
  main.cpp, Main.qml  startup; window with title bar and main page
  TitleBar.qml        the app's title bar – only the actions of its buttons (onTriggered)
  MainPage.qml        the app's main page
.qmllint.ini          QML check: every warning fails the build
```

## Where it is going

The kit is at its very beginning. The big lines – ideas, not promises:

- **Every Material 3 Expressive component**, each one complete: buttons and button groups, lists, switches,
  sliders, text fields, dialogs, sheets, navigation, loading indicators, date and time pickers …
- **Shapes that morph**: Google's 35 expressive shapes and the change between them, in Rust.
- **Pages and layouts**: navigation with predictive back, adaptive layouts for every window size.
- **Described, not programmed**: pages and settings written as descriptions; behaviour stays in Rust. The
  design page every app gets is the first of them.
- **One element, one truth**: the Qt bridge generated from the Rust side.
- **Every platform**: Linux packages, a Windows installer, later Apple; parts from third parties, made by
  the same rules as the kit's own.
- **Built by talking**: the self-describing parts let an app be put together interactively or by an AI agent.

## Configuration

Everything an app sets lives in `app/config/` as TOML files – one file per concern. What may go into each
file is described by a schema in `library/config/schemas/` (keys, types, allowed values, defaults and
documentation in English and German). Whatever a file does not set keeps its default.

While CMake configures the app, `m3e-config` checks every file against its schema and reports **all**
mistakes at once, with file, line or key – and a suggestion for misspelled names:

```
config/app.toml: id: 'catalog' is not an id in reverse domain notation (e.g. de.materialos.Calculator)
config/icons.toml: icons: item 1: there is no icon 'histroy' – did you mean 'history'?
```

Lists of tables (`[[button]]`) are checked table by table, with rules across them (no two buttons at the
same place, at most so many per side). Text keys must exist in the languages, icons in Material Symbols – and
every icon named in the configuration is registered by itself.

An unknown file or key is a mistake too. Nothing is read at run time: the build turns the configuration
into CMake values and Rust constants.

## Theme

Like Material 3, the library has **system tokens** – one place for every design decision. Parts never keep
their own values; they ask the theme (`M3Theme` in QML, `theme` in Rust).

- **Shape** (`config/theme/shape.toml`): Google's corner radius scale with ten styles – `none` (0),
  `extra_small` (4), `small` (8), `medium` (12), `large` (16), `large_increased` (20), `extra_large` (28),
  `extra_large_increased` (32), `extra_extra_large` (48), `full` (fully round). The eight in between can be
  changed for the whole app. `none` and `full` are fixed.
- **Edge of the app:** the outermost corner radius. With `automatic = true` (default) it is the device's own
  corner radius where the system provides one (Android: the screen corners); otherwise the style set in
  `edge` (default `large_increased`). The window's corners use it. Elements inside derive their corners from
  it: inner = outer − padding (Google's optical roundness).
- **States:** state layer opacities from Google – hover 8 %, focus 10 %, pressed 10 %, dragged 16 %,
  disabled content 38 %. The strongest state applies; the layer uses the content's color.

Example: `edge = "extra_extra_large"` makes the window corners 48 px; `medium = 14` changes every element
that uses the style `medium`.

## Colors

Every color comes from Google's dynamic color system: one source color → 53 color roles (`M3Color.surface`,
`M3Color.onSurfaceVariant`, `M3Color.primaryContainer`, …), style **Tonal Spot**, newest spec (Google uses
2025 for Tonal Spot), the same on every system. Parts use roles only, never fixed colors.

- **Source:** the system's accent color (Linux: desktop portal, KDE and GNOME; Windows: system accent;
  Android follows) or the app's own color. Grey accents become Google blue, as on Android.
- **Light/dark:** automatic (follows the system), light or dark. **AMOLED** (MaterialOS addition): pure black
  background in dark mode.
- Changes of the system (dark mode, accent color) apply at once, without restarting.
- **The user** may change only the colors – source, own color, light/dark, AMOLED – and only what
  `config/theme/color.toml` allows (`allow_system`, `allow_custom`, `allow_amoled`, `presets`). The choice is
  stored in the app's data folder (`color.toml`, e.g. `~/.local/share/<app id>/` on Linux).

## Motion

Every movement is a **spring** (Material 3 Expressive). The app picks its **motion scheme** once in
`config/theme/motion.toml` – `expressive` (default; overshoots a little and bounces back) or `standard`
(calmer). A scheme has six springs; a part only asks for one by **speed** (`Fast`, `Default`, `Slow`) and
**kind**: `Spatial` for position, size and shape (may overshoot), `Effects` for color and opacity (never
overshoots). Values: Google's motion tokens (Jetpack Compose, token version 41.1.19).

| Spring (damping ratio / stiffness) | Fast | Default | Slow |
|---|---|---|---|
| expressive, spatial | 0.6 / 800 | 0.8 / 380 | 0.8 / 200 |
| standard, spatial | 0.9 / 1400 | 0.9 / 700 | 0.9 / 300 |
| effects (both) | 1 / 3800 | 1 / 1600 | 1 / 800 |

- **`M3Spring`** – a value that follows its target. A new target takes over the current value *and*
  velocity, so a motion that is reversed halfway stays smooth. Rust solves the spring exactly.

  ```qml
  M3Spring { id: size; target: pressed ? 48 : 40; speed: M3Motion.Fast }   // width: size.value
  ```

- **`M3Motion.easing(speed, kind)`** and **`M3Motion.duration(speed, kind)`** – the same spring as an easing
  curve and duration for Qt's own animations (transitions), starting at rest.
- **System:** with `follow_system = true` (default) the app follows the system's animation speed – Android's
  animator duration scale, KDE's animation speed – and turns motion off for "reduce motion" / "animations
  off" (desktop portal, GNOME, Windows, Android "remove animations"): then every motion jumps to its end.
  Changes apply at once.

## Title bar

The buttons of the title bar are set in `config/title_bar.toml`; `TitleBar.qml` only attaches the actions:

```toml
[[button]]
text = "app.menu"       # text key: tooltip, screen readers, item in the overflow menu
icon = "menu"
side = "start"          # start | end (default) | center (possible, not used)

[[button]]
text = "app.search"
icon = "search"
position = 1            # optional: place on its side, in reading order; else the order in the file
```

```qml
M3TitleBar { onTriggered: id => { if (id === "app.search") … } }   // id: the text key, or `id` if set
```

Rules as in Google's app bar (Compose `AppBarRow`): buttons in reading order (mirrored for right-to-left
languages); on the side end at most 3 places, the overflow button ⋮ included – further buttons, and buttons
that do not fit into the window, go into its menu (the last ones first). Start: at most 1. The window buttons
stay outermost on their side; the app's buttons follow inwards. 4 px from the edge (Google), which with the
edge of the app (20) gives the optical roundness of the 32 px buttons. The build checks icon, text key in all
80 languages, places used twice and the limits.

## Building blocks

Elements are built from a few building blocks only (contracts: Notion, "Architektur & Technik" →
"Grundbausteine"). Done so far:

- **`M3Interaction`** fills an element and handles pointer, touch, keyboard (Space, Enter), long press and
  accessibility (role, name, description, checked). It gives the element `hovered`, `pressed`,
  `focusVisible`, the state layer's opacity (`stateLayer`) and the ripples to draw (`ripples`), and the
  signals `activated` and `longPressed`. Rust decides: the strongest state in Google's order, the focus is
  shown only when it came from the keyboard, the ripple (Google's timing: 75 ms in, 225 ms growth, 150 ms
  out), haptic feedback on Android (toggles on/off, long press, choosing, confirm, reject).

```qml
M3Interaction { name: qsTr("app.save"); onActivated: … }
```

- **`M3Corners`**: the corners of a shape, written as text – one value for all corners or four (top-left,
  top-right, bottom-right, bottom-left); a value is a style of the corner scale (`large`, `full` …, follows
  `config/theme/shape.toml`) or own px (`12`). Rust resolves it for the size (never more than half the
  shorter side) and reports a wrong text in the log; a change moves on the spring the element names.

```qml
M3Corners { id: corners; shape: pressed ? "small" : "full"; width: w; height: h }
```

- **`M3Surface`**: the area of an element. It finds what it lies on (the surface above it; the window's
  `surface` at the top; pop-ups: given) and chooses its color role in our colors: the element's default if it
  stands out enough, otherwise the next stronger role of its family (surfaces: low → … → highest; accents:
  container → fixed dim → the accent). Enough = at least the contrast of `surface_container_highest` on
  `surface` in the scheme in use; a shadow never counts. A role written down (`color: "…"`) always applies and
  warns in the log if it stands out too little (`acceptLowContrast: true` when meant so). It gives its content
  `contentColor` and `contentVariantColor`, draws Google's shadows (`elevation`), the shape per state
  (`shape`, `pressedShape` …), outline, state layer and ripples of its `interaction`, and the focus – a ring
  (Google's inset ring) only when blurred (`blur: true`).

```qml
M3Surface {
    defaultColor: "surface_container_highest"; shape: "large"; elevation: 2
    interaction: M3Interaction { name: qsTr("app.open") }
    M3Icon { name: "folder"; color: parent.contentColor }
}
```

## Type roles and elevation

- `M3Font.font(M3Font.BodyLarge)` gives Google's type role (15 roles, display large … label small: size, line
  height, tracking, weight from Compose's type scale tokens); `M3Font.emphasized(…)` the emphasized style;
  `M3Font.lineHeight(…)` the line height (use with `lineHeightMode: Text.FixedHeight`).
- `M3Theme.shadows(level, width, height)` gives Google's two shadows of an elevation level 0 … 5 (0, 1, 3, 6,
  8, 12 dp): the key shadow (30 %) and the ambient shadow (15 %) with offset, blur and spread (as a scale),
  from Material Web; drawn in the color role `shadow`.

## Menu

`M3Menu` is Google's expressive menu: groups of items in a pop-up at an anchor. Values: Compose's menu code
and tokens (see `parts/menu/mod.rs`).

```qml
M3IconButton { id: more; icon: "more_vert"; text: qsTr("app.more"); onClicked: menu.toggle(more) }
M3Menu {
    id: menu
    M3MenuGroup {
        M3MenuItem { text: qsTr("app.copy"); icon: "content_copy"; trailingText: "Ctrl+C"; onClicked: … }
    }
    M3MenuGroup {
        label: qsTr("app.sort")
        M3MenuItem { text: qsTr("app.name"); selectable: true; selected: true }
        M3MenuItem { text: qsTr("app.hidden"); supportingText: qsTr("app.hidden_hint"); checkable: true }
    }
}
```

- Groups get their corners by their place (alone 16; first/last round outside, 8 inside; 2 apart); items
  likewise (12/4), selected items fill with the secondary container and become round.
- Items: icon in front, supporting text, text or icon behind; actions, check boxes (`checkable`) and radio
  buttons (`selectable`, one per group). A click closes the menu (`keepOpen: true` keeps it open).
- Opens below its anchor (`position`: `Below`, `Above`, `Start`, `End`; `offset`), flips when there is no
  room, keeps 48 above/below and 8 aside from the window's edge; grows from the anchor (Google's springs).
  Closes on a tap beside it, Escape and Back; arrow keys move between items. Too tall: it scrolls.
- `style`: `Standard` or `Vibrant` (tertiary). Desktop: Google's measures for the mouse; Android: for touch.
- **Blur** (`blur: true`) is an option, not Google's default: the groups become see-through and show the
  background softened – the menu takes care of it. Transparency → blur → glass are different things; glass is
  never used.

## Icon button

`M3IconButton` is Google's icon button, complete: everything has Google's default, an app sets only what
differs. Values: Jetpack Compose icon button tokens (version 41.1.19), see the table in `parts/icon_button/mod.rs`.

```qml
M3IconButton { icon: "settings"; text: qsTr("app.settings"); onClicked: … }
M3IconButton { icon: "favorite"; text: qsTr("app.favorite"); style: M3IconButton.Tonal; toggle: true }
```

- `size`: `ExtraSmall` (32), `Small` (40, default), `Medium` (56), `Large` (96), `ExtraLarge` (136);
  `widthOption`: `Narrow`, `Uniform` (default), `Wide`; `shape`: `Round` (default) or `Square`.
- `style`: `Standard` (icon only), `Filled`, `Tonal`, `Outlined` – colors are color roles, by state.
- `toggle: true` switches on and off with every click (`selected`, signal `toggled`); selected swaps
  round ↔ square and fills the icon.
- Pressed, the corners become more square (Google), on the spring "default, effects". Every corner style can
  be replaced per button: `corner`, `pressedCorner`, `selectedCorner` (an `M3Theme` corner style);
  `pressedCorner` = the style at rest turns the change off.
- `text` is the tooltip and the name for screen readers. On touch devices the button reacts on at least
  48 × 48; with a mouse on its visible size.
- The title bar's buttons are icon buttons extra small with an 18 px icon (our decision; Google: 20).

## App icon

In `config/app.toml` the app names its icon: SVGs on Android's adaptive icon grid (108 × 108, visible circle
of radius 36 around the center) – `icon`, `icon_foreground`, `icon_background` (color) and `icon_monochrome`.
`m3e-config` makes everything else from them:

- **Desktop:** a round icon (the foreground on a real circle in the background color, cut to the visible
  circle – no clipPath, which Plasma ignores). The window gets it in fixed sizes (under Wayland Qt hands it to
  the compositor as images); `tools/install-linux.sh` installs it as `hicolor/scalable/apps/<id>.svg` next to
  `<id>.desktop` – the desktop file is named after the app's id, as the app tells Qt, so KDE matches them.
- **Android:** adaptive icon (foreground, background, monochrome layer for themed icons) as vector drawables,
  and the icon on the start screen.

Only simple SVGs are understood (`path`, `rect`, `circle` with fill and stroke); anything else is reported.

## How an app gets only what it needs

The app names its parts in **one** place (`app/config/parts.toml`). The build selects from that:

- **Rust:** only the features of these parts (`--features m3e/<part>`); everything else is not compiled.
- **Qt:** a QML module `M3E` made only of the files of these parts.
- **Icons:** only those registered by the app (`config/icons.toml`) and its parts (`ICONS` in
  `part.cmake`); an unknown name fails the build.
- **Texts:** every part brings its own (`parts/<name>/languages/<tag>.txt`, keys `<name>.…`), the app its own
  (`app/languages/`). Every directory must contain all 80 languages and exactly the keys of the English file,
  otherwise the build fails.
- Parts a selected part needs (its list in `library/native/Cargo.toml`) are added automatically.
- If directories and features do not match, the build stops with a message. File names must be unique
  across all parts (Qt includes bridge files by name only).
- If the app uses a part it did not select, the build fails (Rust: function missing; QML: qmllint does
  not find the type).

## License

MIT (see [LICENSE](LICENSE)). Parts of others keep their licenses: Google Sans Flex (SIL OFL 1.1,
`library/parts/typography`), Material Symbols (Apache 2.0, `library/parts/icons`), material-color (MIT or
Apache 2.0, `library/material-color`).

## Building

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/catalog
```
