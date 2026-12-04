# Bauen und Testen

## Voraussetzungen

| Werkzeug | Version | Wofür |
|---|---|---|
| Rust/Cargo | **1.100.0** (Toolchain) | Compiler, CLI, Tests |
| `wasm32-unknown-unknown` | Target zu 1.100.0 | Selfhost-/Browser-Wasm |
| Node.js | 20+ (getestet mit 22) | Selfhost-Treiber, Browser-Smoke, JS-API |
| clang | optional | C-Backend (`emit-c`, `build-native`) |
| Chrome/Chromium | optional | Browser-Smoke/P0 |
| Playwright | optional | Firefox/WebKit-Cross-Smoke |

```sh
rustup toolchain install 1.100.0
rustup target add wasm32-unknown-unknown --toolchain 1.100.0
```

Der Cargo-Aufruf im Projekt ist `cargo +1.100.0`. Ein älterer Default-Rustc ist
kein Problem, solange die 1.100.0-Toolchain installiert ist.

## Schnellstart

```sh
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler
./target/debug/wasmrustwasm --help
```

## Artefakte

| Pfad | Bedeutung |
|---|---|
| `target/debug/wasmrustwasm` | native CLI |
| `target/wasmrustwasm/compiler_project.wasm` | Selfhost-Project-Test |
| `target/wasmrustwasm/compiler.wasm` | kanonischer Compiler-Stand |
| `dist/` | veröffentlichbares Paket (Wasm + JS + Hashes) |
| `compat/*.json` | Reports (Korpus, Browser, Budgets, Std-Matrix) |

## Tests und Gates

```sh
# Kern-Suite
cargo +1.100.0 test -p compiler
cargo +1.100.0 test -p wasmrustwasm
cargo +1.100.0 test -p backend
cargo +1.100.0 test -p backend-wasmrustwasm

# C-Backend (braucht clang)
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential

# schnelles Gate: Build + Compiler + rust100 + Selfhost-Smoke/Whole
./scripts/gate.sh --quick

# volles Gate: zusätzlich check_all (Browser, C, Korpus, Agenten)
./scripts/gate.sh --full

# Korpus-Report (T0–T3 + Compile-Fail)
./scripts/corpus.sh --report
```

`check_all.sh` baut alles, führt die Compiler-/CLI-/C-Suiten aus, baut
`compiler_project.wasm`, kopiert es nach `compiler.wasm`, prüft Browser-Smoke,
rust100, Compat und die Agenten-/Server-Tests.

## Selfhost / Fixpoint

Der Selfhost-Test kompiliert den Compiler-Quelltext (9 Dateien + Bootstrap-Entry)
mit dem nativen Compiler zu `compiler_project.wasm` und prüft, dass dieser
Compiler ein Projekt bauen kann. Der Fixpoint-Test kompiliert den Quelltext
zusätzlich mit dem erzeugten Wasm und vergleicht `c2 == c3`:

```sh
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cargo +1.100.0 test -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture
```

Der Fixpoint ist der stärkste Nachweis für die Selfhost-Teilmenge. Er dauert
einige Sekunden bis Minuten und braucht viel Stack (der Test setzt die
Thread-Stackgröße selbst).

## `dist/` erzeugen

```sh
./scripts/dist.sh
# -> dist/compiler.wasm, dist/wasmrust.js, SHA256SUMS, BUILD-INFO.txt, ...
```

`dist.sh` kopiert **nur** einen bereits gebauten Compiler. Es prüft:

1. `target/wasmrustwasm/compiler.wasm` existiert,
2. keine Datei in `crates/compiler/src` ist neuer als das Wasm.

Ist das Wasm veraltet, bricht das Skript ab. Dann zuerst:

```sh
./scripts/check_all.sh
# oder gezielt:
cargo +1.100.0 test -p compiler --test selfhost -- --ignored --skip selfhost_fixpoint
cp target/wasmrustwasm/compiler_project.wasm target/wasmrustwasm/compiler.wasm
```

`dist/README.md` enthält die Kurzanleitung; `dist/example.mjs` ist ein
Node-Minimalbeispiel (`run(5) = 6`).

## Öffentliches Staging

```sh
./scripts/public_sync.sh --check     # baut staging + Browser-Smoke, kein Push
./scripts/public_sync.sh --push      # nur Freitag/Owner, setzt Remote voraus
```

Das Skript kopiert den vollständigen Quelltext (C), `compat/`, `docs/` und
`dist/`, sanitizt Pfade, prüft auf interne MDs/PII und schreibt eine
öffentliche `README.md`. `--no-wasm` erzeugt ein Staging ohne `dist/compiler.wasm`
(für schlanke Snapshots; der Builder funktioniert dann nicht).

## Release

`scripts/release.sh` und `scripts/release_verify.mjs` bauen/prüfen ein
Release-Artefakt (Attestation, Hashes). Für den normalen Alltag reicht
`dist.sh`; das Release-Skript ist für signierte/versionierte Pakete gedacht.

## Fehlerbehebung

| Symptom | Ursache / Lösung |
|---|---|
| `compiler.wasm fehlt` | `check_all`/Selfhost-Build laufen lassen |
| `compiler.wasm ist älter als ...` | Quelltext geändert; neu bauen (Guard) |
| Browser-Smoke: `SKIP (kein Chrome)` | Chrome installieren oder `CHROME_BIN` setzen |
| `wasm-bindgen`-Fehler | `GlueMode::Bindgen` nur mit wasm-bindgen; Standard ist Minimal |
| C-Backend: `clang` fehlt | clang installieren oder Test überspringen |
| Selfhost: Stack overflow | Test nutzt großen Thread-Stack; Node-Treiber ggf. `--stack-size` |
| `memory.grow`/OOM | Budgets prüfen; große Projekte brauchen mehr Guest-Memory |
| OPFS nicht verfügbar | sicherer Kontext (https/localhost) nötig |

## Weiterlesen

- [`testing.md`](testing.md) — Testpyramide und Orakel
- [`usage.md`](usage.md) — CLI und JS-API
- [`dist.md`](dist.md) — das fertige Paket
- [`tutorial-t0.md`](tutorial-t0.md) — erster Build
- [`deployment.md`](deployment.md) — Auslieferung
- [`native.md`](native.md) — nativer Pfad
