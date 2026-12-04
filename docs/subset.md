# Rust-Teilmenge

wasmRUST unterstützt eine **definierte Teilmenge** von Rust, nicht die ganze
Sprache und nicht das ganze Ökosystem. Dieses Dokument beschreibt den aktuellen
Stand (Version siehe [`../VERSION`](../VERSION)). Es ist die ausführliche
Referenz; die eingebaute Kurzfassung `subset_doc()` im Compiler ist historisch
und nicht maßgeblich.

## Projekt-Tiers

| Tier | Bedeutung | Status |
|---|---|---|
| **T0** | keine externen Abhängigkeiten, keine Build-Skripte | voll unterstützt |
| **T1** | nur Pfad-Abhängigkeiten/Workspace-Member | voll unterstützt |
| **T2** | Standardbibliothek/System-APIs | Teilmenge (dieses Dokument) |
| **T3** | Registry-/Vendor-Abhängigkeiten | `vendor/<name>` bzw. `.cargo/config.toml`; `[lib] path`, `package`-Aliase, Feature-Isolation |
| **T4** | `build.rs`, Proc-Macros, native Deps (`links`, `staticlib`) | **wird abgelehnt** |

`probe` klassifiziert ein Projekt; `build`/`check` lehnen T4 und Registry-Deps
ohne Vendor-Quellen ab. `--allow-unsupported` erzwingt den Versuch.

T3 ist mit **105 Fällen (102 grün, 3 offen)** getestet. Offen sind
`workspace-default-members` (wird ignoriert), `members = ["crates/*"]`
(Glob) und `package.build = false` (bleibt T4).

## Items

- **Funktionen:** `fn`, `pub`, `extern "C"`, `#[no_mangle]`, Generics,
  `where`-Klauseln, Lifetimes werden übersprungen, `&self`/`&mut self`,
  `&mut`-Parameter mit Copy-back, mehrere Rückgabewerte über Tupel/Structs.
- **Structs:** benannte Felder, skalare Felder, `String`, `Vec<T>`, `Option<T>`,
  benannte Struct-/Enum-Felder, `Box`-Felder, `#[derive(...)]` (u. a. Debug,
  Clone, PartialEq), Struct-Literale, Update-Syntax `..basis`, Feld-Ketten.
- **Enums:** Unit-, Tupel- und Struct-Varianten; Payloads aus Skalaren, Strings,
  Vecs, Options, Box, benannten Structs/Enums, Tupeln; `#[default]`;
  synthetische `__opt_*` für Option.
- **Impls:** inhärente Methoden, Trait-Impls, generische Impls, assoziierte
  Funktionen/Konstanten, `Self`, Methoden auf Primitiven (Teilmenge).
- **Traits:** Deklarationen, Supertraits, Default-Methoden, Bounds
  (`PartialEq`, `PartialOrd`, `Eq`, `Ord`, `Copy`, `Clone`, `Default`, u. a.),
  Operator-Traits (`Add`/`Sub`/`Mul`/`Div`/`Rem`/`Neg`), `Display`, `Debug`,
  `Iterator`-Implementierungen, `From`/`Into`/`TryFrom`/`TryInto`, `Error`.
- **Module:** `mod x;`, Inline-Module, `#[path]`, `use`-Gruppen, Glob-Importe,
  `as`-Aliase, `pub`/`pub(crate)`/`pub(in ...)`, verschachtelte Pfade,
  `crate::`/`self::`/`super::`.
- **Konstanten/Statics:** `const`, `const fn`-Teilmenge, Const-Eval (Arithmetik,
  Kontrollfluss, Enum-Werte, Schleifen, Zuweisungen), `static`, `static mut`
  als typisierte Wasm-Globals.
- **Makros:** `macro_rules!`-Teilmenge (0–2 Parameter, Literal-Muster,
  Fragment-Spezifizierer, Repetitionen, Literal-Präfixe vor Repetitionen mit
  `,`/`;`-Separatoren, Hygiene-lite); Standardmakros
  `format!`, `vec!`, `matches!`, `assert!`, `assert_eq!`, `assert_ne!`,
  `panic!`, `todo!`, `unimplemented!`, `include_str!`, `include_bytes!`,
  `include!`, `concat!`, `stringify!`, `write!`, `writeln!`, `cfg!`.
- **Attribute:** `#[no_mangle]`, `#[derive(...)]`, `#[cfg(...)]`/`cfg_attr`,
  `#[path]`, `#[default]`, Lint-/Item-Attribute (`allow`, `warn`, `deny`,
  `forbid`, `expect`, `doc`, `must_use`, `inline`, `cold`, `track_caller`,
  `non_exhaustive`, `deprecated`, `repr`, `rustfmt::skip`) werden toleriert.
  `export_name`, `link_section`, `global_allocator`, `panic_handler`, `start`,
  `target_feature`, `test` bleiben Fehler.

