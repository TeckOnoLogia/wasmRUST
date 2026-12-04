# Entwicklung und KI-Onboarding

Diese Seite ist der Einstieg für Änderungen am Compiler. Sie erklärt, wo man
welche Art von Feature einbaut, welche Regeln gelten und wie man Fehler findet.

## In 10 Minuten orientieren

1. [`architecture.md`](architecture.md) — Pipeline und Crates.
2. [`testing.md`](testing.md) — wie man Änderungen verifiziert.
3. [`subset.md`](subset.md) — was die Sprache kann und was nicht.
4. `crates/compiler/src/lib.rs` — `compile`, `compile_source`, `prepare`.
5. `crates/compiler/tests/common/mod.rs` — geteilte E2E-Quellen und Aufrufe.

## Repository-Layout

```
crates/
  compiler/        Lexer, Parser, Typecheck, IR, Emitter, wasmenc, wasmmeta
  cli/             wasmrustwasm-Kommandozeile
  backend/         Domänentypen + CompileBackend-Trait
  backend-wasmrustwasm/  Standard-Backend
  backend-c/       C99-Emitter (native Teilmenge)
  gluegen/         JS-Glue (minimal/bindgen)
  zipio/           ZIP I/O, Limits, Cargo-Root
examples/
  rust100/         Rust-1.100-Orakel (T0/T1)
  apps/            kombinierte Apps (T2)
  t3/              Plattform-/Native-Fälle
  builder_web/     serverloser Browser-Builder
  browser_smoke/   interner Browser-Smoke
hostabi/           D4-Host-ABI-Prototyp (VFS/Path/Time/Env/IO)
scripts/           Gates, Selfhost, Build-Server, Runner, P0, dist
compat/            generierte Reports (Korpus, Browser, Budgets, Std-Matrix)
docs/              diese Doku
dist/              fertiges Paket (Wasm + JS + Hashes)
```

## Wo ändert man was?

| Änderung | Datei(en) |
|---|---|
| Neues Token/Schlüsselwort | `lexer.rs` |
| Neue Syntax / Statement / Ausdruck | `parser.rs` + `ast.rs` (Arena-Knoten) |
| Neues Item (struct/enum/impl/trait/mod/const) | `parser.rs`, ggf. `ast.rs` |
| Namensauflösung / Typinferenz / Layout | `typecheck.rs` |
| Lowering nach `TExpr`/`TStmt` | `typecheck.rs` |
| Neue IR-Operation | `ir.rs` + `irmit.rs` (und ggf. `wasmenc.rs`) |
| Wasm-Byte-Encoding | `wasmenc.rs` |
| Export-/Signatur-Metadaten | `wasmmeta.rs` |
| JS-Glue / `.d.ts` / Demo | `gluegen` |
| CLI-Option / Fehlercode | `crates/cli/src/main.rs` |
| ZIP-/Projektauflösung | `zipio`, `backend-wasmrustwasm` |
| C-Backend | `crates/backend-c` |
| Host-ABI/D4-Prototyp | `hostabi/` (Host, VFS, ABI; nicht im Kernpfad) |
| E2E-Testfall | `crates/compiler/tests/common/mod.rs` + passende Suite |
| Doku | `docs/` und `docs/public-README.md` |

## Workflow für ein Sprachfeature

1. **Minimalbeispiel** schreiben, das heute scheitert. Prüfen, ob rustc es
   akzeptiert (Teilmenge!) und welches Ergebnis es liefert.
2. **Lexer/Parser**: Token, AST-Knoten, Parser-Zweig. Bei Mustern auf
   Reihenfolge/Disambiguierung achten (Struct-Literal vs. Block, `if let`,
   Match-Arme, Pfade).
3. **Typecheck**: Namensauflösung, Typen, Slots/Layout, Pending-Reihenfolge.
   Neue `TStmt`/`TExpr`-Varianten zuerst hier.
