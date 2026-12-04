# Tests und Verifikation

## Testpyramide

| Stufe | Ort | Zweck |
|---|---|---|
| Unit-Tests | `crates/*/src` + `tests/*.rs` | Lexer/Parser/Typecheck/IR/Encoder, kleine Semantikfälle |
| Compiler-E2E | `crates/compiler/tests/codegen_run.rs`, `regressions.rs`, `patterns.rs`, `collections.rs`, `format.rs`, `iterators.rs`, `traits.rs`, `generics.rs`, `cow.rs`, `rc_cell.rs` | Quelltext → Wasm → Node-Ausführung mit exakten Werten |
| Compile-Fail | `tests/compile_fail.rs` | nicht unterstützte Fälle müssen klare Fehler liefern |
| CLI-E2E | `crates/cli/tests/e2e.rs` | ZIP → ZIP, Manifest, Fehlercodes, Daemon, C-Emitter |
| Native C | `crates/backend-c/tests/native_c.rs`, `native_differential.rs` | C99-Emitter vs. Wasm (Differential, ignored) |
| Rust-1.100-Orakel | `tests/rust100_compare.rs` | rustc-Referenz vs. Wasm, exakte stdout-Werte |
| Korpus | `scripts/corpus.sh` | T0/T1/T2/T3 + Compile-Fail |
| Selfhost | `tests/selfhost.rs` | Compiler kompiliert sich selbst; Fixpoint |
| Browser | `scripts/browser_smoke.mjs`, `p0_check.sh` | Chrome/Firefox, Builder, OPFS, Offline, Stress |
| Host-ABI (D4) | `hostabi/run_hostabi.mjs` | VFS/OPFS/Node, Path/Time/Env/IO, Capabilities, ABI v1 |
| Größe/Speicher | `tests/size_report.rs`, `budget_check.mjs`, `arena_stage_probe.mjs` | Slot-Größen, Guest-Peak, Budgets |

Stand v2.613: **693 Tests** (0 failed, 11 ignored); die größte Suite ist
`regressions` mit **342** Fällen, dazu **124** Compile-Fail und **56**
CLI-E2E.

## Schnelle Befehle

```sh
# Compiler komplett
cargo +1.100.0 test -p compiler

# einzelne Suite
cargo +1.100.0 test -p compiler --test codegen_run

# einzelner Test (exakter Name)
cargo +1.100.0 test -p compiler --test regressions string_replace_all -- --nocapture

# CLI
cargo +1.100.0 test -p wasmrustwasm

# C-Backend (clang)
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential

# Gates
./scripts/gate.sh --quick
./scripts/gate.sh --full
```

## rust100-Orakel

`tests/rust100_compare.rs` kompiliert die Programme in `examples/rust100/` mit
**rustc 1.100.0 → wasm32** und mit wasmRUST, führt beide in Node aus und
vergleicht stdout exakt. Das ist der stärkste Konformitätsnachweis für T0/T1.

```sh
cargo +1.100.0 test -p compiler --test rust100_compare -- --ignored --nocapture
```

Stand v2.613: **454/454 PASS** (405 rust100-Programme + 49 Apps). Der
Apps-Runner zählt separat **50/50** (49 Korpus-Apps + die Regression
`app_matrix_nested` aus `apps/red/`). Die Zahlen stehen auch in
`compat/corpus-report.json`, `compat/apps-report.json` bzw. im Testlog.

> Hinweis: Das Orakel braucht `rustc +1.100.0` und `wasm32-unknown-unknown`;
> ohne Toolchain wird der Test übersprungen/fehlschlagen.

## Korpus

```sh
./scripts/corpus.sh --list
./scripts/corpus.sh --report
```

Kategorien:

- `t0_sprache` — Sprachfeatures (Patterns, Traits, Generics, Format, Kontrolle),
- `t1_std` — Standardbibliothek (Collections, String, Vec, Options, Queues),
- `t2_apps` — kombinierte Programme (`examples/apps/`),
- `t3_plattform` — Plattform-/Native-Fälle (`examples/t3/`, VFS),
- `cf` — Compile-Fail-Korpus (`tests/compile_fail.rs`), muss 100 % grün sein.

Der Report landet in `compat/corpus-report.json`. Stand v2.613: **469/469**
(t0 297, t1 98, t2 59, t3 15), cf 124. Zusätzlich: Oracle **276**
(212 grün / 0 rot / 32 abgelehnt / 32 Extension), Apps **50/50**, Security
**480 Fälle / 471 PASS / 0 FINDING / 9 INFO** (strict grün), Prep
**290 Expected** (112/160/17), T3-Vendor **105 Fälle** (102 grün, 3 offen),
J2 Std **146/146** (16 offen), Release-Selftest **21/21**.

