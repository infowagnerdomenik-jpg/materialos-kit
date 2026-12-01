# MaterialOS Kit

English: [README.md](README.md)

Die Bibliothek **M3E** (Material 3 Expressive) für alle MaterialOS-Apps – und die Katalog-App, in der sie entsteht.
Nur Rust und Qt: C++ nur, wo Qt es unbedingt verlangt, und dann so wenig wie möglich.

**Plattformen:** Linux, Windows, Android 14+ (API-Level 34). Ältere Android-Versionen werden nicht unterstützt.

```
library/              die Bibliothek M3E
  material-color/     Googles Farbsystem in Rust (HCT, Paletten, dynamische Farbe) – auf Basis von
                      material-colors 0.5.0 (MIT/Apache), auf das Nötige verschlankt, ohne fremde Pakete
  CMakeLists.txt      Teile anmelden (m3e_part) und in eine App einbauen (m3e_use)
  config/             m3e-config: liest die Einstellungen der App (TOML) und prüft sie gegen die Schemas
    schemas/          was eine App in config/ einstellen darf – Schlüssel, erlaubte Werte, Standards, Doku (en + de)
    example/          eine Beispiel-App-Konfiguration (config/ und icon/) mit jedem Schlüssel – nutzen auch die Tests
  native/             Rust-Kiste m3e: Cargo.toml listet alle Teile als Features (samt Abhängigkeiten);
                      build.rs bindet die mod.rs jedes Teils ein
  parts/<name>/       ein Teil komplett: mod.rs (Rust), Qt-Dateien (QML, Brücke), part.cmake
    app/              wer die App ist: Kennung, Name, Version (aus config/app.toml) – jede App hat ihn
    theme/            M3Theme: die System-Tokens, aus denen jeder Teil seine Werte nimmt – Eckenskala,
                      Rand der App, Zustandsebenen (Material 3 „sys“-Tokens)
    color/            M3Color: die 53 Farbrollen von Material 3 (Tonal Spot), System- oder eigene Farbe,
                      hell/dunkel, AMOLED – das Einzige, was der Nutzer ändern darf
    motion/           M3Motion, M3Spring: jede Bewegung ist eine Feder aus dem Bewegungsschema der App
                      (expressive oder standard); folgt der Animationsgeschwindigkeit des Systems
    interaction/      M3Interaction: Zustände, Zeiger/Touch/Tastatur, langes Drücken, Bedienungshilfen,
                      Ripple, Haptik – der Baustein, über den jedes Element bedient wird
    surface/          M3Surface: die Fläche jedes Elements – Farbrolle nach Kontrast zum Untergrund,
                      Inhaltsfarben, Schatten, Blur-Option, Rand, Zustandsebene, Ripples, Fokus
    shape/            M3Corners: Ecken einzeln – Stufe der Skala oder eigener px-Wert, animiert
    overlay/          Ebene eines Fensters für Pop-ups (Menüs): Fenster und Pop-ups finden sich darüber
    blur/             M3Blur: weichgezeichnete Ansicht dessen, was dahinter liegt – nur Option eines Elements
    menu/             M3Menu, M3MenuGroup, M3MenuItem, M3MenuDivider: Googles Expressive-Menü
    window/           Standardfenster M3Window: oben die Leiste, darunter die Hauptseite, in einem
                      gemeinsamen Rahmen mit runden Ecken (eckig, wenn es den Bildschirm füllt)
    title_bar/        eigene Fensterleiste M3TitleBar (ersetzt die des Systems): verschieben, Fensterknöpfe
                      je nach System, Einstellung und Schreibrichtung; die Knöpfe der App aus
                      config/title_bar.toml mit Überlaufmenü ⋮ (Googles App-Leisten-Regeln)
    icon_button/      M3IconButton: Googles Icon-Button – fünf Größen, drei Breiten, rund oder eckig,
                      standard/filled/tonal/outlined, Umschalter; Formwechsel beim Drücken
    tooltip/          M3Tooltip: kurzer Text nach längerem Zeigen
    language/         80 Sprachen: Sprache des Systems, Schreibrichtung, Texte über qsTr("key")
    icons/            M3Icon: Material Symbols Rounded (8608 Original-SVGs, umrandet + gefüllt,
                      Apache 2.0) – ins Programm kommen nur angemeldete
    typography/       M3Font: Google Sans Flex (SIL OFL 1.1) und Googles 15 Schrift-Rollen (+ betont)
app/                  die Katalog-App
  CMakeLists.txt      baut die Bibliothek in die App ein (m3e_use) – sonst ist dort nichts einzustellen
  config/             die Einstellungen der App (TOML):
    app.toml          Kennung, Name, Version, Icon
    parts.toml        die Teile, die die App nutzt
    icons.toml        Symbole, die die App selbst zeichnet (optional)
    title_bar.toml    die Knöpfe der Leiste: Textschlüssel und Symbol (optional)
    theme/shape.toml  Eckenskala und Rand der App (optional, Standard = Google)
    theme/color.toml  Standardfarben und was der Nutzer ändern darf (optional)
    theme/motion.toml Bewegungsschema und ob die Animationsgeschwindigkeit des Systems gilt (optional)
  languages/          eigene Texte der App, <tag>.txt mit Schlüsseln app.… (optional)
  icon/               das Icon der App (SVGs im Raster adaptiver Icons, siehe unten)
tools/
  install-linux.sh    App bauen und ins eigene Startmenü eintragen (ohne root; --remove)
  build-android.sh    APK bauen (arm64, Android 14+, Debug-Schlüssel) → target/
  native/             Rust-Teil der App (die einzige statische Rust-Bibliothek im Programm)
  main.cpp, Main.qml  Start; Fenster mit Leiste und Hauptseite
  TitleBar.qml        die Leiste der App – nur die Aktionen ihrer Knöpfe (onTriggered)
  MainPage.qml        die Hauptseite der App
.qmllint.ini          QML-Prüfung: jede Warnung lässt den Build scheitern
```