## Statements und Kontrollfluss

- `let`/`let mut` mit/ohne Annotation, Shadowing, Block-Scopes.
- Zuweisung, Compound-Zuweisung (`+=`, `-=`, `*=`, `/=`, `%=`, Bit-/Shift-
  Varianten), Feld-/Index-Zuweisung.
- `if`/`else`/`else if`, `if let`, `else if let`, `while`, `while let`, `loop`,
  `for` über Ranges und Iteratoren, `break`/`continue` (auch mit Wert bei
  `loop`), `return`, `let-else`.
- `match`:
  - Enum-Varianten (unit/Tupel/Struct), verschachtelte Muster, Or-Patterns,
    Guards, `@`-Bindungen, Catch-all, `..`-Rest, Slice-Muster,
    Referenzmuster, Literale (int/String/Bool), Tupel;
  - verschachtelte Enum-Payload-Gleichheit (`E::V(Inner::U)`,
    `E::V(Inner::M(5))`), auch in `matches!` und `Vec<Struct>`-Vergleichen;
    tiefere Kombinationen sind noch offen;
  - Exhaustiveness-Prüfung; nicht abgedeckte Varianten sind ein Compile-Fehler;
  - `match` als Statement und als Ausdruck.
- Blöcke als Ausdruck, Tail-Ausdrücke, frühe Returns, divergierende Zweige.

## Ausdrücke

- Arithmetik, Vergleich, Bit-Operationen, `&&`/`||` (Short-Circuit), unäres
  `-`/`!`, `as`-Casts (inkl. saturierender Float→Int-Casts).
- Funktions-/Methodenaufrufe, Feld-/Index-Zugriff, Ketten, Tupel, Arrays,
  Struct-/Enum-Literale, `vec![...]`/`vec![x; n]`, Ranges `a..b`/`a..=b`.
- Closures (Ausdrucks- und Block-Body, Tupel-Parameter, `return` in
  Selektoren/Folds), Iterator-Adapter (siehe unten).
- `?` auf `Option`/`Result`, `unwrap`/`expect`/`unwrap_or`/`unwrap_or_else`/
  `map`/`map_err`/`and_then`-Teilmengen, `matches!`.
- Result-Lokale mit skalaren, String- und benannten Payloads; `match res`
  (Statement und Ausdruck), `if let Ok/Err`; `?` mit `From`-Konvertierung,
  wenn die Payload-Slots zusammenpassen.
- `format!` mit `{}`, `{:?}`, `{:#?}`, Breite, Füllzeichen, Ausrichtung,
  `{:x}`/`{:X}`/`{:b}`, Float-Präzision, benannte Argumente; `Display`/`Debug`
  für eigene Typen (derive oder explizit).
- `panic!`/`assert!`/`unreachable!` erzeugen einen Trap (ohne Panic-Meldung).

## Async und Futures (Teilmenge)

- `async fn`, `async`/`async move`-Blöcke, `.await`, `block_on` für
  ready-Futures, `join!`-Executor.
- Yields in Schleifen/`if`/`match`/`while let` werden als Zustandsmaschine
  loweriert; verschachtelte Schleifen und Yields in `if let` sind abgedeckt.
- Kein echter IO-/Timer-/Thread-Executor, keine Netz-/Datei-Futures; die
  Future-Trait-Objekte sind auf die ready-Teilmenge beschränkt.

## Trait-Objekte und `impl Trait`

- `dyn Trait` wird statisch dispatchet (Teilmenge), inkl. `&mut dyn` mit
  Copy-back; keine echten Vtable-/Dynamic-Dispatch-Semantik.
- `impl Trait`-Rückgaben für skalare/String-Teilmenge; generische Funktionen
  werden monomorphisiert.
- Assoziierte Typen/Konstanten werden toleriert/aufgelöst, soweit die
  Teilmenge sie braucht; GATs sind nicht unterstützt.

## Typen

