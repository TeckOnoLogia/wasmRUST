# Release Notes und Migration

**Stand:** v2.613 (04.12.2026, inkl. Unit-Ok, Kernel-P0-Fixes und
Helper-Runden 13/14)

wasmRUST ist ein Compiler für eine definierte Rust-Teilmenge. Releases sind
Snapshot-basiert; die öffentliche Auslieferung erfolgt über `dist/` und ein
GitHub-Staging.

## Release-Kadenz

Geplant ist ein **öffentlicher Snapshot möglichst jeden Freitag** — Best
Effort und manuell durch den Maintainer, Tag `snapshot-JJJJ-MM-TT`. Der
jeweils letzte Freitagsstand ist der öffentliche Referenzstand;
Zwischenstände können ausfallen. Bis zum 1.0-Release sind die Uploads
**Pre-Releases**: kein stabiles API- oder Kompatibilitätsversprechen.
Der öffentliche Wochenplan steht in [`../NEXT-WEEK.md`](../NEXT-WEEK.md).

## Release-Prozess (CI-Scaffold, Pre-1.0)

Stand der Release-Infrastruktur: **v2.613** (04.12.2026, Release-Runde 2,
Helper-Runden 13/14).
Der Prozess ist ohne Secrets lauffähig; echte Signaturen bleiben
Owner-Aufgabe (`docs/release-handoff.md`).

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

