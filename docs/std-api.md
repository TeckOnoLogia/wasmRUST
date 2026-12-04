# Standardbibliothek — unterstützte APIs

wasmRUST unterstützt eine **definierte Std-Teilmenge**, nicht die vollständige
Rust-Standardbibliothek. Dieses Dokument fasst die wichtigsten APIs zusammen.
Die maschinenlesbare Quelle ist:

- `compat/j2-std-report.json` — 146 verifizierte APIs, 16 offene Einträge
- `compat/std-api-matrix.json` — 1.032 Module / 14.052 Items aus rust-src 1.100

**Stand:** v2.613 (04.12.2026, inkl. Helper-Runden 13/14).
„Verifiziert“ heißt: mindestens ein Korpus-/Testfall belegt die API; es ist
keine Garantie für jeden Sonderfall.

## String / `&str`

| Gruppe | APIs (Auszug) |
|---|---|
| Konstruktion | `String::new`, `String::from`, `str::from_utf8`, `from_utf8_lossy` |
| Länge/Inhalt | `len`, `is_empty`, `chars`, `bytes`, `as_str`, `as_bytes` |
| Ändern | `push`, `push_str`, `pop`, `clear`, `insert`, `insert_str`, `remove`, `truncate`, `retain`, `replace_range`, `split_off` |
| Suchen | `find`, `rfind`, `contains`, `starts_with`, `ends_with`, `split_once`, `rsplit_once`; auch **char-Muster** (`find(':')`, `contains(',')`, …) |
| Zerlegen | `split`, `splitn`, `rsplitn` (Formen), `split_terminator`, `split_whitespace`, `lines`; char-Trenner (`split(';')`) |
| Trim/Case | `trim`, `trim_start`, `trim_end`, `trim_matches`, `to_uppercase`, `to_lowercase` (ASCII) |
| Ersetzen | `replace`, `replacen` (Subset) |
| Konvertieren | `parse` (Teilmenge), `to_string`, `clone` |

**Grenzen:** Case/Trim sind ASCII-praktisch; `String::get_mut` und die
allgemeine `rsplitn`-Methode stehen im j2-Report als offen. `replace` mit
leerem Muster ist ein Trap.

**Performance:** `push_str`/`push(char)` allozieren pro Aufruf einen neuen Puffer (kein
amortisiertes Wachstum); wiederholtes Anhängen in Schleifen ist O(n²).
Messreihe: 5k×2 ~250 MiB, 10k×1 (`push(char)`) ~500 MiB, 10k×4 Zeichen
Stage 1 amortisiert String-Lokale und by-value `mut String`-Parameter
(40k/100k → 42–46 ms, 64 MiB); Fallback O(n²) für Felder, `Vec<String>`,
`&mut`-Param, Rückgaben und Strings mit Kopie/Vergleich/Format.

## `Vec<T>` und Vec-ähnliche Container

| Gruppe | APIs (Auszug) |
|---|---|
| Konstruktion | `Vec::new`, `with_capacity` |
| Länge | `len`, `is_empty`, `clear`, `truncate`, `resize` |
| Elemente | `push`, `pop`, `insert`, `remove`, `swap_remove`, `get`, `first`, `last`; `v[i].len()/is_empty()`, `v[i][j]` lesen/schreiben |
| Sortieren | `sort`, `sort_by`, `sort_by_key`, `sort_unstable` |
| Filtern | `retain`, `dedup`, `drain`, `split_off` |
| Iteration | `iter`, `into_iter`, `iter_mut`, `windows`, `chunks` |
| Sonstiges | `contains`, `extend`, `swap`, `resize` |

`VecDeque`, `LinkedList` und `BinaryHeap` werden über die Vec-Repräsentation
unterstützt (Push/Pop/Front/Back/Peek in der dokumentierten Teilmenge).
`Vec<u8>` hat Stride 1 (echte Byte-Vektoren). `Vec<Vec<T>>` akzeptiert
`v.push(vec![…])` direkt, auch leer und als Ausdruck.

## Collections

| Typ | Unterstützung |
|---|---|
| `HashMap` | `new`, `insert`, `get`, `get_mut`, `contains_key`, `remove`, `len`, `keys`, `values`, `entry` (Subset) |
| `BTreeMap` | wie HashMap + sortierte Iteration + `range` + `into_keys`/`into_values` (Subset) |
| `HashSet` | `new`, `insert`, `contains`, `remove`, `len` |
| `BTreeSet` | wie HashSet + sortierte Iteration |
| `VecDeque` | `new`, `push_back`, `push_front`, `pop_front`, `pop_back`, `front`, `back`, `len` |
| `LinkedList` | Vec-Repräsentation, Push/Pop/Front/Back |
| `BinaryHeap` | `push`, `pop`/`peek` als Max-Heap-Subset |