4. **IR/Emitter**: `ir.rs`-Knoten, `irmit.rs`-Emission, ggf. `wasmenc.rs`.
5. **Tests**: Positivfall in der passenden E2E-Suite, Negativfall in
   `compile_fail.rs`, ggf. rust100-Programm.
6. **Gates**: `./scripts/gate.sh --quick`; bei Kernänderungen Selfhost-Whole +
   Fixpoint; bei Browseränderungen `browser_smoke.mjs`.
7. **Doku**: `docs/subset.md`/`usage.md` aktualisieren, wenn sich das Verhalten
   ändert; `dist/` neu bauen.

## Stilregeln

### Allgemein

- Keine Kommentare außer wo zwingend nötig.
- Fehlermeldungen deutsch, mit Funktion/Kontext; keine `unwrap`-Panics im
  Compilerpfad, wo ein `CompileError` möglich ist.
- Kein `anyhow` im Kern; `thiserror` + explizite Fehlertypen.
- Keine neuen Abhängigkeiten im Compiler-Kern; Komfort-Crates nur in CLI,
  Tests oder Werkzeugen.
- Tests mit exakten Werten; keine „ungefähr“-Asserts.
- Keine personenbezogenen Pfade/Interna in öffentlichen Dateien.

### Selfhost-Teilmenge

Der Compiler muss sich selbst kompilieren. Deshalb gelten in
`crates/compiler/src` zusätzliche Regeln:

- Keine `HashMap`/`HashSet` im Kern (parallele Vecs/Indizes verwenden).
- Keine Iterator-Adapter-Ketten, wo eine Index-`while`-Schleife reicht.
- Keine `Option<Composite>`/`Box`-Muster, die der Selfhost nicht parst;
  stattdessen Sentinels, `has`-Flags, Struct-Rückgaben oder Out-Parameter.
- Keine Tupel-/Result-Rückgaben mit `if let Ok((..))` in heißen Pfaden, wenn
  eine Struct-/Out-Param-Form möglich ist.
- AST-Knoten bleiben Arena-IDs; keine neuen `Box`-Bäume.
- Enum-Payloads/Layouts nicht mit Deklarationsreihenfolge verwechseln.
- `&mut`-Copy-back, Pending-Statements und String-/Vec-Slots sind heikel.

Die Regeln oben sind die verbindliche Zusammenfassung für den Compiler-Kern.

## Debug-Playbook

```sh
# Syntax/Typecheck
wasmrustwasm check projekt.zip --json
wasmrustwasm check src/lib.rs

# IR-Lowering
wasmrustwasm ir-check projekt.zip
wasmrustwasm ir-emit src/lib.rs -o out.wasm

# C-Backend
wasmrustwasm emit-c projekt.zip -o out.c
clang out.c -o app && ./app

# Wasm validieren / ausführen
node -e "const fs=require('fs');const b=fs.readFileSync('out.wasm');console.log(WebAssembly.validate(b))"
```

Weitere Werkzeuge:

| Werkzeug | Zweck |
|---|---|
| `cargo test ... -- --nocapture` | Testausgaben/Fehlermeldungen |
| `tests/differential.rs` | rustc-Orakel (ignored) |
| `tests/selfhost.rs` | Selfhost-Wall/Whole |
| `scripts/selfhost_lint.sh` | Subset-Baseline-Zähler |
| `scripts/arena_stage_probe.mjs` | Guest-Speicher pro Stufe |
| `scripts/memory_report.sh` | native Allokationen/Peak |
| `scripts/browser_smoke.mjs` | Browser-Pfad inkl. Builder |
| `compat/*.json` | letzte Reports |

## Invarianten und häufige Fallstricke

- **Pending-Statements:** Materialisierungen (Call-Argumente, Literale,
  Payload-Kopien) müssen **vor** der Verwendung emittiert werden. Ein
  `CallStore` in einem `if`-Zweig darf nicht die Bedingung eines anderen
  Statements überschreiben.