Oracle-Messung R13: Differential **36/36**, Fuzz **335/360** (Seed 10;
`matches!`-Literaloperand), Bench **20/20** (2 neue Programme).

## Bounds und Host-ABI

- **Vec-Index-Bounds:** Der R8-Befund las vor dem Fix bei `v[i]` außerhalb
  der Grenzen OOB und lieferte 0; `d1-core/vec_index_oob` ist nach dem
  Kern-Fix grün. `TExpr::Load` prüft für Skalar, String-Paare und Bytes
  `0 <= i < len` und trappt bei OOB (rustc-Parität; `vec_string_read_oob`
  und `vec_byte_read_oob` ebenfalls grün, der Fix umfasst `LoadByte`).
  Seit dem String-Store-Fix prüft auch `v[i] = s` auf `Vec<String>`.
  Mit dem Kernel-P0-Fix sind **23/23 Bounds-Orakelfälle grün**
  (Store/Named/Byte/VecVec/LoadAt/StrSlice). Die `entry()`-Bindungsform
  schreibt jetzt zurück; offen bleiben Inline-`*m.entry(..) += 1` und
  String-Entry-Bindungen.
  Reproduktion: `node oracle/run_oracle.mjs --summary` bzw.
  `oracle/cases/d1-core/vec_index_oob.rs`.
- **Host-ABI (D4):** `hostabi/` ist ein Host-Prototyp (VFS/OPFS/Node,
  Path/Time/Env/IO, Capabilities, ABI v1), noch nicht im Compilerpfad.
  `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` ist das End-to-End-Beispiel.
  `fs_roundtrip` läuft als E2E-Test über Memory-, Node-, Fake-OPFS- und
  Import-ABI-Pfad. Die File-/Handle-ABI v1 (`file_*`, `FileTable`,
  max. 64 Handles/128 MiB) ist hostseitig fertig; im Kern fehlen
  Handle-Typ und `std::fs::File`/`OpenOptions`. Memory-Modus-Handles sind
  ABI-2. Checkliste: `hostabi/INTEGRATION.md`.
- **`push_str`/`push(char)`-Speicher:** Oracle-Bench `char_iter_loop`
  (10k×4 Zeichen) erreicht **2.000.814.080 B ≈ 2,0 GiB Guest**; 40k → 763 MiB/13 s; 5k×2
  ≈ 250 MiB, 10k×1 (`push(char)`) ≈ 500 MiB, 100k → 441 s/4-GiB-OOM. Ursache ist die
  O(n²)-Allokation ohne amortisiertes Wachstum (P0, Empfehlung:
  Puffer/`format!` einmalig aufbauen).

## Security-Suite