node scripts/ci/workflow_check.mjs   # Workflows: Pins, Matrix, keine Secrets
node scripts/ci/repro.mjs            # zwei Release-Läufe, identische SHA256
node scripts/ci/compiler_wasm.mjs    # compiler.wasm aus dem Selfhost-Test
node scripts/ci/release.mjs --out release --with-compiler
node scripts/ci/verify.mjs --release release
node scripts/ci/release_reports.mjs --release release   # j6/i4-Konsistenz
node scripts/ci/selftest.mjs         # Gesamtlauf
node scripts/ci/ci_local.mjs --profile release --linux   # Host + Linux
```

Release-Inhalt (`release/`): `compiler.wasm` (mit `--with-compiler`),
`manifest.json`, `SBOM.json`, `SHA256SUMS`, `CHECKSUMS.txt`,
`ATTESTATION.json`, `LICENSE` aus `scripts/release.sh`; `native/` mit
Host-/Cross-Artefakten; `SBOM.cdx.json`, `PROVENANCE.json`, `LICENSES.md`;
`SIGNING.json` + `SIGNING-PREFLIGHT.json` (`signed:false`, keine Secrets);
`TOOLCHAIN-ADDON.json` (Zig-Manifest/Prüfsummen) und `ASSETS.json`
(Cross-/Host-Ziele); `RELEASE.json`, `CI-CHECKSUMS.txt`.
Reproduzierbarkeit: `SOURCE_DATE_EPOCH=1796083200`, zwei Läufe,
`compat/rel-repro.json` (portablem Hash) und
`compat/rel-repro-platform.json` (Host vs. Linux, Core/CoreHash).
Details: [`ci.md`](ci.md), Signierung: [`release-handoff.md`](release-handoff.md).

## Nachtrag — Minimal-Glue-Fix (Docs-Test)

- Der generierte Minimal-Glue deklarierte `instance` doppelt
  (`let instance` + `export function instance`) und war damit kein gültiges
  ES-Modul. Behoben durch `instanceState`; neuer CLI-E2E-Syntax-Test.
- Der Node-Weg im Tutorial übergibt die Wasm-Bytes an `load(bytes)`, weil
  `fetch(file://…)` in Node nicht unterstützt wird.

## v2.613 — Unit-Ok, Kernel-P0-Fixes und Helper-Runden 10–13

### Kern (Unit-Ok)

- **P7-Differential:** `String::with_capacity(n)` (Kapazitaets-Hinweis)
  und `Vec::binary_search` für `Vec<i32>`/`Vec<i64>`/`Vec<String>`
  (injizierte Helfer, `Ok`/`Err`-Vergleich, `is_ok`/`is_err`,
  `if let Ok(i)/Err(i)`); Prep P7 37/11.
- **D7-Await-Positionen:** Struct-/Tupel-Binds auf `.await`
  (`let p: P = mk(n).await`, `let (a,b) = pair(n).await`),
  Methoden auf Await-Ergebnissen (`.is_ok()`, `.len()`),
  Catch-all-Bind im Int-Match, `join!` mit Unit-Task
  (`let (a, ()) = join!(..)`) und Loop-Break-Werte
  (`break add(n,1).await;`). Oracle D7: **0 rot, 32 Extension**.
- **`Result<(), E>` vollständig:** Annotation, Lokale, Zuweisung,
  `Ok(())`/`Err(())`, `match` (Statement/Wert), `if let Ok(())`, Return und
  `?` sind grün. Der frühere stille Match-Miscompile (`Ok(_)`/`Err(_)`
  ignorierte den Tag) ist behoben; Wildcard-Pins
  `result_unit_ok_match_wildcard`/`_first_arm`/`_match_err_bind`/`_match_stmt`
  sind grün.
- **`std::time::Duration`:** from_secs/from_millis/from_micros/from_nanos/new,
  from_secs_f64/f32, as_secs/as_millis/as_micros/as_nanos, subsec_*,
  checked_add/sub/mul/div und Arithmetik (Oracle 8/8).
- **Makros:** verschachtelte `macro_rules!`-Repetitionen (`$($($x:expr),*);*)`,
  Matrix-Expansion mit aeusseren/inneren Trennern) und
  Block-Ausdruecke mit nachfolgendem Operator (`{..} + x`).
- **Closure-Lokale:** `let f = |x| x + k; f(2)` wird beim Aufruf als
  Inline-Block (`let p = arg; <body>`) expandiert; Captures loesen im
  Aufrufer-Env auf; `async_closure` ist dadurch als Extension lauffaehig.
- **Entry-Compound:** `*m.entry(k).or_default() += x` und
  `or_insert(v) += x` werden zu `let mut tmp = entry..; tmp = tmp + x`
  desugart (EntryRef-Write-back).
- **Tupel-Rueckgaben:** `(String, String)`/`(String, i32)` als
  synthetischer `@tret(...)`-Struct mit `f0`/`f1`-Feldern; `p.0.len()`
  laeuft ueber String-Feld-Methoden.
- **String-Replace:** `s.replace("", sep)` (leeres Muster) fuegt
  `sep` an allen Zeichen-Grenzen ein (rustc-Parität).
- **Compile-Fail-Rejects:** `repr(align/packed)`-Regeln (Zweierpotenz,
  packed+align-Konflikt), `repr(transparent)` mit >1 Feld und `.await`
  auf async-Bloecken ausserhalb async (7/7 compile_fail).
- **Muster (2):** `v[i].clone().feld` (Feld nach Clone) und
  `x @ lo..=hi` in Match-Armen (synthetische Range-Guard).
- **Muster/Makros:** `matches!(e, E::A(x) if guard)` (MatchE-Arm mit
  Bindung) und Int-Ranges in `matches!` (`1..=9`); `#[cfg]`-Match-Arme
  mit Block-Body werden korrekt übersprungen (skip_item_tokens-Fix).
- **String-Parse/Element-Felder:** `s.parse()/parse::<i32|f64>()
  .unwrap_or(..)` (injizierte `__parse_*`-Helfer) und
  `v[i].feld += x` (StoreElemField-Compound).
- **D1-Optionen/Bytes:** `s[.as_str()].get(..)/strip_prefix/strip_suffix ==/!= Some("…")`
  (Option<String>-Vergleich) und `for x in s.as_bytes().iter()` (Byte-Schleife).
- **D1/C4-Kleinigkeiten:** ascii-/char-Prädikate auf Literalen
  (konstant gefaltet) und `continue` in `for ... lines()/split()
  (Advance-Rewrite vor Continue).
- **C11-Ketten:** `f(..).map_err(|e| ..)?` (Result-fn) und
  `f(..).ok_or_else(|| d).unwrap_or(x)` (Option-Call) sind umgesetzt;
  Oracle 2/2, Regression `map_err_und_ok_or_else_ketten`.
- **Export-ABI:** `#![deny(improper_ctypes_definitions)]` lehnt Exporte mit
  `Option`/`Result`/`String`/`Vec` ab (6/6 compile_fail, D6 0 rot).
- **Path:** `Path`/`PathBuf` als String-Alias, `Path::new`, `file_name`,
  `extension`, `file_stem`, `parent`, `components()` (split), `starts_with`,
  `to_string_lossy`; `is_absolute` = rustc-wasm (`false`), Oracle 7/7.
- **SystemTime:** `UNIX_EPOCH`, `SystemTime`-i64, `checked_add`,
  `duration_since` + `is_ok`/`is_err`/`if let Ok(d)` (Oracle 4/4).
- **C4-Details:** `fold`/`zip` über `Vec<Struct>` (Multi-Slot-Binds).
- **Vec-Details:** `v.drain(a..b).collect()` (Bereichs-Entnahme + Vec-MemCopy).
- **String-Details:** `String::get(a..b)`/`is_some`/`is_none`/`if let`
  (Bereichs-Guards) und `s.chars().collect()` → `Vec<char>` (ASCII-Pfad).
- **Map-Details:** `m.remove(k).is_none()/is_some()` (mit Mutations-Wirkung).
- **Vec/Match-Details:** `v.push(<Aufruf>)` für `Vec<Struct/Enum>`,
  `Vec<Struct>::swap(i,j)` (Bounds + `StoreIndexComp`) und
  `matches!(EnumLit, Variante)` (konstant gefaltet).
- **String-Felder:** `feld.push_str(..)` auf `mut`-Structs/`&mut self`
  (Fallback O(n²), Stufe-1-Lokale bleiben amortisiert).
- **Option-Adapter:** `ok_or(..)?`, `and_then(fn)`, `filter(..)` und
  `take()`/`replace(..)` in `if let`/`Option`-Lokalen (Oracle 4/4).
- **`std::env` (wasm-statisch):** `var`=Err, `var_os`=None, `args()`=0,
  `set_var`/`remove_var` trappen (rustc-wasm-Parität; Oracle 7/7).
- **App-Findings geschlossen:** `name(n).len()` (String-Rückgabe-Ketten),
  Enum-Init per `if`, Enum-Feld-Zuweisung aus einem Aufruf und
  `Vec<Struct>::sort_by` (Comparator mit Feld-Zugriff, i32/i64).

### Kernel-P0-Fixes

- **Bounds:** **23/23 Orakelfälle grün** — Skalar-/Named-/Byte-/VecVec-Store,
  LoadAt Named/Doppelindex, StrSlice; Typcheck-Guards, keine IR-/ABI-Änderung.
- **Entry:** Bindungsform schreibt zurück (`EntryRefSlot`); `and_modify`,
  `or_default`, Zwei-Schlüssel, Struct-Feld-Maps grün; Differential **36/36**.
- **String:** Stage 1 amortisiert String-Lokale und by-value `mut String`-
  Parameter (40k/100k/200k → 42–84 ms, Guest 64 MiB); Fallback O(n²) für
  Felder/Vec/`&mut`/Rückgaben.
- **Security F13/F14:** `v[i].len()`/`is_empty()` bounds-geprüft;
  `Vec::with_capacity`-Größenüberlauf trappt. Security **480/471/0/9**
  (strict grün).

### Helper-Runden 10–13

- **Oracle R13:** **269 Fälle — 145 grün / 83 rot / 19 abgelehnt /
  22 Extension**; Differential **36/36**, Fuzz **335/360** (Seed 10), Bench
  **18/18**, Security 9/9.
- **Prep R9:** **290 Expected (112/160/17)**; C10/C9/D4/D6/C3/P7 erweitert;
  `string_push_str_100k` rot → grün.
- **Apps R9:** **50/50** (49 Korpus-Apps + rote Regression), fünf neue
  Domänen-Apps, Benchmark 50; neues P2-Finding `entry_binding_mutless`.
- **Security R4:** **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**; F13/F14
  im Kernel behoben.
- **T3 R4:** **105 Fälle / 102 grün / 3 offen** (default-members, Glob,
  `build=false`); 15 Corpus-Apps.

### Zahlen

- 693 Tests, rust100+Apps **454/454** (405 + 49), Korpus **469/469**
  (297/98/59/15), CLI **56/56**, cf **124**; Fixpoint **19.125.539 B /
  42,14 s** (c2==c3), Selfhost `whole` **19.122.094 B**;
  Guest **711/974 MiB**, Reserve **~1091 MiB**; Dist **19.127.633 B**
  (SHA `4aa5c480…`).

## v2.612 — Result-Payloads und Helper-Runden 2–9

### Kern (Result)

- **Result:** String-/Named-Payloads als Lokale, `match res` (Statement) und
  `if let Ok/Err` auf Lokalen; `?`-From-Konvertierung bei slot-identischen
  Payloads korrigiert.
- **Grenzen:** verkettete Option-/Result-Adapter (`ok_or`, `ok_or_else`,
  `map_err`, `and_then`, `filter`, `take`) bleiben offen; Einzelformen sind
  dokumentiert (`subset.md`/`std-api.md`). Unit-Ok ist vollständig.

### Helper-Runde 5 (02.12.2026)

- **Oracle R7:** **162 Fälle — 79 grün / 58 rot / 19 abgelehnt /
  6 Extension**; Differential **16/16**, Fuzz **186/200** (Seed 3), Bench
  **6/6**, Security **9/9**. Neu: D6-Plattformfälle (Path/Time/Env) und
  D7-Async-Randfälle.
- **Prep R3:** **140 Expected (34 grün / 89 rot / 17 abgelehnt)**;
  C9/C10/C3/D4/P7 erweitert.
- **Apps R5:** **30/30** (29 Korpus-Apps + rote Fixture
  `app_matrix_nested`); Korpus **445/445** (297/98/39/11), rust100+Apps
  **434/434** (405 + 29), T2 **39** Programme.
- **Security R3:** **315 Fälle / 308 PASS / 0 FINDING / 7 INFO**;
  `--strict` grün. **F12 behoben:** `[glue] name` wird zentral in
  `crates/backend/src/config.rs` auf `[A-Za-z0-9_-]{1,128}` validiert
  (kein Pfad/Newline/Quote); der Selfhost-Treiber prüft dasselbe Muster.
  Damit sind Path-Traversal (F12a), Output-ZIP-Slip (F12b) und
  JS/HTML-Injection (F12c) geschlossen.
- **T3 R3:** **74 Fälle — 73 grün, 1 offen**
  (`workspace-default-members`); 53 Fixtures, 2 neue `examples/t3`-Apps.
- **Zielmatrix:** `run`/`test` auf `done` (Teilmenge) gesetzt; §10.1
  **9 done / 1 partial / 0 open**; Quote **29,41 % done-only /
  62,96 % gewichtet**.

### Release und Toolchain

- **Toolchain:** Managed Zig 0.13.0, Plattformmatrix **7/9 Shared+Link**
  (2 MSVC ohne Windows-SDK), Cross-Tests **11/11**.
- **Release:** CI-Workflows (macOS/Linux/Windows), Repro **72 Dateien
  identisch**, SBOM **55 Komponenten / 0 unbekannte Lizenzen**, Selftest
  **21/21**, Verify **29 Checks**, i4 **16/16**, **10 Report-Artefakte /
  70 Release-Dateien**, `signed:false`.

### Zahlen (Endstand R11/R9)

- 660 Tests, rust100+Apps **449/449** (405 + 44), Korpus **462/462**
  (297/98/54/13), CLI **56/56**, cf **124**; Fixpoint **17.698.457 B /
  36,45 s** (c2==c3), Selfhost `whole` **17.695.107 B**;
  Guest **646/897 MiB**, Reserve **~1151 MiB**; Dist **17.700.559 B**.

### Helper-Runde 7 (02.12.2026)

- **Oracle R9:** **197 Fälle** (165 Positivfälle + 32 Compile-Fail):
  **83 grün / 82 rot / 19 abgelehnt / 13 Extension**, `abgelehnt-anders` 0.
  Messung: Differential **23/24** (C-Backend **21/24**, 3 Skips), Fuzz
  **242/260** (Seed 5), Bench **10/10**, Security-Checks **9/9**.
  Neu: O43-Bounds-Matrix, O44-Unit-Ok-Formen, O45-D6/D7-Ränder,
  O47-Messausbau (`btree_entry_default`, `format_hex_width`,
  `option_tuple_local`, `enum_vec_count`; `vec_grow_heavy`,
  `string_split`).
- **Prep R5:** **190 Expected (52 grün / 121 rot / 17 abgelehnt)**;
  C9/C10/C3/D4/P7 konsolidiert.
- **Host-ABI R2:** **136/136** Tests; `fs_roundtrip` als E2E-Test über
  Memory-, Node-, Fake-OPFS- und Import-ABI-Pfad; D6-Abgleich
  Path/Duration/SystemTime/Env; Node-/OPFS-Save-Limits und
  Symlink-Ablehnung. Die File-/Handle-ABI (`FileTable`:
  open/read/write/seek/flush/close) war hostseitig implementiert, damals
  aber noch kein ABI-v1-Import (`File`/`OpenOptions` → ABI-2). Checkliste:
  `hostabi/INTEGRATION.md`.
- **Weitere Zahlen:** Apps **35/35**, Korpus **452/452**
  (297/98/44/13), Security **320/313/0/7** (strict grün), T3-Vendor
  **74 Fälle (73 grün, 1 offen)**, J4 **7/9 Shared+Link**
  (2 MSVC-Skip), Release-Selftest **21/21**.
- **Neue P0-Befunde (Kern, offen):**
  - **Bounds:** Der Fix deckt skalare Loads, String-Paar-Loads und
    Byte-Loads ab (`vec_index_oob`, `vec_string_read_oob`,
    `vec_byte_read_oob` grün). Ältere P0-Notizen, die `LoadByte` noch als
    offen nennen, sind damit überholt. **R9-Stand: 7 rote Fälle:**
    `StoreIndex` (`v[i] = x`, Skalar und String), `LoadAt` (Named-Read,
    Named-Feld, Doppelindex innen/außen) und `StrSlice` (`s[0..hi]` mit
    `hi > len`).
  - **`entry()`-Bindungsform (R9 noch „Write-back“ genannt):**
    `let mut c = m.entry(k).or_insert(0); *c += 1;` wirkt nicht auf die
    Map zurück (Map bleibt 0; Differential `btree_entry_default`: 10000
    statt 10321). Der Kern bindet den Entry-Wert als Kopie.
- **Compat R6 / Docs R4** sind integriert; Docs R5 zog damals die
  öffentlichen Zahlen und Grenzen nach.

### Helper-Runde 8 (02.12.2026)

- **Oracle R10:** **215 Fälle** (183 Positivfälle + 32 Compile-Fail):
  **85 grün / 96 rot / 19 abgelehnt / 15 Extension**, `abgelehnt-anders` 0.
  Messung: Differential **27/28** (C-Backend **24/28**, 4 Skips), Fuzz
  **259/280** (Seed 6), Bench **12/12**, Security-Checks **9/9**.
  Neu: O49-Bounds-Zusatzpfade (4), O50-Entry-Semantik, O52-D6/D7-Ränder,
  O54-Messausbau (`entry_insert_read`, `char_escape_count`,
  `bool_vec_ops`, `string_repeat_count`; `char_iter_loop`,
  `bool_vec_ops`).
- **Prep R6:** **215 Expected (57 grün / 141 rot / 17 abgelehnt)**;
  C9/C10/C3/D4/P7 erweitert.
- **Host-ABI R3:** **141/141** Tests; File-/Handle-ABI **v1**
  (`file_open/read/write/seek/tell/flush/close`, `FileTable` ab fd 3,
  Flags read/write/append/truncate/create/create_new, max. 64 Handles,
  128 MiB pro Datei, Modus-Deny, Default-Deny ohne `fs`), Persistenz über
  Memory/Node/Fake-OPFS. Handles laufen über `file_*`-Importe, nicht über
  den HostEnv-Block; Memory-Modus-Handles und der Kern-Handle-Typ
  (`std::fs::File`/`OpenOptions`) sind offen (ABI-2).
- **Weitere Zahlen:** Apps **35/35**, Korpus **452/452**
  (297/98/44/13), Security **320/313/0/7** (strict grün), T3-Vendor
  **74 Fälle (73 grün, 1 offen)**, J4 **7/9 Shared+Link**
  (2 MSVC-Skip), Release-Selftest **21/21**.
- **Neue P0-Befunde (Kern, offen):**
  - **Bounds:** 3 Pfade sind geprüft (Skalar-Load, String-Paar-Load,
    Byte-Load), **8 Pfadklassen (11 Fälle)** sind offen: `StoreIndex`
    skalar/String/Named/Byte, `LoadAt` Named, Doppelindex-Lesen
    (innen/außen), Doppelindex-Store und `StrSlice` (Ober-/Untergrenze).
  - **`entry()`-Bindungsform:** `let mut c = m.entry(k).or_insert(0);
    *c += 1;` (auch `*c = *c + 1`) schreibt nicht in die Map zurück
    (Map bleibt 0; Differential `btree_entry_default`: 10000 statt 10321).
    **Grün:** Statement-Form (`m.entry(k).or_insert(v);`) und
    `and_modify(|v| *v += 1).or_insert(1)`. **Parse-rot:**
    `*m.entry(k).or_default() += 1`.
  - **`push_str`-Speicher:** kein amortisiertes Wachstum; 10k×4 Zeichen
    (`char_iter_loop`) **2.000.814.080 B ≈ 2,0 GiB Guest** (am 2-GiB-Limit),
    5k ≈ 250 MiB, 200k OOM.
- **Compat R7 / Docs R5** sind integriert; diese Doku-Runde (Docs R6)
  zieht die öffentlichen Zahlen und Grenzen nach.

### Helper-Runde 9 (03.12.2026)

- **Oracle R11:** **229 Fälle** (197 Positivfälle + 32 Compile-Fail):
  **89 grün / 104 rot / 19 abgelehnt / 17 Extension**,
  `abgelehnt-anders` 0. Messung: Differential **29/30** (C-Backend
  **22/30**), Fuzz **278/300** (Seed 7; 1 Symptom
  `matches!`-Literaloperand), Bench **14/14**, Oracle-Security **9/9**.
  Neu: O55-Bounds-Varianten (leerer Vec/invertierte Range),
  O56-Entry-Formen, O57-push-Messreihe, O59-D6/D7-Zusätze und
  O60-Messausbau.
- **String-Store-Bounds-Fix (03.12.2026):** `v[i] = s` auf `Vec<String>`
  prüft `0 <= i < len` und trappt bei OOB (`vec_string_store_oob` grün).
  Damit **Oracle 90 grün / 103 rot** (19 abgelehnt / 17 Extension) und
  **4 von 11 Bounds-Pfadklassen geprüft, 7 offen**. Dist neu gebaut:
  16.862.037 B, SHA `65d3ff76…`; Fixpoint/Selfhost-Größen bleiben der
  letzte Messstand (16.799.728 B / 16.850.364 B).
- **Prep R7:** **240 Expected (63 grün / 160 rot / 17 abgelehnt)**;
  neu grün u. a. `drop_tail_call_move_chain`, `drop_panic_in_drop_vec`,
  `assoc_type_gat_bound`, `string_push_str_10k`,
  `string_push_str_1k_interleaved`, `option_unwrap_or_else_chain`.
- **Apps R7:** **40/40** (39 Korpus-Apps + Regression `app_matrix_nested`
  aus `apps/red/`, jetzt grün); Korpus **457/457** (297/98/49/13),
  rust100+Apps **444/444** (405 + 39), J1 **646/457**.
- **Security:** **325 Fälle / 318 PASS / 0 FINDING / 7 INFO**
  (strict grün); Bereiche: ZIP/Pfad 14, Limits 9, Manifest/Vendor 18,
  Parser 6, Build-Server 5, CLI 33, Fuzz 200, Apps 40.
- **Weitere Zahlen:** T3-Vendor **74 Fälle (73 grün, 1 offen)**,
  J2 **146/146** (16 offen), J4 **7/9 Shared+Link** (2 MSVC-Skip),
  Host-ABI **141/141**, Release-Selftest **21/21**.
- **P0-Bounds (7 offen):** `StoreIndex` skalar/Named/Byte, `LoadAt`
  Named, Doppelindex-Lesen (innen/außen), Doppelindex-Store und
  `StrSlice` (Ober-/Untergrenze) prüfen nicht. Geprüft: Skalar-Load
  (inkl. leerer Vec), String-Paar-Load, Byte-Load und String-Store.
- **P0-`entry()`-Bindungsform:** `entry_count_explicit`,
  `entry_count_100_keys` und `entry_mixed_forms` (Differenz exakt 1)
  bleiben rot; Differential `btree_entry_default`: 10000 statt 10321.
  **Grün:** Statement-Form, `and_modify`, first-wins;
  `*m.entry(k).or_default() += 1` ist parse-rot.
- **P0-`push_str`/`push(char)`:** beide Append-Pfade sind unamortisiert.
  Messreihe 5k×2 → ~250 MiB, 10k×1 → ~500 MiB, 10k×4 → 2,0 GiB
  (am Limit), 40k → 763 MiB/13 s, 100k → 441 s/4-GiB-OOM.
  amortisiertes Wachstum (P2) einzuplanen.
- **Docs R7** zieht die öffentlichen Zahlen, Bounds-/Entry-/push-Grenzen
  und die Host-ABI-File-/Handle-ABI v1 nach.

### Helper-Runden 3–6 (Nachtrag)

- **Runde 6:** Oracle R8 (**174 Fälle: 80/66/19/9**, Differential 20/20,
  Fuzz 223/240, Bench 8/8), Apps R6 (**35/35**: 34 Korpus-Apps +
  Regression), Prep R4 (**165 Expected**), Security **320/313/0/7**
  (strict grün), Compat R5 und Docs R3.
- **Bounds-Fix (nach R8):** Der P0-Befund (OOB-Lesen bei `vec_index_oob`)
  ist für `v[i]`-Lesen von Skalar/String geschlossen: `TExpr::Load` prüft
  `0 <= i < len` und trappt bei OOB (rustc-Parität); der lokale
  Re-Run zählte **81/65/19/9**. Der Byte-Load folgte in R9. **Offen:**
  `StoreIndex` (`v[i] = x`), `LoadAt` (Struct-/Enum-Elemente) und
  `StrSlice`.
- **Host-ABI R1 (vor R2):** Hostseitiger Prototyp `hostabi/`
  (**122/122** Tests; VFS/OPFS/Node, Path/Time/Env/IO, Capabilities,
  ABI v1), noch nicht im Compilerpfad. R2 erweitert auf **136/136** und
  den `fs_roundtrip`-E2E-Pfad (siehe oben).
- **Runde 3:** Oracle R5 (**136 Fälle: 79/35/19/3**, Security 9/9),
  Compat R3 (Zielstatus-Patch, Metriken, Audit v2.612), Apps R3
  (**20/20**: 19 Korpus-Apps + Regression `app_matrix_nested`).
- **Runde 4:** Oracle R6 (**147 Fälle: 79/46/19/3**), Apps R4 (**25/25**:
  24 Korpus-Apps + Regression, 5 neue T2-Apps), Prep R2 (115 Expected),
  Compat R4 (Zielmatrix-Patch) und Docs R2.

## v2.607–v2.611 — Apps, Security, Result

- **v2.607:** `Vec<Vec<T>>` als Parameter; Apps **10/10**.
- **v2.608:** Security-P0: Parser-Tiefe, T4 `package.build`, `/build-native`-Timeout.
- **v2.609:** ZIP-Härtung (absolute Pfade, Duplikate, Symlinks, Namens-/Count-Limits), Probe-Escape-Schutz.
- **v2.610:** Result-Lokale mit Methoden.
- **v2.611:** Result-Annotation und `match f(n) { Ok/Err }`.
- **Integration:** Apps **15/15**, Security **44 PASS / 0 FINDING / 1 INFO**,
  654 Tests, Korpus **429/429**, rust100+Apps **418/418**, CLI **56/56**.
- Fixpoint **16.729.132 B / 32,00 s**; Guest **619/831 MiB**, Reserve **1217 MiB**.

## v2.604–v2.606 — Oracle-P0-Fixes

- **v2.604:** `write!`/`writeln!`-Doppelung, `HashSet::remove -> bool`,
  `%`-Overflow (`MIN % -1` trappt), Pending-Probe-Fix.
- **v2.605:** `?` auf `Option`-Parameter/-Lokale, inkl. None-Propagation
  und Compile-Fail für ungültige Kombinationen.
- **v2.606:** `RefCell::borrow_mut`-Write-back; Mutationen wirken wieder.
- **Integration:** Apps (9/10), Security (31 PASS/13 FINDING), Compat-Audit
  (645 Tests, 421 Korpus, J2 146/16, J4 9/9).
- C-Differential **57 Beispiele**, Korpus **421/421**, rust100+Apps **410/410**,
  CLI-E2E **54/54**, 645 Tests.
- Fixpoint **16.599.937 B / 41,02 s**; Guest **615/827 MiB**, Reserve **1221 MiB**.

## v2.595–v2.603 — Vec-Index und Filter-Ketten

- **v2.595:** `v[i].len()/is_empty()` auf Vec-Elementen (String, `Vec<Vec<T>>`, Feld-Vecs).
- **v2.596:** Doppel-Index `v[i][j]` lesen; C-Emitter-Fix für skalarere Loads.
- **v2.597:** Zuweisung `v[i][j] = x`.
- **v2.598:** `filter(..).position(..)`.
- **v2.599:** `v[i][j].len()/is_empty()`.
- **v2.600:** `lines().filter(..).position(..)`.
- **v2.601:** `filter(..).any/all(..)` inkl. Bool-Rückgabe-Fix (`!all`).
- **v2.602:** `filter(..).find(..)`.
- **v2.603:** `filter(..).last()` und `filter(..).sum()`.
- C-Differential **52 Beispiele**, Korpus **410/410**, rust100 **399/399**,
  CLI-E2E **54/54**, 638 Tests.
- Fixpoint **16.572.606 B / 46,81 s**; Guest **614/826 MiB**, Reserve **1222 MiB**.

## v2.594 — `Vec<Vec<T>>::push(vec![…])`

- Inline-Vec-Literale dürfen direkt als Element in `Vec<Vec<T>>` gepusht
  werden (`v.push(vec![1, 2])`, auch leer und als Ausdruck); gilt für
  Skalar-/String-Innentypen und Feld-Vecs. Zusätzlich native 9-Target-Matrix,
  Reproduzierbarkeit und Browser-P0-Merge (siehe unten).
- **T3-Kernpatch angewendet:** Cargo-Parität für `..`-Pfade, Vendor-Config,
  `package`-Aliase, `[lib] path`, target-aktive Deps, `links`/`staticlib` und
  Crate-Modul-Namensraum; T3 **47/47**, CLI-E2E **54/54**.
- Orakel `vec_push_veclit` (4 Checks, 15), C-Differential 43 Beispiele,
  Korpus 401/401, rust100 390/390, CLI-E2E 54/54 (nach Native-Merge).
- Fixpoint 16.289.688 B / 28,57 s; Guest 606/813 MiB, Reserve 1235 MiB.

## v2.593 — `Option::filter(..)`

- `Option<T>::filter(..)` für skalare Payloads, als Ketten- und
  Methodenform; `is_some`/`is_none`/`unwrap`/`unwrap_or`/`expect` und
  `ok_or_else(..)?` arbeiten auf dem Ergebnis.
- Orakel `option_filter` (10 Checks, 1023), C-Differential 42 Beispiele,
  Korpus 397/397, rust100 389/389.
- Fixpoint 16.283.512 B / 36,92 s; Guest 606/813 MiB, Reserve 1235 MiB.

## v2.592 — `filter`-Ketten bei `min`/`max`

- `iter().filter(..).min()/max()/min_by_key()/max_by_key()/min_by()/max_by()`
  für Vec-Basen; kein Treffer → else-Zweig.
- Orakel `iter_filter_minmax` (10 Checks, 1023), C-Differential 41 Beispiele,
  Korpus 396/396, rust100 388/388.
- Fixpoint 16.245.363 B / 39,47 s; Guest 605/812 MiB, Reserve 1236 MiB.

## v2.591 — verschachteltes `matches!`-Wildcard

- `matches!(x, E::V(Inner::M(_)))` vergleicht nur die innere Variante und
  ignoriert den Payload (rustc-Semantik), inklusive `&&`/`!`-Kombinationen.
- Orakel `matches_nested_wildcard` (11 Checks, 2047), C-Differential 40
  Beispiele, Korpus 395/395, rust100 387/387.
- Fixpoint 16.230.849 B / 39,30 s; Guest 604/811 MiB, Reserve 1237 MiB.

## v2.590 — `macro_rules!`-Repetition mit Literal-Präfix

- Regeln wie `(sum $($x:expr),*)`, `(prod …)`, `(total $($x:expr);*)` und
  `(plus $($x:expr),+)` werden über ihr Literal-Präfix ausgewählt; leere
  `*`-Repetition ist erlaubt, `+` verlangt mindestens ein Item.
- Orakel `macro_rules_literal_repetition` (7 Checks, 127), Compile-Fail 116.
- C-Differential 39 Beispiele, Korpus 394/394, rust100 386/386, CLI-E2E 49/49.
- Fixpoint 16.229.534 B / 27,12 s.

## v2.589 — `iter().rposition(..)`

- Liefert den **letzten** Treffer als `Option<usize>`; nutzbar in
  `if let`, `unwrap_or`, `is_some`/`is_none` und Option-Tails.
- Prädikat: ein Closure-Parameter, `bool`; nur Vec-Basen (nicht
  `lines()`/`chars()`).
- Orakel `iter_rposition` (15 Checks, 32767), C-Differential 38 Beispiele,
  Korpus 393/393, rust100 385/385.
- Fixpoint 16.226.108 B / 34,31 s.

## v2.588 — char-Muster in String-Methoden

- `split(';')`, `split_once(',')`, `find(':')`, `contains(';')`,
  `starts_with('a')`, `replace(':', "-")`, `strip_prefix('!')` und weitere
  String-Methoden akzeptieren ASCII-char-Literale als Muster.
- `trim_matches` behält sein bestehendes char-Lowering.
- Orakel `char_patterns` (15 Checks, 32767), C-Differential 37 Beispiele,
  Korpus 392/392, rust100 384/384.
- Fixpoint 16.225.684 B / 42,18 s.

## v2.587 — `Box<T>`-Felder in Structs und Vec-Elementen

- `Box<i32>`/`Box<String>` (auch `Box<str>` → `String`) als Struct-Feld
  (1 Slot); `Box::new(..)` in Struct-Literalen.
- Gleichheit vergleicht die **Pointees** statt der Pointer, auch für
  `Vec<B>`-Elemente mit Box-Feldern.
- Grenzen: kein direkter Feld-Lesezugriff (`*b.x`), kein
  `Box<Struct/Enum/Vec>` als Feld, keine Mutation durch die Box.
- Orakel `struct_box_fields` (12 Checks, 4095), Compile-Fail
  `box_feld_lesen_lehnt_ab`; C-Differential 36 Beispiele, Korpus 391/391,
  rust100 383/383.
- Fixpoint 16.223.445 B / 52,82 s.

## v2.586 — `count()` über weitere Adapter

- `take(n).count()`, `skip(n).count()`, `rev().count()` und `bytes().count()`
  für die dokumentierte Vec-/String-Teilmenge.
- Orakel `iter_count_adapters` (17 Checks), Regression.
- C-Differential 35 Beispiele, Korpus 390/390, rust100 382/382, CLI-E2E 49/49.
- Fixpoint 16.193.438 B / 54,67 s.

## v2.585 — `cfg`/`cfg_attr` auf Parametern/Variantenfeldern

- `cfg`/`cfg_attr` werden auf Funktionsparametern und Enum-Variantenfeldern
  ausgewertet; bedingtes `self` wird klar abgelehnt.
- Orakel `cfg_attr_params_variants` (55), C-Differential 34 Beispiele.
- Korpus 389/389, rust100 381/381, CLI-E2E 49/49.
- Fixpoint 16.171.998 B / 45,45 s.

## v2.584 — `take_while`/`skip_while`-Count

- `iter().take_while(..).count()` und `iter().skip_while(..).count()` für
  Skalar/String-Elemente; Closure-Parameter, Capture und vorzeitiger Stop
  wie rustc.
- Orakel `iter_while_count` (16 Checks), Regression.
- Korpus 388/388, Fixpoint 16.170.056 B.

## v2.583 — Native-/C-Backend-Härtung

- C-Backend: `LoadAt`/`LoadByte` prüfen die Adresse gegen `RT_MEM_SIZE`
  (`rt_ld_*_ck`, overflow-sicher); keine undeklarierten Locals mehr.
- C-vs-WASM-Differential auf **33 Beispiele** erweitert (inkl. Trap-Parität).
- Native-Plattformmatrix: **8 Targets** (ELF x86_64/aarch64 glibc+musl,
  COFF x86_64/ARM64, Mach-O x86_64/ARM64) mit Objekten und statischen Archiven.
- `build-native --target` erzeugt zusätzlich `static=` (`.a`/`.lib`).
- Neu: `scripts/native_sign.mjs` (Codesign/Notary-Scaffold, `--dry-run`).
- Agent-Limits: `native_c_agent.mjs --timeout-ms`, `--max-zip-bytes`.
- Doku: `docs/native.md`.

## v2.582 — Struct-in-Struct in Vec-Elementen

- `Vec<Struct>`-Gleichheit mit Struct-in-Struct-Feldern (rekursiv, korrekter
  äußerer Stride).
- Orakel `vec_struct_in_struct_eq` (15 Checks), Regression wieder grün.

## v2.581 — C-vs-WASM-Differential

- 16 weitere rust100-Beispiele im C-Differential (32 gesamt).
- 0 Skips/Abweichungen inkl. Trap-Parität.

## v2.580 — Vec-Gleichheit mit nested Payloads

- `Vec<Vec<T>>`/`Vec<Option<T>>`-Gleichheit.
- Weitere verschachtelte Enum-/Vec-Payload-Fälle.

## v2.579 — Vec<Struct> mit Enum-Feldern

- `Vec<Struct>`-Gleichheit akzeptiert Enum-Felder (rekursiv, Depth-Guard).
- `named_elem_eq_stmts`/`texpr` mit relativen Slot-Offsets.

## v2.575–v2.578 — Sprache/Pattern

- v2.578: Vec-Gleichheit inkl. nested Payloads.
- v2.577: `var == var` mit verschachtelten Enum-Payloads.
- v2.576: verschachtelte Enum-Payload-Gleichheit und `matches!`.
- v2.575: `macro_rules!`-Literal-Muster und `expr`-Fragment-Klammerung.
- v2.574: Lint-/Item-Attribute an stabilen Positionen.
- v2.573: Float-Literale mit langen Dezimalstellen (exakte 5^k-Kürzung).

## v2.560–v2.572 — Std/Manifest/Packaging

- v2.572: Manifest-Targets (`[lib] name`, `[[bin]] name`) und
  `[profile.dev/release] debug-assertions`.
- v2.571: `Vec<Struct/Enum>::get_mut` auf Struct-Feld-Vecs.
- v2.570: `get_mut` für Skalar/String mit beliebigem Body.
- v2.569: `Vec<Named>::get_mut` mit beliebigem Body.
- v2.568: `Vec<skalar/String>::iter().find`.
- v2.567: `matches!`-Payload-Literale + `Vec<Named>::iter().find`.
- v2.563: Float-Präzision `{:.p}` im Bereich 1e15…2^53.
- v2.560: statische Bibliotheken `.a`/`.lib` in `build-native`.

## Browser/P0

- Serverloser Builder unter `examples/builder_web/`.
- OPFS-Persistenz, localStorage-Fallback, Reset, Speicheranzeige.
- Service Worker/Offline, Update-Hinweis, `?nosw=1`.
- Fortschritt/Abbruch, Fehlerpanel, ZIP-Import/-Export, ZIP-Download.
- **Lokale Versionen** (`versions.mjs`, max. 8, Export) und **opt-in Diagnose**
  (`telemetry.mjs`, lokal, max. 50 Ereignisse, keine PII).
- **Mobile-Budget:** 64 MiB Standard/Big, ~230 MiB Stress, Budget 512 MiB
  (`guest.mobileOk`).
- Chrome-Headless-Smoke, Firefox-Cross-Smoke; WebKit 27.2 getestet mit
  dokumentiertem Stack-Skip (`webkit-wasm-stack`), bis die Kern-Frames sinken.

## Fixpoint / Selfhost

- Der Compiler kompiliert seinen eigenen Quelltext; `c2 == c3` ist
  byte-identisch.
- Stand v2.612: ca. **16,80 MB** Fixpoint-Artefakt (`c2==c3`
  16.799.728 B); Selfhost `whole` 16.850.364 B; Guest-Peak ca. **620/834
  MiB** (Reserve ~1214 MiB).
- Der Fixpoint ist die stärkste Schranke für Änderungen am Compiler-Kern.

## Migration

### Von v2.5xx auf v2.594

- **Sprache:** Box-Felder in Structs/Vec-Elementen, char-Muster in
  String-Methoden, `rposition`, Makro-Regeln mit Literal-Präfix,
  `Option::filter`, `filter`-Ketten bei `min`/`max` und
  `Vec<Vec<T>>::push(vec![…])` sind neu; keine Breaking Changes an der
  T0/T1-Oberfläche.
- **Native:** `build-native --target` liefert jetzt zusätzlich `static=`; neue
  Skripte `platform_matrix.mjs`/`native_sign.mjs`. Bestehende Aufrufe bleiben
  kompatibel.
- **Browser:** Builder lädt `dist/compiler.wasm`/`dist/wasmrust.js`; bei
  eigenem Hosting `?compiler=`/`?runner=` setzen.
- **Doku:** `docs/native.md`, `tutorial-t0.md`, `std-api.md`,
  `deployment.md`, `faq.md` neu; `docs/README.md` ist der Index.
- **Paket:** `dist/package.json` (`type: module`) und `SHA256SUMS` mitnehmen.

### Breaking Changes

Es gibt keine bewussten Breaking Changes an der T0/T1-Oberfläche. Nicht
unterstützte APIs bleiben klare Fehler; T4 (`build.rs`, Proc-Macros, native
Deps) wird weiterhin abgelehnt.

## Verifikation eines Releases

```sh
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler
./scripts/gate.sh --full
node dist/example.mjs
(cd dist && shasum -a 256 -c SHA256SUMS)
```

`scripts/release.sh` erzeugt `release/` mit Manifest, SBOM, Hashes und
`ATTESTATION.json` (`signed:false`, solange keine Zertifikate vorliegen).
`scripts/release_verify.mjs` prüft die Bindung; `scripts/ci/verify.mjs` prüft
zusätzlich SBOM/Provenienz, `TOOLCHAIN-ADDON.json`/`ASSETS.json`,
Signier-Preflight und `CI-CHECKSUMS.txt`. `scripts/ci/release_reports.mjs`
schreibt `compat/j6-release.json` und `compat/rel-consistency.json`; der
Release gilt erst als konsistent, wenn `i4-release.json`, `rel-verify.json`
und Version übereinstimmen.

## Bekannte Grenzen

- Keine vollständige Rust-Std; siehe [`std-api.md`](std-api.md).
- Panics erzeugen einen Trap ohne Meldung.
- Cross-Link braucht `zig`; ohne zig bleiben Objekte/Archive.
- Codesign/Notary brauchen Zertifikate/Apple-ID.
- Maps/Sets sind Vec-basiert (O(n)); Performance ist nicht LLVM-Niveau.
- **D6:** `std::path`/`std::time`/`std::env` fehlen (Oracle O31/O37;
  **27 rote D6-Fälle**, R11 +2: Path/Duration/SystemTime/Env).
- **D7:** Async nur Ready-Futures; Async-Closures, async Struct-Return und
  `await` in sync-fn sind offen (Oracle O32/O33).
- **Adapter:** verkettete Option-/Result-Adapter bleiben offen; Unit-Ok ist
  vollständig.
- **String-Felder/Tupel-String/`Vec<char>`:** App-Findings, offen.
- **Vec-Index-Bounds:** **23/23 Orakelfälle grün** (Store/Named/Byte/
  VecVec/LoadAt/StrSlice); interne Kopier-/Vergleichsschleifen bleiben
  als Grenze.
- **`entry()`-Bindungsform:** behoben (Entry-Referenz); Inline-
  `*m.entry(..) += 1` und String-Entry-Bindungen bleiben offen.
- **Historischer Stand:** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` war ohne Map-Wirkung; Statement-Form und `and_modify`
  funktionieren.
- **Host-ABI:** Prototyp `hostabi/` (141/141, `fs_roundtrip` +
  File-/Handle-ABI **v1**), aber noch nicht im Compiler-/Glue-Pfad.
  `file_*`-Importe/`FileTable` sind hostseitig fertig; Kern-Handle-Typ
  und `std::fs::File`/`OpenOptions` fehlen (Memory-Modus = ABI-2).
- **`push_str`/`push(char)`:** alloziert pro Aufruf; wiederholtes Anhängen
  ist O(n²) (5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 Zeichen ≈ 2,0 GiB
  Guest, 100k OOM).

## Versionsschema

`VERSION` ist eine fortlaufende Zahl (z. B. `2.583`). Jeder Snapshot enthält
`dist/BUILD-INFO.txt` mit Version, Datum, Wasm-Hash und `source_newest`.