Maps/Sets sind **Vec-basiert** (O(n)); BTree-Container sortieren bei der
Iteration. Das ist für kleine/mittlere Projekte gedacht, nicht für
Hochlast-Indexstrukturen.

## `Option` / `Result`

| Typ | APIs |
|---|---|
| `Option` | `is_some`, `is_none`, `unwrap`, `expect`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `map`, `and_then(fn)`, `filter(..)`, `take`, `replace` (if-let/Option-Lokale) |
| `Result` | `is_ok`, `is_err`, `unwrap`, `expect`, `unwrap_or`, `map`, `map_err`, `ok`, `err`; Result-Lokale mit skalar/String/benanntem Payload, `match res` (Statement/Ausdruck), `if let Ok/Err`; **Unit-Ok `Result<(), E>` vollständig** (`Ok(())`/`Err(())`, Match, `if let`, Return, `?`) |
| `?` | `Option`/`Result`, `From`-Konvertierung in `?`-Ketten (Teilmenge); slot-kompatible Payloads; `ok_or(..)?`/`ok_or_else(..)?` |

**Result-Grenzen (v2.613):** `Result<(), E>` (Unit-Ok) ist vollständig;
verkettete Adapter (`ok_or`, `ok_or_else`, `map_err`, `and_then`, `filter`,
`take`) werden nur in den dokumentierten Einzel-/Testformen unterstützt.

## Iteratoren

Unterstützt werden u. a.:

- `map`, `filter`, `filter_map`, `fold`, `sum`, `count`, `any`, `all`
- `take_while(..).count()`, `skip_while(..).count()`
- `take(n).count()`, `skip(n).count()`, `rev().count()`, `bytes().count()`
- `find`, `position`, `rposition`, `min`, `max`, `min_by`, `max_by`, `min_by_key`, `max_by_key`
- `filter(..).min()/max()`, `filter(..).min_by_key()/max_by_key()`, `filter(..).min_by()/max_by()`
- `filter(..).position()`, `filter(..).find()`, `filter(..).last()`, `filter(..).any()/all()`, `filter(..).sum()`
- `enumerate`, `rev`, `take`, `skip`, `zip`, `chain`, `flat_map` (Subset)
- `for` über Vecs, Ranges, `split`/`lines`/`split_whitespace`, Adapter-Ketten

Nicht unterstützt sind beliebige Iterator-Trait-Bounds, generische
Adapter-Kombinationen außerhalb der getesteten Muster und echte `spawn`-Tasks.

## Async (D7)

- **Unterstützt:** `async fn`, `async`/`async move`-Blöcke, `.await`,
  `block_on` und `join!` für Ready-Futures (Subset-Intrinsics), inklusive
  Yields in Schleifen/`if`/`match`/`while let`.
- **Offen:** Async-Closures (`|x| async move { .. }`), async-Funktionen mit
  Struct-Rückgabe, `await` in Nicht-`async`-fn sowie echte Executor-/
  Spawn-/Waker-Semantik (Oracle O32/O33). Es gibt keinen IO-/Timer-/
  Thread-Executor.

## Formatierung

- `format!`, `write!`, `writeln!`, `println!`/`print!`
- `{}`/`{:?}`/`{:#?}`/`{:#}`
- Breite, Füllzeichen, Ausrichtung `<`/`>`/`^`
- `{:x}`/`{:X}`/`{:b}`/`{:o}`, Float-Präzision `{:.p}`, `{:e}`/`{:E}`
- `Display`/`Debug` (derive und explizit) für die Teilmenge
- Grenzen: sehr große Float-Magnituden/Präzisionen, vollständige
  Unicode-Formatierung und beliebige Spec-Kombinationen sind offen.

## Dateisystem / VFS

| API | Verhalten |
|---|---|
| `fs::write`, `fs::read_to_string` | In-Memory-VFS |
| `fs::exists`, `fs::remove_file`, `fs::remove_dir`, `fs::remove_dir_all` | VFS |
| `fs::create_dir`, `fs::create_dir_all` | virtuelle Verzeichnisse |
| `fs::read_dir` | VFS-Listing, Pfadnormalisierung |
| `fs::rename`, `fs::copy` | VFS |
| `fs::file_size`, `fs::is_dir`, `fs::is_file` | VFS |

