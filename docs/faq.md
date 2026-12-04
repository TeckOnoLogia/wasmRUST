# FAQ

## Was ist wasmRUST?

Ein eigenständiger Compiler für eine definierte Rust-Teilmenge, der direkt
WebAssembly emittiert (kein LLVM, kein cargo/wasm-bindgen im
Produktionspfad). Er kann sich selbst kompilieren (Fixpoint).

## Ist das schon 1.0?

Nein. Der aktuelle Stand ist eine **Early Preview** (v2.613). T0/T1 sind
produktiv nutzbar, T2/T3 und die native Signierung sind im Ausbau. Die
goal.md-Metrik liegt bei **29,4 % „done“ / 63,0 % gewichtet** (Stand
v2.613); das ist bewusst konservativ gezählt (ganze Arbeitspakete).

## Wann kommt der nächste öffentliche Stand?

Geplant ist ein Upload **möglichst jeden Freitag** (Best Effort, manuell
durch den Maintainer, Tag `snapshot-JJJJ-MM-TT`). Bis 1.0 sind das
**Pre-Releases**; Zwischenstände können ausfallen. Der letzte Freitagsstand
ist der öffentliche Referenzstand.

## Ist das normales Rust?

Nein. Es ist eine **Teilmenge**. T0/T1 sind voll unterstützt, T2 ist eine
Std-Teilmenge, T3 braucht Vendor-Quellen, T4 wird abgelehnt. Die Details
stehen in [`subset.md`](subset.md) und [`std-api.md`](std-api.md).

## Kann ich mein bestehendes Cargo-Projekt bauen?

Wenn es T0/T1 ist (keine externen Crates, keine Build-Skripte/Proc-Macros):
ja. Bei T2/T3 nur, wenn die verwendeten APIs in der Matrix stehen und
Registry-Crates als `vendor/<name>` vorliegen. `probe` klassifiziert das
Projekt.

```sh
wasmrustwasm probe projekt.zip
wasmrustwasm check projekt.zip --json
wasmrustwasm build projekt.zip -o out.zip
```

## Was bedeutet T4 genau?

`build.rs`, Proc-Macros, native Link-Dependencies und ähnliche
Build-Zeit-Abhängigkeiten. Sie werden im 1.0-Vertrag **abgelehnt**;
`--allow-unsupported` erzwingt den Versuch, ist aber kein Support-Versprechen.

## Warum ist die WASM-Datei so groß?

`compiler.wasm` enthält den gesamten Compiler (Lexer, Parser, Typecheck, IR,
Emitter, Selfhost). Ca. 18,6 MB, gzip ca. 2,4 MB. Das ist der Preis für einen
Compiler, der im Browser ohne Server läuft.

## Wie schnell ist der Browser-Compiler?

Auf einem typischen Laptop: T0-Beispiel ~0,5 s; Stress mit 20.000 Funktionen
~1,3–1,4 s bei ~230 MiB Guest-Peak. Die Budgets stehen im Browser-Smoke.

## Warum trappt mein Programm ohne Meldung?

`panic!`/`assert!`/`unreachable!` erzeugen im Wasm einen Trap. Es gibt derzeit
keine Panic-Meldung/Hook im Browser. Der Trap ist beabsichtigt; die Meldung
ist ein offener C10-Punkt.

## Warum trappt `v[i]` außerhalb der Grenzen?

Für Skalar-, String- und Byte-Lesen prüft der Compiler seit dem Bounds-Fix
`0 <= i < len` und trappt bei OOB wie rustc (`vec_index_oob`,
`vec_string_read_oob`, `vec_byte_read_oob` grün). Seit dem String-Store-Fix
gilt das auch für `v[i] = s` auf `Vec<String>` (`vec_string_store_oob`
grün). Seit dem Kernel-P0-Fix sind **23/23 Bounds-Orakelfälle grün**
(Store/Named/Byte/VecVec/LoadAt/StrSlice). Die `entry()`-Bindungsform
schreibt jetzt zurück; offen bleiben Inline-`*m.entry(..) += 1` (Parser)
und String-Entry-Bindungen (Value-Kopie).

## Gibt es `std::path`/`std::time`/`std::env`?