## Wohin es geht

Das Kit steht ganz am Anfang. Die großen Linien – Ideen, keine Versprechen:

- **Jede Komponente von Material 3 Expressive**, jede vollständig: Knöpfe und Knopfgruppen, Listen, Schalter,
  Schieberegler, Textfelder, Dialoge, Sheets, Navigation, Ladeanzeigen, Datums- und Zeitauswahl …
- **Formen, die sich verwandeln**: Googles 35 Expressive-Formen und der Wechsel zwischen ihnen, in Rust.
- **Seiten und Layouts**: Navigation mit Predictive Back, anpassungsfähige Layouts für jede Fenstergröße.
- **Beschrieben statt programmiert**: Seiten und Einstellungen als Beschreibung; das Verhalten bleibt in Rust.
  Die Design-Seite, die jede App bekommt, ist die erste davon.
- **Ein Element, eine Wahrheit**: die Qt-Brücke aus der Rust-Seite erzeugt.
- **Jede Plattform**: Linux-Pakete, ein Windows-Installer, später Apple; Teile von Dritten nach denselben
  Regeln wie die eigenen.
- **Bauen im Gespräch**: Die selbstbeschreibenden Teile lassen eine App interaktiv oder von einem KI-Agenten
  zusammenstellen.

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

Listen von Tabellen (`[[button]]`) werden Tabelle für Tabelle geprüft, mit Regeln über alle hinweg (keine zwei
Knöpfe am selben Platz, höchstens so viele je Seite). Textschlüssel müssen in den Sprachen stehen, Symbole in
Material Symbols – und jedes Symbol, das in der Konfiguration vorkommt, wird von selbst angemeldet.

Eine unbekannte Datei oder ein unbekannter Schlüssel ist ebenfalls ein Fehler. Zur Laufzeit wird nichts
gelesen: Der Build macht aus den Einstellungen CMake-Werte und Rust-Konstanten.