| Typ | Unterstützung |
|---|---|
| `i32`, `i64`, `f32`, `f64`, `bool` | voll |
| `u8`/`u16`/`u32`/`u64`/`usize`/`isize` | über `i32`/`i64` (Cast/Normalisierung) |
| `char` | als `i32`-Codepunkt (ASCII-Praxis) |
| `String`, `&str` | 2 Slots `(ptr,len)`; viele Methoden |
| `Vec<T>`, `VecDeque`, `LinkedList`, `BinaryHeap` | Vec-Repräsentation; Teilmenge |
| `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet` | Vec-basiert; Teilmenge |
| `Option<T>`, `Result<T,E>` | synthetische Enums; Payloads skalar/String/Struct/Enum/Vec; Result-Lokale/`match res`; **Unit-Ok `Result<(), E>` vollständig** (`Ok(())`/`Err(())`, Match, `if let`, Return, `?`) |
| Tupel, Arrays, `[T; N]`, Const-Generics | Teilmenge |
| `Box<T>` | 1-Zeiger-Modell; `Box::new`, Deref-Lesen, Box-Felder in Structs/Vec-Elementen (Vergleich über Pointees) |
| `Rc<T>`, `Arc<T>`, `Cell<T>`, `RefCell<T>` | Wert-Subset, **kein** Refcount/Sharing |
| `Cow<str>`, `Cow<[T]>` | Wert-Subset |
| `MaybeUninit<T>` | skalares Subset |
| eigene Structs/Enums | voll im Rahmen der Feld-/Payload-Regeln |

## Standardbibliothek (Auszug)

- **String:** `new`, `from`, `len`, `is_empty`, `push`, `push_str`, `pop`,
  `clear`, `clone`, `as_str`, `to_string`, `find`, `rfind`, `contains`,
  `starts_with`, `ends_with`, `trim`/`trim_start`/`trim_end` (ASCII-WS),
  `split`/`splitn`/`rsplitn`/`split_once`/`rsplit_once`/`split_terminator`/
  `split_whitespace`, `lines`, `chars`, `bytes`, `replace`, `replacen`,
  `to_uppercase`/`to_lowercase` (ASCII), `repeat`, `insert`, `insert_str`,
  `remove`, `truncate`, `retain`, `replace_range`, `strip_prefix`/`strip_suffix`,
  `get(a..b)`, `parse`-Teilmengen, `from_utf8`/`from_utf8_lossy`/`Utf8Error`;
  **char-Muster** (ASCII) in `split`/`splitn`/`rsplit`/`find`/`rfind`/
  `contains`/`starts_with`/`ends_with`/`replace`/`strip_prefix`/`strip_suffix`.
- **Vec:** `new`, `with_capacity`, `push`/`pop`, `insert`/`remove`/`swap_remove`,
  `len`/`is_empty`/`clear`/`truncate`/`resize`, `get`/`first`/`last`,
  `iter`/`into_iter`/`iter_mut`, `sort`/`sort_by`/`sort_by_key`/`sort_unstable`,
  `retain`/`dedup`/`drain`/`split_off`/`windows`/`chunks`/`swap`/`extend`,
  `contains`/`any`/`all`/`count`/`filter`/`map`/`fold`/`sum`/`min`/`max`/
  `min_by`/`max_by`/`min_by_key`/`max_by_key`/`enumerate`/`rev`/`take`/`skip`/
  `take_while`/`skip_while`/`take(n).count`/`skip(n).count`/`rev().count`/
  `bytes().count`/`filter(..).min`/`max`/`min_by`/`max_by`/`zip`/`chain`/
  `position`/`rposition`/`find`; `Vec<Vec<T>>::push(vec![…])`;
  `v[i].len()/is_empty()`, `v[i][j]` lesen/schreiben,
  `filter(..).position/find/last/any/all/sum`.
- **Option/Result:** `is_some`/`is_none`, `unwrap`/`expect`, `unwrap_or`/
  `Result`-Lokale/Methoden und `match` `Ok`/`Err`,
  `unwrap_or_else`/`unwrap_or_default`, `map`/`map_err`, `and_then`, `filter`
  (skalare Payloads), `ok_or`/`ok_or_else`, `?`, `is_ok`/`is_err`.
- **Formatierung:** `format!`, `write!`/`writeln!`, `Display`/`Debug` (derive
  und explizit), Breite/Ausrichtung/Füllzeichen, Hex/Bin/Oktal, Float-Präzision,
  `{:e}`/`{:E}`-Teilmenge.
- **fs/VFS:** `fs::write`, `read_to_string`, `exists`, `remove_file`,
  `remove_dir`, `remove_dir_all`, `create_dir_all`, `read_dir`, `rename`,
  `copy`, `file_size`/`is_dir`/`is_file`; In-Memory-VFS und OPFS-Anbindung.
- **mem/Drop:** `swap`, `replace`, `take`, `forget`, `drop`, `ManuallyDrop`-
  Subset, `needs_drop`; `Drop`-Trait und automatische Scope-/Overwrite-Drops
  für die Teilmenge (Struct-/Enum-Felder, Vec-Elemente, Bind-Drops).
