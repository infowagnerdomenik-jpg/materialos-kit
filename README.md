# MaterialOS Baukasten

Deutsch: [README.de.md](README.de.md)

The **M3E** library (Material 3 Expressive) for all MaterialOS apps – and the app it is developed in.
Only Rust and Qt: C++ only where Qt strictly requires it, and then as little as possible.

**Platforms:** Linux, Windows, Android 14+ (API level 34). Older Android versions are not supported.

```
library/              the M3E library
  CMakeLists.txt      register parts (m3e_part) and build them into an app (m3e_use)
  native/             Rust crate m3e: Cargo.toml lists all parts as features (with their dependencies);
                      build.rs includes the mod.rs of every part
  parts/<name>/       one part, complete: mod.rs (Rust), Qt files (QML, bridge), part.cmake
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
app/                  the Baukasten app
  CMakeLists.txt      names the parts (m3e_use … PARTS), its own icons (ICONS) and its own texts
                      (LANGUAGES: directory with <tag>.txt, keys app.…) the app needs
  native/             Rust side of the app (the only static Rust library in the program)
  main.cpp, Main.qml  startup; window with title bar and main page
  TitleBar.qml        the app's title bar – this is where it is configured
  MainPage.qml        the app's main page
.qmllint.ini          QML check: every warning fails the build
```

## How an app gets only what it needs

The app names its parts in **one** place (`m3e_use` in `app/CMakeLists.txt`). The build selects from that:

- **Rust:** only the features of these parts (`--features m3e/<part>`); everything else is not compiled.
- **Qt:** a QML module `M3E` made only of the files of these parts.
- **Icons:** only those registered by the app (`ICONS` in `m3e_use`) and its parts (`ICONS` in
  `part.cmake`); an unknown name fails the build.
- **Texts:** every part brings its own (`parts/<name>/languages/<tag>.txt`, keys `<name>.…`), the app its own
  (`LANGUAGES`). Every directory must contain all 80 languages and exactly the keys of the English file,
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
build/app/baukasten
```