## Thema

Wie Material 3 hat die Bibliothek **System-Tokens** – eine Stelle für jede Design-Entscheidung. Teile haben
nie eigene Werte; sie fragen das Thema (`M3Theme` in QML, `theme` in Rust).

- **Form** (`config/theme/shape.toml`): Googles Eckenskala mit zehn Stufen – `none` (0), `extra_small` (4),
  `small` (8), `medium` (12), `large` (16), `large_increased` (20), `extra_large` (28), `extra_large_increased`
  (32), `extra_extra_large` (48), `full` (ganz rund). Die acht dazwischen lassen sich für die ganze App ändern.
  `none` und `full` stehen fest.
- **Rand der App:** der äußerste Eckenradius. Mit `automatic = true` (Standard) ist es der Eckenradius des
  Geräts, wo das System einen liefert (Android: die Bildschirmecken); sonst die Stufe aus `edge` (Standard
  `large_increased`). Die Ecken des Fensters nutzen ihn. Elemente darin leiten ihre Ecken davon ab:
  innen = außen − Abstand (Googles optische Rundung).
- **Zustände:** Deckkraft der Zustandsebene nach Google – Hover 8 %, Fokus 10 %, gedrückt 10 %, gezogen 16 %,
  deaktivierter Inhalt 38 %. Der stärkste Zustand gilt; die Ebene hat die Farbe des Inhalts.

Beispiel: `edge = "extra_extra_large"` macht die Fensterecken 48 px groß; `medium = 14` ändert jedes Element,
das die Stufe `medium` nutzt.

## Farben

Jede Farbe kommt aus Googles dynamischem Farbsystem: eine Quellfarbe → 53 Farbrollen (`M3Color.surface`,
`M3Color.onSurfaceVariant`, `M3Color.primaryContainer`, …), Stil **Tonal Spot**, neueste Spezifikation (Google
nimmt für Tonal Spot 2025), auf jedem System gleich. Teile nutzen nur Rollen, nie feste Farben.

- **Quelle:** die Akzentfarbe des Systems (Linux: Desktop-Portal, KDE und GNOME; Windows: Systemakzent;
  Android folgt) oder die eigene Farbe der App. Graue Akzente werden zu Google-Blau, wie bei Android.
- **Hell/dunkel:** automatisch (folgt dem System), hell oder dunkel. **AMOLED** (Ergänzung von MaterialOS):
  reiner schwarzer Hintergrund im Dunkelmodus.
- Änderungen des Systems (Dunkelmodus, Akzentfarbe) gelten sofort, ohne Neustart.
- **Der Nutzer** darf nur die Farben ändern – Quelle, eigene Farbe, hell/dunkel, AMOLED – und nur, was
  `config/theme/color.toml` erlaubt (`allow_system`, `allow_custom`, `allow_amoled`, `presets`). Die Wahl wird
  im Datenordner der App gespeichert (`color.toml`, unter Linux z. B. `~/.local/share/<app id>/`).

## Bewegung

Jede Bewegung ist eine **Feder** (Material 3 Expressive). Die App wählt ihr **Bewegungsschema** einmal in
`config/theme/motion.toml` – `expressive` (Standard; schwingt etwas über und federt zurück) oder `standard`
(ruhiger). Ein Schema hat sechs Federn; ein Teil fragt nur nach **Tempo** (`Fast`, `Default`, `Slow`) und
**Art**: `Spatial` für Lage, Größe und Form (darf überschwingen), `Effects` für Farbe und Deckkraft (schwingt
nie über). Werte: Googles Bewegungs-Tokens (Jetpack Compose, Token-Version 41.1.19).

| Feder (Dämpfungsgrad / Steifigkeit) | Fast | Default | Slow |
|---|---|---|---|
| expressive, räumlich | 0,6 / 800 | 0,8 / 380 | 0,8 / 200 |
| standard, räumlich | 0,9 / 1400 | 0,9 / 700 | 0,9 / 300 |
| Effekte (beide) | 1 / 3800 | 1 / 1600 | 1 / 800 |