- **Slots:** `String` = `(ptr,len)`, `Vec` = `(ptr,len,cap)`, Enum =
  Tag + Payload, `Option<T>` = synthetisches Enum. Falsche Slot-Zahlen führen
  zu OOB/Traps.
- **Enum-Layout:** Payload-Offsets sind variantenspezifisch und überlappen
  absichtlich; niemals Feldreihenfolge annehmen.
- **`&mut`:** Copy-back über die Multi-Return-Liste; bei Tail/Return/`?` alle
  Pfade prüfen.
- **Box:** 1-Zeiger-Modell; Deref nur an den vorgesehenen Stellen; `Box::new`
  alloziert und schreibt Slots.
- **If/Match-Werte:** Unit- vs. Wert-Form; divergierende Zweige; `else`-Fehlen.
- **Literale:** Strings werden interniert; Float-Suffixe/Bits beachten.
- **Vergleiche:** `f() == g()` materialisiert beide Seiten in Temps; Reihenfolge
  und Pending beachten.
- **Selfhost:** Neue Sprache im Compiler selbst bedeutet oft, dass der
  selfhosted Parser/Typecheck sie zuerst können muss. Lieber konservative
  Konstrukte verwenden.

## Definition of Done

Eine Änderung ist fertig, wenn:

- das Feature nativ und im Browser/Wasm funktioniert,
- mindestens ein E2E-Test + ein Negativfall existieren,
- `cargo test -p compiler` und die betroffenen Crates grün sind,
- rust100/Korpus nicht regressieren,
- bei Compiler-Kernänderungen Selfhost-Whole und Fixpoint grün sind,
- `./scripts/gate.sh --quick` (größere Änderungen: `--full`) grün ist,
- `wasmrustwasm check` gute Fehlermeldungen liefert,
- die Doku aktualisiert ist,
- `target/wasmrustwasm/compiler.wasm` neu gebaut und `dist/` aktualisiert ist,
- keine Warnungen, keine PII, keine internen Notizen im Public-Staging.

## Aktueller Stand (v2.613)

- 693 Tests (Gate), rust100+Apps **454/454** (405 rust100 + 49 Apps),
  CLI-E2E **56/56**, Korpus **469/469** (t0 297, t1 98, t2 59, t3 15),
  Compile-Fail 124.
- Apps-Runner **50/50** (49 Korpus-Apps + Regression `app_matrix_nested`
  aus `apps/red/`, grün); Oracle **276** (212 grün / 0 rot /
  32 abgelehnt / 32 Extension); Security **480 Fälle / 471 PASS /
  0 FINDING / 9 INFO** (strict grün).
- Prep **290 Expected** (112/160/17); T3-Vendor **105 Fälle** (102 grün, 3 offen:
  default-members, Glob, build=false); J2 Std **146/146** (16 offen).
- **Vec-Index-Bounds:** `v[i]`-Lesen prüft für Skalar, String-Paare und
  Bytes `0 <= i < len` und trappt bei OOB (`vec_index_oob`,
  `vec_string_read_oob`, `vec_byte_read_oob` grün). Seit dem
  String-Store-Fix prüft auch `v[i] = s` auf `Vec<String>`
  (`vec_string_store_oob` grün). Seit dem Kernel-P0-Fix sind **23/23
  Bounds-Orakelfälle grün** (Store/Named/Byte/VecVec/LoadAt/StrSlice).