`security/run_security.mjs` prüft ZIP/Pfad, Limits, Manifeste/Vendor, Parser,
Build-Server, CLI (`run`/`test`/`init`/`daemon`/`build-native`), 200
deterministische Fuzz-Fälle und den App-Korpus:

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs              # Report: compat/security-report.json
node security/run_security.mjs --strict     # Exit 1 bei Findings/Harness-Fehlern
node security/run_security.mjs --area cli --filter <id> --keep
```

Stand v2.613: **480 Fälle · 471 PASS · 0 FINDING · 9 INFO**, `--strict` grün.
Die 9 INFO sind Härtungsbeobachtungen, keine Findings. F12 (`[glue] name`) ist behoben: zentrale
Validierung in `crates/backend/src/config.rs` und im Selfhost-Treiber
(`scripts/selfhost_build.mjs`) prüfen `[A-Za-z0-9_-]{1,128}` ohne Pfadanteile.

## Differential (native C)

`tests/differential.rs` (ignored) und `backend-c/native_differential.rs`
vergleichen die Wasm-Ausführung mit dem C-Backend/native rustc. Sie sind ein
zusätzlicher Oracle, kein Ersatz für rust100.

```sh
cargo +1.100.0 test -p compiler --test differential -- --ignored --nocapture
cargo +1.100.0 test -p backend-c --test native_differential
```

## Native/Plattform

```sh
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p wasmrustwasm --test e2e
cargo +1.100.0 test -p wasmrustwasm --test t3_native
node scripts/platform_matrix.mjs
node scripts/native_repro.mjs
node scripts/native_c_agent.mjs
node scripts/native_sign.mjs --path <app> --dry-run
```

Stand v2.613: backend-c **6/6**, CLI-E2E **56/56**, T3-native **1/1**,
Plattformmatrix **9/9** Objekte/Archive/Manifeste (ELF/COFF/Mach-O +
statische Archive), Reproduzierbarkeit **5/5 Ziele / 21 Artefakte**.
Oracle-Differential **36/36**, Fuzz **335/360** (Seed 10), Bench **20/20**,
C-vs-WASM-Differential **61 Beispiele**. Cross-Shared/-Link läuft
mit verwaltetem Zig 0.13.0 **7/9** (2 MSVC-Skip ohne Windows-SDK); ohne Zig
bleiben die Schritte `skip (zig fehlt)`.

## Selfhost und Fixpoint

Der Selfhost-Test baut den Compiler aus seinen 9 Quelldateien + Bootstrap-Entry:

```sh
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
```

Der Fixpoint-Test kompiliert den Quelltext mit dem erzeugten Wasm erneut und
prüft `c2 == c3`:

```sh
cargo +1.100.0 test -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture
```

Stand v2.613: Fixpoint **19.125.539 B / 42,14 s** (c2==c3, letzter
Messstand); Selfhost `whole` **19.122.094 B**; Guest
**711/974 MiB** (Reserve ~1074 MiB). Das Dist-Artefakt ist
**19.127.633 B** (SHA `4aa5c480…`). Der Fixpoint ist der stärkste
Nachweis, dass der Compiler seine eigene Teilmenge beherrscht.

## Browser-Smoke

```sh
node scripts/browser_smoke.mjs --require
node scripts/browser_smoke.mjs --require --offline
node scripts/browser_smoke.mjs --require --stress
./scripts/p0_check.sh
```

Der Smoke startet einen lokalen HTTP-Server, öffnet Headless-Chrome per CDP und
prüft:

- Modul-Gzip ≤ 16 MiB, Compile-Zeit < 5 s, Guest-Peak ≤ 1 GiB,
- `run(0)`/`run(5)` exakt,
- Worker-Abbruch, VFS/OPFS, Upload, Preview, Builder, Sandbox, Projekt-ZIP,
- Builder-Web (`zipOk`, `loaderOk`, `persistOk`, `resetOk`, `errorOk`,
  `recoverOk`, `telemetryOk`, `versionsOk`, `swOk`),
- Mobile-Budget (`guest.mobileOk`, ≤ 512 MiB),
- optional Offline-Reload und 20k-Funktionen-Stress.

`p0_check.sh` fasst Standard/Offline/Stress zusammen und schreibt
`compat/p0-report.json`; Firefox ist Pflicht-Cross, WebKit läuft mit
dokumentiertem Stack-Skip (`--allow-known-stack-limit`). Der strikte
WebKit-Lauf bleibt rot, bis die Kern-Frame-Reduktion greift.

## Gates

| Befehl | Umfang |
|---|---|
| `./scripts/gate.sh --quick` | Build, Compiler-Suite, rust100, Selfhost-Smoke/Whole |
| `./scripts/gate.sh --full` | zusätzlich `check_all.sh` (C, CLI, Browser, Korpus, Agenten) |
| `./scripts/check_all.sh` | komplette Matrix inkl. `compiler_project.wasm` |

`check_all.sh` kopiert am Ende `compiler_project.wasm` nach `compiler.wasm`.
Danach `./scripts/dist.sh` für das öffentliche Paket.

## Budgets

| Budget | Wert |
|---|---|
| Compiler-Modul gzip | ≤ 16 MiB |
| Browser-Compile | < 5 s (Standardprobe) |
| Browser-Guest-Peak | ≤ 1 GiB |
| Stress 20k Funktionen | ~230 MiB Peak, ~1,4 s |
| Guest-Gesamtbudget | 2 GiB; Reserve = 2048 MiB − Guest-Peak |
| Native Allokationen | werden mit `scripts/memory_report.sh`/Profilen beobachtet |

## Tests hinzufügen

- Compiler-E2E: Quelle und Aufrufe in `tests/common/mod.rs` ergänzen, Exporte
  und Asserts in `tests/codegen_run.rs` (oder der passenden Suite).
- Neue Sprachfeatures: mindestens ein Positivfall + ein Compile-Fail-Fall.
- rust100: neue Datei in `examples/rust100/` + Orakel laufen lassen.
- Selfhost: nach Kernänderungen `selfhost_whole_wall` und Fixpoint.
- Browser: Standard-Smoke reicht für die meisten Änderungen; bei SW/OPFS
  zusätzlich `--offline`.

## Fehlerbehebung

| Symptom | Lösung |
|---|---|
| Test findet Node nicht | Node 20+ installieren, `PATH` prüfen |
| rustc 1.100 fehlt | `rustup toolchain install 1.100.0` |
| Wasm invalid | `node -e "WebAssembly.validate(...)"`; Emitter/Stack-Checker prüfen |
| Browser-Smoke SKIP | Chrome installieren oder `CHROME_BIN` setzen |
| Cross-Browser SKIP | `npm i playwright && npx playwright install firefox` |
| Fixpoint scheitert | Selfhost-Wall lesen; Änderung außerhalb der Teilmenge |
| Speicher zu groß | `arena_stage_probe.mjs`, `memory_report.sh`, Budgets prüfen |