- **`M3Spring`** – ein Wert, der seinem Ziel folgt. Ein neues Ziel übernimmt den aktuellen Wert *und* die
  Geschwindigkeit; eine Bewegung, die mittendrin umkehrt, bleibt also weich. Rust löst die Feder exakt.

  ```qml
  M3Spring { id: size; target: pressed ? 48 : 40; speed: M3Motion.Fast }   // width: size.value
  ```

- **`M3Motion.easing(speed, kind)`** und **`M3Motion.duration(speed, kind)`** – dieselbe Feder als
  Easing-Kurve und Dauer für Qts eigene Animationen (Übergänge), aus der Ruhe heraus.
- **System:** Mit `follow_system = true` (Standard) folgt die App der Animationsgeschwindigkeit des Systems –
  Androids Animationsmaßstab, KDEs Animationsgeschwindigkeit – und schaltet Bewegung ab bei „Bewegung
  reduzieren“ / „Animationen aus“ (Desktop-Portal, GNOME, Windows, Android „Animationen entfernen“): Dann
  springt jede Bewegung sofort an ihr Ende. Änderungen gelten sofort.

## Leiste

Die Knöpfe der Leiste stehen in `config/title_bar.toml`; `TitleBar.qml` hängt nur die Aktionen an:

```toml
[[button]]
text = "app.menu"       # Textschlüssel: Hinweis, Screenreader, Eintrag im Überlaufmenü
icon = "menu"
side = "start"          # start | end (Standard) | center (möglich, wird nicht verwendet)

[[button]]
text = "app.search"
icon = "search"
position = 1            # optional: Platz auf seiner Seite in Leserichtung; sonst Reihenfolge in der Datei
```

```qml
M3TitleBar { onTriggered: id => { if (id === "app.search") … } }   // id: der Textschlüssel oder `id`
```

Regeln wie in Googles App-Leiste (Compose `AppBarRow`): Knöpfe in Leserichtung (gespiegelt bei Sprachen von
rechts nach links); auf der Seite end höchstens 3 Plätze, der Überlaufknopf ⋮ mitgezählt – weitere Knöpfe und
Knöpfe, die nicht ins Fenster passen, wandern in sein Menü (die letzten zuerst). Start: höchstens 1. Die
Fensterknöpfe bleiben außen auf ihrer Seite, die Knöpfe der App rücken nach innen. 4 px vom Rand (Google), was
mit dem Rand der App (20) die optische Rundung der 32-px-Knöpfe ergibt. Der Build prüft Symbol, Textschlüssel in
allen 80 Sprachen, doppelt belegte Plätze und die Höchstzahlen.

## Grundbausteine

Elemente werden nur aus wenigen Grundbausteinen gebaut (Verträge: Notion, „Architektur & Technik“ →
„Grundbausteine“). Bisher fertig:

- **`M3Interaction`** füllt ein Element und übernimmt Zeiger, Touch, Tastatur (Leertaste, Enter), langes
  Drücken und Bedienungshilfen (Rolle, Name, Beschreibung, angehakt). Es liefert dem Element `hovered`,
  `pressed`, `focusVisible`, die Deckkraft der Zustandsebene (`stateLayer`) und die zu zeichnenden Ripples
  (`ripples`) sowie die Signale `activated` und `longPressed`. Rust entscheidet: den stärksten Zustand in
  Googles Reihenfolge, Fokus nur sichtbar, wenn er von der Tastatur kam, den Ripple (Googles Zeiten: 75 ms
  ein, 225 ms Wachsen, 150 ms aus), Haptik auf Android (Umschalter an/aus, langes Drücken, Auswahl,
  Bestätigen, Fehler).

```qml
M3Interaction { name: qsTr("app.save"); onActivated: … }
```

