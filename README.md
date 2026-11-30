# MaterialOS Baukasten

Das Modul **M3E** (Material 3 Expressive) für alle MaterialOS-Apps – und die App, in der es entsteht.
Nur Rust und Qt: C++ nur, wo Qt es unbedingt verlangt, und dann so wenig wie möglich.

```
modul/                das Modul M3E
  CMakeLists.txt      Teile anmelden (m3e_part) und in eine App einbauen (m3e_use)
  native/             Rust-Kiste m3e: Cargo.toml listet alle Teile als Features (samt Abhängigkeiten)
  teile/<name>/       ein Teil komplett: mod.rs (Rust), Qt-Dateien, teil.cmake (meldet die Qt-Dateien an)
    fenster/          Standardfenster M3Window – Grundlage jeder App (noch ohne Eigenschaften)
app/                  die Baukasten-App
  CMakeLists.txt      nennt die Teile, die die App braucht (m3e_use … PARTS)
  native/             Rust-Teil der App (die einzige statische Rust-Bibliothek im Programm)
  main.cpp, Main.qml  Start und Oberfläche
.qmllint.ini          QML-Prüfung: jede Warnung lässt den Build scheitern
```

## Wie eine App nur das bekommt, was sie braucht

Die App nennt ihre Teile an **einer** Stelle (`m3e_use` in `app/CMakeLists.txt`). Daraus wählt der Build:

- **Rust:** nur die Features dieser Teile (`--features m3e/<teil>`); alles andere wird nicht übersetzt.
- **Qt:** ein QML-Modul `M3E` nur aus den Dateien dieser Teile.
- Teile, die ein gewählter Teil braucht (seine Liste in `modul/native/Cargo.toml`), kommen von selbst dazu.
- Passen Ordner und Features nicht zusammen, bricht der Build mit einer Meldung ab.
- Benutzt die App einen Teil, den sie nicht gewählt hat, scheitert der Build (Rust: Funktion fehlt;
  QML: qmllint findet den Typ nicht).

## Bauen

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/baukasten
```
