# MaterialOS Kit – start here

M3E library (Material 3 Expressive) in Rust and Qt, plus the catalog app it is developed in.

## First step in every new session

1. Read the Notion page **Übergabe**: https://app.notion.com/p/42970dbb3987818e8811f640ca206931
   It has the current state, the next steps in order, open decisions and the task view
   „Übergabe-Aufgaben“ (Aufgaben database, Schlagwort = Übergabe, sorted by Reihenfolge).
2. Read only what the next step needs (Architektur & Technik, open Entscheidungen) – not everything.
3. At the end of the session: update the Übergabe page, the „Wo wir stehen“ box on the
   main page „MaterialOS Kit“, and the tasks (tick done ones, tag the next ones with Schlagwort
   Übergabe and Reihenfolge, link the Roadmap step).

Notion is the shared memory of both Claude accounts. All concrete to-dos go into the
Aufgaben database, never only into pages.

## Rules

- Only Rust and Qt. Logic in Rust; C++ only as a thin Qt bridge. No third-party libraries, no permissions.
- Everything in English (code, names, docs; README.de.md is the German copy). Names follow Google.
- Google's spec is the yardstick: check every rule against it and cite the source in the code.
  But we stay independent – we do not follow Google everywhere.
- Elements are finished completely. „Alles kann, nichts muss“.
- Order and tidiness above speed.
- Android 14+ only. Build Android only when the step is about Android; upload nothing
  (no GitHub, no Drive) unless the user asks.
- Never delete anything in Material OS without the user's permission.
- Do not ask needless questions; decide sensibly and say so.

## Build and test

```bash
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$HOME/Qt/6.12.1/gcc_64
cmake --build build
build/app/catalog
```

- Cargo tests with `CARGO_TARGET_DIR=build/test-target` (not `/tmp`).
- Android: `tools/build-android.sh`.
- Headless: copy to the scratchpad and run under `kwin_wayland --virtual` (script paths without spaces).

Layout of the repo: see README.md.