- **`M3Corners`**: die Ecken einer Form als Text – ein Wert für alle Ecken oder vier (oben links, oben rechts,
  unten rechts, unten links); ein Wert ist eine Stufe der Eckenskala (`large`, `full` …, folgt
  `config/theme/shape.toml`) oder ein eigener px-Wert (`12`). Rust löst ihn für die Größe auf (nie mehr als die
  halbe kürzere Seite) und meldet einen falschen Text im Protokoll; ein Wechsel läuft mit der Feder, die das
  Element nennt.

```qml
M3Corners { id: corners; shape: pressed ? "small" : "full"; width: w; height: h }
```

- **`M3Surface`**: die Fläche eines Elements. Sie findet ihren Untergrund (die Fläche darüber; ganz oben
  `surface` des Fensters; Pop-ups: angegeben) und wählt ihre Farbrolle aus unseren Farben: den Standard des
  Elements, wenn er sich genug abhebt, sonst die nächstkräftigere Rolle seiner Familie (Flächen: low → … →
  highest; Akzente: container → fixed dim → Akzent). Genug = mindestens der Kontrast von
  `surface_container_highest` auf `surface` im aktiven Schema; ein Schatten zählt nie. Eine hingeschriebene
  Rolle (`color: "…"`) gilt immer und warnt im Protokoll bei zu wenig Kontrast (`acceptLowContrast: true`,
  wenn gewollt). Sie gibt ihrem Inhalt `contentColor` und `contentVariantColor`, zeichnet Googles Schatten
  (`elevation`), die Form je Zustand (`shape`, `pressedShape` …), Rand, Zustandsebene und Ripples ihrer
  `interaction` und den Fokus – einen Ring (Googles Inset-Ring) nur mit Blur (`blur: true`).

```qml
M3Surface {
    defaultColor: "surface_container_highest"; shape: "large"; elevation: 2
    interaction: M3Interaction { name: qsTr("app.open") }
    M3Icon { name: "folder"; color: parent.contentColor }
}
```

## Schrift-Rollen und Erhöhung

- `M3Font.font(M3Font.BodyLarge)` liefert Googles Schrift-Rolle (15 Rollen, display large … label small:
  Größe, Zeilenhöhe, Laufweite, Gewicht aus Compose-Tokens); `M3Font.emphasized(…)` den betonten Stil;
  `M3Font.lineHeight(…)` die Zeilenhöhe (mit `lineHeightMode: Text.FixedHeight`).
- `M3Theme.shadows(level, width, height)` liefert Googles zwei Schatten einer Erhöhungsstufe 0 … 5 (0, 1, 3, 6,
  8, 12 dp): Schlüsselschatten (30 %) und Umgebungsschatten (15 %) mit Versatz, Weichheit und Ausdehnung (als
  Maßstab), aus Material Web; gezeichnet in der Farbrolle `shadow`.

## Menü

`M3Menu` ist Googles Expressive-Menü: Gruppen von Einträgen in einem Pop-up an einem Anker. Werte: Menü-Code
und Tokens aus Compose (siehe `parts/menu/mod.rs`).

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

- Gruppen bekommen ihre Ecken nach ihrer Lage (allein 16; erste/letzte außen rund, innen 8; Abstand 2);
  Einträge ebenso (12/4), ausgewählte füllen sich (secondary container) und werden rund.
- Einträge: Symbol vorne, Untertext, Text oder Symbol hinten; Aktionen, Kontrollkästchen (`checkable`) und
  Optionsfelder (`selectable`, eines je Gruppe). Ein Klick schließt das Menü (`keepOpen: true` hält es offen).
- Öffnet unter seinem Anker (`position`: `Below`, `Above`, `Start`, `End`; `offset`), weicht aus, wenn kein
  Platz ist, hält oben/unten 48 und seitlich 8 Abstand zum Fensterrand; wächst aus dem Anker (Googles Federn).
  Schließt bei Tipp daneben, Escape und Zurück; Pfeiltasten wechseln den Eintrag. Zu hoch: es scrollt.