Im Browser wird die VFS über OPFS/Service-Worker angebunden; native Läufe
nutzen den VFS-Mount-Treiber. `std::env`, `time` (außer `Duration`), `thread`, `net`, `Path` und
`Metadata` sind **nicht** Teil der 1.0-Teilmenge. (Hinweis: `std::path`
ist seit v2.613 als String-Alias umgesetzt.)

**D6-Grenzen:** **`std::time::Duration` ist implementiert** (`from_secs`,
`from_millis`, `from_micros`, `from_nanos`, `new`, `from_secs_f64/f32`,
`as_secs/_millis/_micros/_nanos`, `subsec_*`, `as_secs_f64/f32`,
`checked_add/sub/mul/div`, Arithmetik). **`std::env` ist für wasm-Ziele
statisch implementiert:** `var` → immer `Err`, `var_os` → `None`,
`args()` → 0 Argumente, `set_var`/`remove_var` trappen (rustc-wasm-Parität).
**`SystemTime`/`UNIX_EPOCH` ist implementiert:** `UNIX_EPOCH`,
`SystemTime`-i64-Nanosekunden, `checked_add`, `duration_since` plus
`is_ok`/`is_err` und `if let Ok(d)`; `now()` bleibt auf
`wasm32-unknown-unknown` unimplementiert (Trap). **`std::path` ist als
String-Alias implementiert:** `Path`/`PathBuf`, `Path::new` (Identität),
`file_name`/`extension`/`file_stem`/`parent` (Option<String>),
`components()` (split), `starts_with`, `to_string_lossy`; `is_absolute`
matcht rustc-wasm (dort immer `false`). Export-Signaturen mit
`Option`/`Result`/`String`/`Vec` werden unter
`#![deny(improper_ctypes_definitions)]` korrekt abgelehnt (alle sechs
`compile_fail`-Fälle). D6: **28 grün / 0 rot / 6 abgelehnt** (Oracle,
v2.613).

## Host-ABI (D4-Prototyp)

`hostabi/` ist ein hostseitiger Prototyp für `fs`, `path`, `time`, `env` und
`io` (VFS/OPFS/Node-Adapter, Capabilities, ABI v1). Er ist **nicht** in
`compiler::compile`, den Emitter oder den Glue-Pfad eingebunden; die
bestehenden Builtins/VFS bleiben aktiv.

- Tests: `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` ist das End-to-End-Beispiel.
- ABI v1: `wasmrust.*`-Importe oder HostEnv-Block (Memory-Modus, Zeiger
  1016), stabile Fehlercodes, Default-Deny-Capabilities (`clock`, `env`,
  `args`, `cwd`, `fs`, `stdio`).
- Pfade POSIX/UTF-8 und auf die VFS begrenzt; Env nur per Allowlist (keine
  `process.env`-Spiegelung); Clock deterministisch (Default fest).