- **Rc/Cell:** `Rc::new`, `Rc::clone` (Wertkopie), `strong_count` = 1,
  `Cell::get/set/replace`, `RefCell::borrow/borrow_mut` (Wert-Subset).

## Nicht unterstützt (bewusst)

- **T4:** `build.rs`, Proc-Macros, native Link-Dependencies.
- **Registry-Crates** ohne `vendor/<name>`-Quellen.
- **Ganzes Rust/LLVM:** keine beliebigen Sprachfeatures, keine Makro-Expansion
  außerhalb der Teilmenge, kein `unsafe`-Vollprogramm.
- **Threads/Netz/Zeit/Prozess:** `std::thread`, `std::net`, `std::time`,
  `std::process`, echte Dateisystem-Sandbox jenseits der VFS.
- **Echte Trait-Objekt-Vtables**, GATs, vollständige Refcount-/Sharing-Semantik
  (`Rc`/`Arc` sind Wert-Subset, kein Sharing/Refcount; der `Drop`-Trait selbst
  wird für die Teilmenge unterstützt).
- **Panic-Meldungen:** `panic!`/`assert!` trappen ohne Text.
- **Unicode-Vollabdeckung:** Case/Trim/Format sind ASCII-praktisch; keine
  vollständige Unicode-Locale-/Normalisierungs-Schicht.
- **Performanz:** Maps/Sets sind Vec-basiert (O(n)); BTree-Sortierung ist
  insertion-sortiert. Für kleine/mittlere Projekte gedacht.

## Bekannte Einzelgrenzen (v2.613)

Diese Fälle sind bewusst noch offen und werden sauber abgelehnt; sie sind
nicht als „geht schon“ zu lesen:

- **Unit-Ok:** `Result<(), E>` ist vollständig unterstützt (Oracle O68,
  9/9 Formen grün); keine Grenze mehr in Annotation/Lokale/`match`/`if let`.
- **Adapterketten:** verkettete Option-/Result-Adapter wie `ok_or`,
  `ok_or_else`, `map_err`, `and_then`, `filter`, `take` (Oracle O21);
  Einzelformen und getestete Ketten bleiben verfügbar.
- **D6 Plattform:** `std::time::Duration` ist implementiert (from_*/as_*/
  subsec_*/checked_*, Arithmetik; Oracle 8/8). **`std::env` ist wasm-statisch
  implementiert** (`var`=Err, `var_os`=None, `args()`=0, `set_var`/`remove_var`
  trappen). **`SystemTime`/`UNIX_EPOCH`/`duration_since` ist implementiert.**
  **`std::path` ist implementiert:** `Path`/`PathBuf` als String-Alias,
  `Path::new`, `file_name`/`extension`/`file_stem`/`parent`, `components()`,
  `starts_with`, `to_string_lossy`; `is_absolute` = rustc-wasm (`false`).
  Export-Signaturen mit `Option`/`Result`/`String`/`Vec` werden unter
  `#![deny(improper_ctypes_definitions)]` abgelehnt (6/6 compile_fail).
  D6: **28 grün / 0 rot / 6 abgelehnt** (Oracle, v2.613).
  `SystemTime::now()` ist auf `wasm32-unknown-unknown` ohnehin
  unimplementiert.
- **D7 Async-Randfälle:** Async-Closures (`|x| async move { .. }`),
  async-Funktionen mit Struct-Rückgabe und `await` in Nicht-`async`-fn sind
  offen (Oracle O32/O33). `async fn`/Blöcke, `.await`, `block_on` und
  `join!` für Ready-Futures funktionieren.
- **Vec-Index-Bounds:** Der R8-Befund las vor dem Fix bei `v[i]` außerhalb
  der Grenzen OOB und lieferte 0. Seit dem Kern-Fix prüft das Lesen für
  Skalar, String-Paare und Bytes `0 <= i < len` und trappt bei OOB
  (rustc-Parität; `vec_index_oob`, `vec_string_read_oob` und
  `vec_byte_read_oob` grün). Seit dem String-Store-Fix prüft auch
  `v[i] = s` auf `Vec<String>` die Grenzen (`vec_string_store_oob` grün).
  **Bounds-Fälle 23/23 grün (11 Pfadklassen abgedeckt):** `StoreIndex`
  skalar/Named/Byte, `LoadAt` Named, Doppelindex-Lesen (innen/außen),
  Doppelindex-Store und `StrSlice` (Ober-/Untergrenze); dort ist kein
  Bounds-Check vorhanden.
