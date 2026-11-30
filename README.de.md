# MaterialOS Kit

English: [README.md](README.md)

Die Bibliothek **M3E** (Material 3 Expressive) für alle MaterialOS-Apps – und die Katalog-App, in der sie entsteht.
Nur Rust und Qt: C++ nur, wo Qt es unbedingt verlangt, und dann so wenig wie möglich.

**Plattformen:** Linux, Windows, Android 14+ (API-Level 34). Ältere Android-Versionen werden nicht unterstützt.

```
library/              die Bibliothek M3E
  CMakeLists.txt      Teile anmelden (m3e_part) und in eine App einbauen (m3e_use)
  config/             m3e-config: liest die Einstellungen der App (TOML) und prüft sie gegen die Schemas
    schemas/          was eine App in config/ einstellen darf – Schlüssel, erlaubte Werte, Standards, Doku (en + de)
  native/             Rust-Kiste m3e: Cargo.toml listet alle Teile als Features (samt Abhängigkeiten);
                      build.rs bindet die mod.rs jedes Teils ein
  parts/<name>/       ein Teil komplett: mod.rs (Rust), Qt-Dateien (QML, Brücke), part.cmake
    app/              wer die App ist: Kennung, Name, Version (aus config/app.toml) – jede App hat ihn
    window/           Standardfenster M3Window: oben die Leiste, darunter die Hauptseite, in einem
                      gemeinsamen Rahmen mit runden Ecken (eckig, wenn es den Bildschirm füllt)
    title_bar/        eigene Fensterleiste M3TitleBar (ersetzt die des Systems): verschieben, Fensterknöpfe
                      je nach System, Einstellung und Schreibrichtung; Knöpfe mit Hover-Kreis, Hinweis
                      und Namen für Bedienungshilfen (M3TitleBarButton)
    tooltip/          M3Tooltip: kurzer Text nach längerem Zeigen
    language/         80 Sprachen: Sprache des Systems, Schreibrichtung, Texte über qsTr("key")
    icons/            M3Icon: Material Symbols Rounded (8608 Original-SVGs, umrandet + gefüllt,
                      Apache 2.0) – ins Programm kommen nur angemeldete
    typography/       M3Font: Google Sans Flex (SIL OFL 1.1)
app/                  die Katalog-App
  CMakeLists.txt      baut die Bibliothek in die App ein (m3e_use) – sonst ist dort nichts einzustellen
  config/             die Einstellungen der App (TOML):
    app.toml          Kennung, Name, Version
    parts.toml        die Teile, die die App nutzt
    icons.toml        Symbole, die die App selbst zeichnet (optional)
  languages/          eigene Texte der App, <tag>.txt mit Schlüsseln app.… (optional)
  native/             Rust-Teil der App (die einzige statische Rust-Bibliothek im Programm)
  main.cpp, Main.qml  Start; Fenster mit Leiste und Hauptseite
  TitleBar.qml        die Leiste der App – hier wird sie eingestellt
  MainPage.qml        die Hauptseite der App
.qmllint.ini          QML-Prüfung: jede Warnung lässt den Build scheitern
```

## Einstellungen

Alles, was eine App einstellt, steht in `app/config/` als TOML-Dateien – eine Datei je Zuständigkeit. Was in
welche Datei darf, beschreibt ein Schema in `library/config/schemas/` (Schlüssel, Typen, erlaubte Werte,
Standards und Doku auf Englisch und Deutsch). Was eine Datei nicht setzt, behält seinen Standard.

Während CMake die App einrichtet, prüft `m3e-config` jede Datei gegen ihr Schema und meldet **alle** Fehler
auf einmal, mit Datei, Zeile oder Schlüssel – und einem Vorschlag bei falsch geschriebenen Namen:

```
config/app.toml: id: 'catalog' is not an id in reverse domain notation (e.g. de.materialos.Calculator)
config/icons.toml: icons: item 1: there is no icon 'histroy' – did you mean 'history'?
```

Eine unbekannte Datei oder ein unbekannter Schlüssel ist ebenfalls ein Fehler. Zur Laufzeit wird nichts
gelesen: Der Build macht aus den Einstellungen CMake-Werte und Rust-Konstanten.

## Wie eine App nur das bekommt, was sie braucht

Die App nennt ihre Teile an **einer** Stelle (`app/config/parts.toml`). Daraus wählt der Build:

- **Rust:** nur die Features dieser Teile (`--features m3e/<teil>`); alles andere wird nicht übersetzt.
- **Qt:** ein QML-Modul `M3E` nur aus den Dateien dieser Teile.
- **Symbole:** nur die, die die App (`config/icons.toml`) und ihre Teile (`ICONS` in `part.cmake`)
  anmelden; ein unbekannter Name lässt den Build scheitern.
- **Texte:** jeder Teil bringt seine mit (`parts/<name>/languages/<tag>.txt`, Schlüssel `<name>.…`), die App
  ihre eigenen (`app/languages/`). Jeder Ordner muss alle 80 Sprachen und genau die Schlüssel der englischen
  Datei haben, sonst scheitert der Build.
- Teile, die ein gewählter Teil braucht (seine Liste in `library/native/Cargo.toml`), kommen von selbst dazu.
- Passen Ordner und Features nicht zusammen, bricht der Build mit einer Meldung ab. Dateinamen müssen über
  alle Teile eindeutig sein (Qt bindet Brücken-Dateien nur über den Namen ein).
- Benutzt die App einen Teil, den sie nicht gewählt hat, scheitert der Build (Rust: Funktion fehlt;
  QML: qmllint findet den Typ nicht).

## Bauen

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/catalog
```