Teilweise: `std::path` (`Path`/`PathBuf`, `Path::new`, `file_name`, …),
`Duration`/`UNIX_EPOCH` und ein wasm-statisches `std::env` (`var`=Err,
`args`=0) sind im Kern vorhanden. `SystemTime::now()`, Threads und Netz
fehlen; die D6-Plattformorakel sind in dieser Umgebung überwiegend rot
(32 rot, 1 Extension; toolchain-abhängig). `hostabi/` enthält einen
hostseitigen Prototyp für `fs`/`path`/`time`/`env`/`io` mit VFS/OPFS/Node,
Capabilities und ABI v1 (**141/141** Tests), aber noch ohne Anbindung an
`build`/`run`. `fs_roundtrip` läuft als E2E-Test über Memory-, Node-,
Fake-OPFS- und Import-ABI-Pfad. Die File-/Handle-ABI **v1** (`file_*`,
max. 64 Handles/128 MiB) ist hostseitig fertig; im Kern fehlen Handle-Typ
und `std::fs::File`/`OpenOptions`. Checkliste:
`hostabi/INTEGRATION.md`.

## Warum funktioniert `std::fs` im Browser?

Datei-I/O läuft über eine **VFS-ABI** (OPFS/Service Worker), nicht über das
Host-Dateisystem. `read_dir`, `write`, `rename`, `copy` usw. sind in der
Teilmenge über die VFS verfügbar. `std::path` (`Path`/`PathBuf`), `std::time`
(`Duration`/`UNIX_EPOCH`) und `std::env::var` sind offen (D6); `std::thread`,
`std::net` und `Metadata` ebenfalls (D4).

## Warum sind Maps langsamer als in Rust?

`HashMap`/`BTreeMap` sind als Vec-basiert implementiert. Das ist für kleine
und mittlere Projekte ausreichend, aber nicht für hochperformante
Indexstrukturen. BTree-Container sortieren bei der Iteration. Auch
`String::push_str`/`push(char)` allozieren pro Aufruf einen neuen Puffer;
viele Aufrufe in Schleifen sind O(n²) und treiben den Guest-Speicher
(5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 Zeichen ≈ 2,0 GiB, 100k OOM).

## Unterstützt wasmRUST Traits/Generics/async?

Teilweise: Traits mit Bounds/Default-Methoden/Operator-Traits, Generics mit
Monomorphisierung, `dyn Trait` statisch. Async ist eine **Ready-Future-
Teilmenge**: `async fn`/Blöcke, `.await`, `block_on`, `join!`; echte Vtables,
GATs, ein echter Executor/`spawn` sowie Async-Closures und async
Struct-Rückgaben fehlen.

## Kann ich native Binaries bauen?

Ja, über den C-Backend-Pfad:

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Erzeugt C, Shared Library, statische Bibliothek, Binary und optional ein
macOS-`.app`. Cross-Targets: `--target`; Cross-Link braucht `zig`.
Details: [`native.md`](native.md).

## Wie signiere/notarisiere ich eine `.app`?

```sh
node scripts/native_sign.mjs --path out/demo.app --dry-run
node scripts/native_sign.mjs --path out/demo.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

Ohne Zertifikate/Apple-ID bleibt es unsigniert; der Report dokumentiert das.

## Wie aktualisiere ich `dist/`?

```sh
./scripts/check_all.sh     # baut compiler.wasm
./scripts/dist.sh          # erzeugt dist/ + Hashes
```

`dist.sh` verweigert ein veraltetes Wasm (Quellen neuer als Wasm).

## Wie veröffentliche ich?

Das öffentliche Staging wird über `scripts/public_sync.sh` gebaut. Push nur
durch den Owner/Freitagslauf. Keine internen MDs, keine PII.

## Wo finde ich Beispiele?

- `examples/rust100/` — rustc-1.100-Orakel
- `examples/apps/` — kombinierte Apps
- `examples/t3/` — Plattform-/VFS-Fälle
- `examples/builder_web/` — Browser-Builder
- [`tutorial-t0.md`](tutorial-t0.md) — Einstieg

## Wo melde ich Fehler?

Wenn das Repo öffentlich ist: Issue mit Minimalbeispiel, `check --json`-Ausgabe,
Version (`VERSION`), Ziel und erwartetem Verhalten. Keine personenbezogenen
Daten in Issues.