- **`entry()`-Bindungsform (behoben):** `let mut c = m.entry(k).or_insert(0); *c += 1;`
  in einer Schleife zählt nicht in die Map zurück (Map bleibt 0; rustc
  zählt korrekt). Das ist ein offener P0-Kernbefund (Oracle
  `entry_count_explicit`/`map_entry_count`, Differential
  `btree_entry_default`). Das skaliert (100 Schlüssel: 0 statt 100) und
  zeigt sich in der Mischform als exakt ein fehlender Zähler (1221 statt
  1222). **Nicht betroffen:** die Statement-Form
  `m.entry(k).or_insert(v);` und
  `and_modify(|v| *v += 1).or_insert(1)` funktionieren.
  `*m.entry(k).or_default() += 1` ist parse-rot.
- **String-Felder:** `feld.push_str(..)`/`feld.as_str()` auf einem lokalen
  String-Feld sind noch offen (Apps-Findings P0). `push_str` auf einer lokalen
  `String`-Variable funktioniert; `as_str` auf einer lokalen String-Variablen
  ist ebenfalls offen (P1).
- **Tupel-String:** Tupel-Rückgaben mit `String`-Elementen
  (`-> (String, String)`) sind noch offen; zwei getrennte Rückgaben oder ein
  Struct sind die Umgehung.
- **`Vec<char>`:** `collect::<Vec<char>>()` ist offen; `Vec<i32>` mit
  Codepunkten oder `chars()`-Schleifen sind die Umgehung.

## Semantische Grenzen

- **Float-Literale:** exakte 5^k-Kürzung, sonst korrekt gerundete
  Einzeldivision; extrem lange Mantissen (>2^53) können 1 ulp abweichen.
- **Float-Formatierung:** Teilmenge; große Magnituden/Exponenten ggf. Traps
  oder abweichende Darstellung.
- **Integer:** Rust-Überlaufverhalten der Teilmenge; Division durch Null und
  `INT_MIN / -1` trappen.
- **Strings:** ASCII-Trim/Case; `replace` mit leerem Muster ist ein Trap.
- **Vec-Index-Speicher:** Lesen `v[i]` (Skalar/String/Bytes) und
  Schreiben `v[i] = s` auf `Vec<String>` sind bounds-geprüft (OOB
  trappt); `StoreIndex` skalar/Named/Byte, `LoadAt`, Doppelindex-Store
  und `StrSlice` bleiben ungeprüft (siehe Einzelgrenzen).
- **`push_str`/`push(char)`-Performance:** jeder Aufruf alloziert einen neuen Puffer
  (kein amortisiertes Wachstum); wiederholtes Anhängen in Schleifen ist
  O(n²) und treibt den Bump-Allocator. Messreihe: 5k×2 ~250 MiB,
  10k×1 (`push(char)`) ~500 MiB, 10k×4 Zeichen (`char_iter_loop`)
  Stage 1 amortisiert String-Lokale/Parameter (40k/100k → 42–46 ms, 64 MiB); Fallback O(n²) für Felder/Vec/&mut/Rückgaben.
  Große Texte in einem Zug bzw. mit `format!` aufbauen.
- **Maps:** Einfügereihenfolge bei HashMap; BTree iteriert sortiert.
- **Speicher:** Bump-Allocator, kein Freigeben; Guest-Memory wächst bis 2 GiB.
  Große Projekte brauchen entsprechend Memory.

## Selfhost-Teilmenge

Der Compiler selbst muss in der Teilmenge bleiben. Für Änderungen an
`crates/compiler/src` gilt zusätzlich:

- keine neuen Crates/Abhängigkeiten im Kern (nur CLI/Tests/Tools dürfen
  Komfort-Crates nutzen),
- keine `HashMap`/Iterator-Adapter/`Box`-Muster, die der Selfhost nicht
  unterstützt (siehe `development.md`),
- deutsche Fehlermeldungen, explizite Fehlertypen statt `anyhow`,
- neue Sprachfeatures nur mit Tests in der eigenen Teilmenge,
- nach Änderungen Fixpoint/Selfhost-Gate laufen lassen.

## Unterstützung prüfen

```sh
wasmrustwasm check projekt.zip --json
wasmrustwasm probe projekt.zip
```

Für den Browser: Projekt in den Builder laden; Fehler nennen Phase und Stelle.
Die Testkorpusse (T0/T1/T2/T3) liegen unter `examples/` und werden über
`scripts/corpus.sh --report` geprüft.

## Weiterlesen

- [`tutorial-t0.md`](tutorial-t0.md) — erster Build
- [`std-api.md`](std-api.md) — Std-APIs und offene Punkte
- [`native.md`](native.md) — nativer Pfad
- [`deployment.md`](deployment.md) — Auslieferung