- **`entry()`-Bindungsform (behoben):** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` schreibt jetzt zurück (Entry-Referenz); `and_modify`, `or_default`,
  Zwei-Schlüssel- und Struct-Feld-Maps sind grün. Offen: Inline-Form
  `*m.entry(..) += 1` (Parser) und String-Entry-Bindungen (Value-Kopie).
- **Unit-Ok (`Result<(), E>`) vollständig:** Annotation, Lokale, Zuweisung,
  `Ok(())`/`Err(())`, `match` (Statement/Wert), `if let Ok(())`, Return und
  `?` sind grün; der frühere stille Match-Miscompile ist behoben.
- ***App-Findings geschlossen:** `name(n).len()` (String-Rückgabe-Ketten),
  Enum-Init per `if`, Enum-Feld-Zuweisung aus einem Aufruf und
  `Vec<Struct>::sort_by` sind grün.
- **`push_str`/`push(char)`-Speicher:** Stage 1 amortisiert String-Lokale
  und by-value `mut String`-Parameter: 40k/100k → 42–46 ms, Guest 64 MiB;
  500k/1M ≈ 44–47 ms. Fallback O(n²) für Felder, `Vec<String>`,
  `&mut`-Param, Rückgaben und Strings mit Kopie/Vergleich/Format im Rumpf.
- **Host-ABI (D4):** Prototyp `hostabi/` (**141/141** Tests; VFS/OPFS/Node,
  Path/Time/Env/IO, Capabilities, ABI v1); `fs_roundtrip` läuft als
  E2E-Test über Memory-, Node-, Fake-OPFS- und Import-ABI-Pfad. Noch nicht
  im Compilerpfad. Die File-/Handle-ABI v1 (`file_open/read/write/seek/
  tell/flush/close`, `FileTable`, max. 64 Handles/128 MiB) ist hostseitig
  fertig; im Kern fehlen Handle-Typ und `std::fs::File`/`OpenOptions`.
  Memory-Modus-Handles sind ABI-2. Checkliste: `hostabi/INTEGRATION.md`.
- F12 (`[glue] name`) ist zentral in `backend::config` validiert
  (`[A-Za-z0-9_-]{1,128}`, kein Pfad); der Selfhost-Treiber prüft dasselbe
  Muster.
- C-vs-WASM-Differential **61 Beispiele** (0 Skips); Oracle-Differential
  **36/36**, Fuzz **335/360** (Seed 10), Bench **20/20**.
- Fixpoint **19.125.539 B / 42,14 s** (c2==c3);
  Selfhost `whole` **19.122.094 B**; Dist **19.127.633 B**
  (SHA `4aa5c480…`).
- Guest **711/974 MiB**, Reserve **~1091 MiB** (Budget 2 GiB).
- Toolchain: Managed Zig **0.13.0**, Plattformmatrix **7/9 Shared+Link**
  (2 MSVC-Skip), Release-Selftest **21/21**, Repro **72 Dateien**.
- Browser-P0: Standard/Offline/Stress grün; Firefox 159 grün.
- Offene Ausbaubereiche: Sprach-/Std-Rest (u. a. Adapterketten,
  D6 `std::path`/`std::time`/`std::env`, D7 Async-Randfälle, String-
  Entry-Bindungen, Inline-Entry-Form, Push-Fallback-Pfade,
  `Vec<Struct>::sort_by` ist inzwischen grün),
  Host-ABI-Anbindung samt Kern-Handle-Typ, native C, Plattform,
  Browser/Deployment, Doku/Release. Details in `subset.md` und den Reports.

## KI-Hinweise

- Erst Tests/Quellen lesen, dann ändern; keine Features „raten“.
- Vor dem Bauen prüfen: `git`-freie Arbeitsweise, keine PII, keine internen
  MDs im Public-Staging.
- Nach Kernänderungen: Wasm neu bauen, sonst blockiert der Frische-Guard.
- Bei widersprüchlichen Walls: die kleinste Repro bauen, `--nocapture` nutzen,
  nicht mehrere Features gleichzeitig.
- Öffentliche Doku bleibt eigenständig; interne Arbeitsnotizen gehören nicht
  in `docs/`.

## Weiterlesen

- [`tutorial-t0.md`](tutorial-t0.md) — Einstieg
- [`std-api.md`](std-api.md) — Std-API-Matrix
- [`native.md`](native.md) — C-Backend/Plattform
- [`deployment.md`](deployment.md) — Auslieferung
- [`releases.md`](releases.md) — Änderungen