- `fs_roundtrip` läuft als E2E-Test über Memory, Node-Adapter, Fake-OPFS
  und Import-ABI. Die File-/Handle-ABI **v1** ist hostseitig fertig
  (`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
  Handles/128 MiB, Flags/Modus-Deny); im Kern fehlen Handle-Typ und
  `std::fs::File`/`OpenOptions`. Memory-Modus-Handles sind ABI-2.
- Die Integrationscheckliste (std-Pfade, Path/Duration/`io::Error`,
  Result-Signaturen, Result-Match, HostRuntime/Capabilities, Native-libc,
  Kern-Handle-Typ) steht in `hostabi/INTEGRATION.md`; Details in
  `hostabi/REPORT.md` und `hostabi/API-MATRIX.md`.

## Speicher-/Indexgrenzen

- `v[i]`-Lesen (Skalar/String/Bytes) prüft `0 <= i < len`; OOB → Trap
  (rustc-Parität, `vec_index_oob`/`vec_string_read_oob`/
  `vec_byte_read_oob` grün). Seit dem String-Store-Fix prüft auch
  `v[i] = s` auf `Vec<String>` (`vec_string_store_oob` grün).
- **Bounds-Fälle 23/23 grün (11 Pfadklassen abgedeckt):** `StoreIndex`
  skalar/Named/Byte, `LoadAt` Named, Doppelindex-Lesen (innen/außen),
  Doppelindex-Store und `StrSlice` (Ober-/Untergrenze) sind geprüft.
  Zusätzlich sind `v[i].len()`/`is_empty()` (Index-/Feld-/VecVec-Pfad)
  sowie `Vec::with_capacity`-Groessenüberläufe abgesichert (F13/F14).
- **`entry()`-Bindungsform (behoben):** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` schreibt zurück; Differential **34/34**, Oracle-Entry-Fälle
  grün. Offen bleiben Inline-`*m.entry(..) += 1` und String-Entry-Bindungen.

## Speicher / smarte Pointer

- `Box<T>`: 1-Zeiger-Modell; `Box::new`, Deref-Lesen, `Box::into_raw`/`from_raw`
  (C9-Vorbereitung, noch nicht vollständig)
- `Rc<T>`/`Arc<T>`: Wert-Subset, `clone` = Wertkopie, `strong_count` = 1;
  **kein** Refcount/Sharing
- `Cell<T>`/`RefCell<T>`: Wert-Subset (`get`/`set`/`replace`/`borrow`)
- `Cow<str>`/`Cow<[T]>`: Wert-Subset
- `mem`: `swap`, `replace`, `take`, `forget`, `drop`, `ManuallyDrop`-Subset,
  `needs_drop`, `size_of`/`align_of` (skalare Typen)
- `Drop`-Trait und Auto-Drops für die Teilmenge

## Offene Punkte (j2-Report)

| API/Bereich | Status |
|---|---|
| `Result<(), E>` (Unit-Ok) in Annotation/Lokale/`match`/`if let` | **behoben** (Oracle O68, 9/9 Formen grün) |
| verkettete Option-/Result-Adapter (`ok_or`, `ok_or_else`, `map_err`, `and_then`, `filter`, `take`) | offen (Oracle O21; Einzelformen vorhanden) |
| `String::get_mut`, `String::rsplitn` | offen |
| String-Feld-Methoden (`feld.push_str(..)`, `feld.as_str()` auf lokalem Feld) | offen (Apps-Findings P0; `as_str` auch auf lokaler String-Variable P1) |
| Tupel-Rückgabe mit `String` | offen (Apps-Finding) |
| `Vec<char>` per `collect` | offen (Apps-Finding) |
| `HashMap::iter().next()`, `entry().and_modify` mit String-Defaults | offen (einzelne Formen ggf. vorhanden) |
| `Rc`/`Arc`-Refcount + Drop | bewusst Wert-Subset |
| echte Trait-Objekt-Vtables, GATs | offen (C3) |
| async State-Machine/`spawn` | Teilmenge (Ready-Futures) |
| Async-Closures, async Struct-Return, `await` in sync fn (D7) | offen (Oracle O32/O33) |
| `std::time::Duration` (D6) | **implementiert** (from_*/as_*/subsec_*/checked_*, Arithmetik; Oracle 8/8) |
| `std::env` (`var`/`var_os`/`args`/`set_var`/`remove_var`, wasm-statisch) (D6) | **implementiert** (Err/None/0-Args, set/remove trappen) |
| `std::path` (`Path`/`PathBuf`) (D6) | **implementiert** (Oracle 7/7) |
| `SystemTime`/`UNIX_EPOCH`/`duration_since` (D6) | **implementiert** (Oracle 4/4) |
| Export-ABI-Ablehnung (`Option`/`Result`/`String`/`Vec`) | **implementiert** (deny-Attribut, 6/6) |
| Export-ABI-Ablehnung (`Option`/`Result`/`String`/`Vec`) | offen (6 compile_fail, v2.613) |
| `std::thread`, `std::net`, `Metadata` (D4) | offen |
| Vec-Index-Bounds | 23/23 Orakelfälle grün (Store/Named/Byte/VecVec/LoadAt/StrSlice) |
| `entry()`-Bindungsform (`let mut c = entry().or_insert(0); *c += 1`) | behoben (Entry-Referenz); Inline-`*m.entry(..) += 1`/String-Bindungen offen |
| `push_str`/`push(char)`-Wachstum | offen (O(n²), 10k×1 ≈ 500 MiB, 10k×4 ≈ 2,0 GiB Guest) |
| Unsafe-Pointer-Semantik | offen (C9) |
| `proc-macros`, `build.rs` | T4, im 1.0-Vertrag abgelehnt |

## Wie prüfe ich eine API?

```sh
wasmrustwasm check projekt.zip --json
wasmrustwasm build projekt.zip -o out.zip
```

Bei fehlender API nennt der Typecheck die Methode und den Empfängertyp.
Für neue APIs: [`development.md`](development.md) und [`testing.md`](testing.md).

## Quellen

- `compat/j2-std-report.json` (146/16)
- `compat/std-api-matrix.json` (1.032 Module)
- [`subset.md`](subset.md) — Sprach-/Std-Grenzen
- [`usage.md`](usage.md) — CLI/JS-API
