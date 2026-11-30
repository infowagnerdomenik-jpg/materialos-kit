# MaterialOS Baukasten

Das Modul **M3E** (Material 3 Expressive) für alle MaterialOS-Apps – und die App, in der es entsteht.
Nur Rust und Qt: C++ nur, wo Qt es unbedingt verlangt, und dann so wenig wie möglich.

```
modul/                das Modul M3E
  CMakeLists.txt      Teile anmelden (m3e_part) und in eine App einbauen (m3e_use)
  native/             Rust-Kiste m3e: Cargo.toml listet alle Teile als Features (samt Abhängigkeiten);
                      build.rs bindet die mod.rs jedes Teils ein
  teile/<name>/       ein Teil komplett: mod.rs (Rust), Qt-Dateien (QML, Brücke), teil.cmake
    fenster/          Standardfenster M3Window: oben die Leiste, darunter die Hauptseite, in einem
                      gemeinsamen Rahmen mit runden Ecken (eckig, wenn es den Bildschirm füllt)
    leiste/           eigene Fensterleiste M3TitleBar (ersetzt die des Systems): verschieben,
                      Fensterknöpfe je nach System, Einstellung und Schreibrichtung; Knöpfe mit
                      Hover-Kreis, Hinweis und Namen für Bedienungshilfen (M3TitleBarButton)
    hinweis/          M3Tooltip: kurzer Text nach längerem Zeigen
    sprache/          80 Sprachen: Sprache des Systems, Schreibrichtung, Texte über qsTr("schlüssel")
    symbole/          M3Icon: Material Symbols Rounded (8608 Original-SVGs, umrandet + gefüllt,
                      Apache 2.0) – ins Programm kommen nur angemeldete
    schrift/          M3Font: Google Sans Flex (SIL OFL 1.1)
app/                  die Baukasten-App
  CMakeLists.txt      nennt die Teile (m3e_use … PARTS), eigene Symbole (SYMBOLS) und eigene Texte
                      (LANGUAGES: Ordner mit <tag>.txt, Schlüssel app.…), die die App braucht
  native/             Rust-Teil der App (die einzige statische Rust-Bibliothek im Programm)
  main.cpp, Main.qml  Start; Fenster mit Leiste und Hauptseite
  Leiste.qml          die Leiste der App – hier wird sie eingestellt
  Hauptseite.qml      die Hauptseite der App
.qmllint.ini          QML-Prüfung: jede Warnung lässt den Build scheitern
```

## Wie eine App nur das bekommt, was sie braucht

Die App nennt ihre Teile an **einer** Stelle (`m3e_use` in `app/CMakeLists.txt`). Daraus wählt der Build:

- **Rust:** nur die Features dieser Teile (`--features m3e/<teil>`); alles andere wird nicht übersetzt.
- **Qt:** ein QML-Modul `M3E` nur aus den Dateien dieser Teile.
- **Symbole:** nur die, die die App (`SYMBOLS` in `m3e_use`) und ihre Teile (`SYMBOLS` in `teil.cmake`)
  anmelden; ein unbekannter Name lässt den Build scheitern.
- **Texte:** jeder Teil bringt seine mit (`teile/<name>/sprachen/<tag>.txt`, Schlüssel `<name>.…`), die App
  ihre eigenen (`LANGUAGES`). Jede Datei muss alle 80 Sprachen und genau die Schlüssel der englischen haben,
  sonst scheitert der Build.
- Teile, die ein gewählter Teil braucht (seine Liste in `modul/native/Cargo.toml`), kommen von selbst dazu.
- Passen Ordner und Features nicht zusammen, bricht der Build mit einer Meldung ab. Dateinamen müssen über
  alle Teile eindeutig sein (Qt bindet Brücken-Dateien nur über den Namen ein).
- Benutzt die App einen Teil, den sie nicht gewählt hat, scheitert der Build (Rust: Funktion fehlt;
  QML: qmllint findet den Typ nicht).

## Bauen

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/baukasten
```