- `style`: `Standard` oder `Vibrant` (tertiary). Am PC Googles Maße für die Maus, auf Android für Touch.
- **Blur** (`blur: true`) ist eine Option, nicht Googles Standard: Die Gruppen werden durchscheinend und
  zeigen den Hintergrund weichgezeichnet – darum kümmert sich das Menü. Transparenz → Blur → Glas sind
  verschiedene Dinge; Glas wird nie verwendet.

## Icon-Button

`M3IconButton` ist Googles Icon-Button, komplett fertig: Alles hat Googles Standard, eine App setzt nur, was
abweicht. Werte: Icon-Button-Tokens aus Jetpack Compose (Version 41.1.19), siehe Tabelle in
`parts/icon_button/mod.rs`.

```qml
M3IconButton { icon: "settings"; text: qsTr("app.settings"); onClicked: … }
M3IconButton { icon: "favorite"; text: qsTr("app.favorite"); style: M3IconButton.Tonal; toggle: true }
```

- `size`: `ExtraSmall` (32), `Small` (40, Standard), `Medium` (56), `Large` (96), `ExtraLarge` (136);
  `widthOption`: `Narrow`, `Uniform` (Standard), `Wide`; `shape`: `Round` (Standard) oder `Square`.
- `style`: `Standard` (nur Symbol), `Filled`, `Tonal`, `Outlined` – Farben sind Farbrollen, je Zustand.
- `toggle: true` schaltet bei jedem Klick ein und aus (`selected`, Signal `toggled`); ausgewählt tauscht
  rund ↔ eckig und füllt das Symbol.
- Gedrückt werden die Ecken eckiger (Google), mit der Feder „default, effects“. Jede Eckenstufe lässt sich je
  Knopf ersetzen: `corner`, `pressedCorner`, `selectedCorner` (eine Eckenstufe von `M3Theme`);
  `pressedCorner` = Stufe in Ruhe schaltet den Wechsel ab.
- `text` ist Hinweis und Name für Screenreader. Auf Touch-Geräten reagiert der Knopf auf mindestens 48 × 48,
  mit der Maus auf seine sichtbare Größe.
- Die Knöpfe der Leiste sind Icon-Buttons extra klein mit 18-px-Symbol (unsere Entscheidung; Google: 20).

## App-Icon

In `config/app.toml` nennt die App ihr Icon: SVGs im Raster adaptiver Android-Icons (108 × 108, sichtbarer Kreis
mit Radius 36 um die Mitte) – `icon`, `icon_foreground`, `icon_background` (Farbe) und `icon_monochrome`.
Alles Weitere macht `m3e-config` daraus:

- **Desktop:** ein rundes Icon (der Vordergrund auf einem echten Kreis in der Hintergrundfarbe, auf den sichtbaren
  Kreis zugeschnitten – ohne clipPath, den Plasma nicht beachtet). Das Fenster bekommt es in festen Größen
  (unter Wayland gibt Qt es als Bilder an den Compositor); `tools/install-linux.sh` legt es als
  `hicolor/scalable/apps/<id>.svg` neben `<id>.desktop` – die Desktop-Datei heißt wie die Kennung der App, wie die
  App es Qt mitteilt, damit KDE beides zusammenbringt.
- **Android:** adaptives Icon (Vordergrund, Hintergrund, einfarbige Ebene für eingefärbte Icons) als
  Vektorgrafiken, dazu das Icon auf dem Startbildschirm.

Nur einfache SVGs werden verstanden (`path`, `rect`, `circle` mit Füllung und Kontur); alles andere wird gemeldet.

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

## Lizenz

MIT (siehe [LICENSE](LICENSE)). Fremde Teile behalten ihre Lizenzen: Google Sans Flex (SIL OFL 1.1,
`library/parts/typography`), Material Symbols (Apache 2.0, `library/parts/icons`), material-color (MIT oder
Apache 2.0, `library/material-color`).

## Bauen

```sh
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/catalog
```
