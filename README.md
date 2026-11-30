# MaterialOS Kit

Deutsch: [README.de.md](README.de.md)

The **M3E** library (Material 3 Expressive) for all MaterialOS apps – and the catalog app it is developed in.
Only Rust and Qt: C++ only where Qt strictly requires it, and then as little as possible.

**Platforms:** Linux, Windows, Android 14+ (API level 34). Older Android versions are not supported.

```
library/              the M3E library
  CMakeLists.txt      register parts (m3e_part) and build them into an app (m3e_use)
  config/             m3e-config: reads the app's configuration (TOML) and checks it against the schemas
    schemas/          what an app may set in config/ – keys, allowed values, defaults, docs (en + de)
  native/             Rust crate m3e: Cargo.toml lists all parts as features (with their dependencies);
                      build.rs includes the mod.rs of every part
  parts/<name>/       one part, complete: mod.rs (Rust), Qt files (QML, bridge), part.cmake
    app/              who the app is: id, name, version (from config/app.toml) – every app has it
    window/           standard window M3Window: title bar on top, main page below, in a shared frame
                      with round corners (square when it fills the screen)
    title_bar/        the app's own title bar M3TitleBar (replaces the system's): moving, window buttons
                      by system, setting and writing direction; buttons with hover circle, tooltip and
                      accessible name (M3TitleBarButton)
    tooltip/          M3Tooltip: a short text after hovering for a while
    language/         80 languages: system language, writing direction, texts via qsTr("key")
    icons/            M3Icon: Material Symbols Rounded (8608 original SVGs, outlined + filled,
                      Apache 2.0) – only registered icons go into the program
    typography/       M3Font: Google Sans Flex (SIL OFL 1.1)
app/                  the catalog app
  CMakeLists.txt      builds the library into the app (m3e_use) – nothing else to set there
  config/             the app's configuration (TOML):
    app.toml          id, name, version
    parts.toml        the parts the app uses
    icons.toml        icons the app draws itself (optional)
  languages/          the app's own texts, <tag>.txt with keys app.… (optional)
  native/             Rust side of the app (the only static Rust library in the program)
  main.cpp, Main.qml  startup; window with title bar and main page
  TitleBar.qml        the app's title bar – this is where it is configured
  MainPage.qml        the app's main page
.qmllint.ini          QML check: every warning fails the build
```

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

An unknown file or key is a mistake too. Nothing is read at run time: the build turns the configuration
into CMake values and Rust constants.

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

## Building

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/catalog
```
