# Architektur

## Ziel und Randbedingungen

wasmRUST ist ein eigenständiger Compiler für eine definierte Rust-Teilmenge, der
**direkt WebAssembly** emittiert. Der Produktionspfad verwendet weder LLVM noch
`cargo`/`wasm-bindgen`; diese Werkzeuge gibt es nur als Bootstrap-/Vergleichs-
Ausnahme. Der Compiler ist so geschrieben, dass er sich selbst übersetzen kann
(Selfhost): der im WASM laufende Compiler erzeugt seinen eigenen Quelltext erneut
und erreicht einen Byte-Fixpunkt.

Wichtige Randbedingungen:

- Der Compiler-Kern bleibt in der eigenen Rust-Teilmenge (siehe `subset.md`).
- Ausgabe-ZIPs sind immer Store-only (Methode 0).
- Fehlermeldungen sind deutsch und nennen Phase/Funktion/Kontext.
- Kein `anyhow` im Kern; explizite Fehlertypen (`thiserror`) mit Kontext.
- Der Browser-Pfad ist primär: `dist/compiler.wasm` + `dist/wasmrust.js` +
  serverloser Builder.

## Pipeline

```
Rust-Quelltext
   │
   ▼
lexer.rs ── Tokens ──► parser.rs ── AST-Arena ──► typecheck.rs
                                                   │
                                                   ├─ TExpr/TStmt (typisiert)
                                                   ▼
                                                ir.rs (IR-Arenen)
                                                   │
                                                   ▼
                                               irmit.rs (Streaming-Emitter)
                                                   │
                                                   ▼
                                               wasmenc.rs (Bytes/Sections)
                                                   │
                                                   ▼
                                              .wasm-Modul
```

Für den Browser/Node-Weg kommt der Quelltext über `compile_source(ptr, len)` in
den im WASM laufenden Compiler; das Ergebnis ist ein `Vec<u8>` mit dem Modul.
Für den nativen CLI-Weg liest `zipio` das Projekt-ZIP, `backend-wasmrustwasm`
konkateniert die Quelldateien und ruft `compiler::compile`.

```mermaid
flowchart LR
    IN["ZIP / Quelldatei"] --> Z["zipio"]
    Z --> B["backend-wasmrustwasm"]
    B --> C["compiler<br/>Lexer → Parser → Typecheck"]
    C --> IR["ir.rs / irmit.rs"]
    IR --> W["wasmenc"]
    W --> OUT[".wasm + Glue"]
    C --> CC["backend-c"]
    CC --> C99["C99 → clang"]
    C99 --> NAT["native Artefakte"]
```

Die beiden Backends teilen sich den Typecheck/IR-Unterbau; der C-Backend
erzeugt C99 statt Wasm-Bytes.

## Crates

| Crate | Aufgabe |
|---|---|
| `crates/compiler` | Lexer, Parser, Typecheck, IR, Emitter, `wasmenc`, `wasmmeta`, Selfhost-Einstieg |
| `crates/zipio` | ZIP lesen (Store/Deflate), schreiben (immer Store), Pfad-Sanitizer, Limits, Cargo-Root-Erkennung |
| `crates/gluegen` | JS-Glue: `Minimal` (rohe Exporte + Loader) oder `Bindgen` (wasm-bindgen) |
| `crates/backend` | Domänentypen (`BuildOptions`, `CompileOutput`, `GlueMode`, Manifest), Trait `CompileBackend` |
| `crates/backend-wasmrustwasm` | Standard-Backend: `compiler::compile` + `gluegen` Minimal |
| `crates/backend-c` | C99-Emitter für die native Teilmenge (`emit-c`), Tests mit clang |
| `crates/cli` | `wasmrustwasm`-Kommandozeile: build/check/probe/serve/daemon/emit-c/build-native/ir-* |

## Compiler-Module

| Modul | Verantwortung |
|---|---|
| `ast.rs` | AST-Arena: `Expr`-Kinder sind `u32`-IDs (`NO_EXPR = 0`); `AstProgram.exprs` hält die Arena |
| `lexer.rs` | ASCII-Lexer: Tokens, Attribute, Strings/Bytes, Zahlen/Suffixe, Kommentare |
| `parser.rs` | Präzedenz-Climbing, Statements/Ausdrücke, Items (fn/struct/enum/impl/trait/mod/const/static), Muster, Makros |
| `typecheck.rs` | Namensauflösung, Typinferenz, Layout, Lowering nach `TExpr`/`TStmt`; größte Datei |
| `ir.rs` | ID-basierte IR-Arenen (`IrExpr`/`IrStmt`), Lowering aus `TExpr`/`TStmt` |
| `irmit.rs` | Streaming-Emitter: eine Funktion nach der anderen, Encodierung direkt in Bytes |
| `wasmenc.rs` | Byte-Fundament: LEB128, Sections, Header, Instruktionen (kein `wasm-encoder` im Selfhost) |
| `wasmmeta.rs` | Export-/Signatur-Metadaten aus dem erzeugten Modul (für Glue/`.d.ts`/Demo) |
| `lib.rs` | `compile`, `compile_source`, `prepare`, `subset_doc`, Fehler-/Phasencodes |

Der frühere Legacy-Emitter `codegen.rs` ist entfernt; `irmit` ist der einzige
Wasm-Emitter.

## AST-Arena

Der Parser gibt keine tief verschachtelten `Box`-Bäume zurück, sondern eine
Arena:

- `ast::Expr`-Knoten liegen in `AstProgram.exprs`.
- Kinder sind `u32`-Indizes; `NO_EXPR` ist der Nullwert.
- `Stmt`-Felder tragen ebenfalls IDs.
- Der Typecheck bewegt die Arena in `FnCx.exprs` und greift über `ast_of`/`infer_id`
  zu.

Vorteile: wenige Allokationen, stabile IDs, bessere Selfhost-Tauglichkeit. Der
Preis ist, dass man beim Lesen immer die Arena mitführen muss.

## Typen, Slots und Layout

WebAssembly kennt nur wenige Werttypen. Der Compiler bildet alle Composite-Werte
auf **lineare Slots** ab (I32/I64/F32/F64), die in Locals oder im Heap liegen:

- Skalare: 1 Slot.
- `String`: 2 Slots `(ptr, len)`.
- `Vec<T>`: 3 Slots `(ptr, len, cap)`; `Vec<u8>` hat Stride 1.
- Struct: Felder in Deklarationsreihenfolge, jeweils mit ihrem Slot-Bedarf.
- Enum: 1 Tag-Slot + Payload-Slots; das Layout wird pro Variante möglichst
  überlappend (Greedy-Union) gewählt.
- `Option<T>`: synthetisches Enum `__opt_<T>` mit `None`/`Some`.
- `Box<T>`: 1 Zeiger-Slot; der Inhalt liegt im Heap (`alloc` + `StoreAt`).
- Große Parameter-Gruppen werden ab einer Schwelle als Pointer/SlotRange
  übergeben; große Rückgaben laufen über einen Out-Pointer.
- `&mut`-Parameter geben ihre Slots am Ende über die Multi-Return-Liste zurück
  (Copy-back).

Der Typecheck erzeugt `TStmt`/`TExpr` mit Slot-Indizes; der Emitter kennt keine
Namen mehr. Pending-Statements (z. B. Materialisierung von Call-Argumenten)
müssen vor der Verwendung emittiert werden; die Reihenfolge ist eine häufige
Fehlerquelle.

### Slot-Modell (schematisch)

```mermaid
flowchart TB
    S["Skalar<br/>1 Slot"] --> L["Lokale / Heap"]
    STR["String<br/>(ptr, len)"] --> L
    V["Vec<br/>(ptr, len, cap)"] --> L
    E["Enum<br/>Tag + Payload"] --> L
    O["Option&lt;T&gt;<br/>synthetisches Enum"] --> L
    BX["Box&lt;T&gt;<br/>1 Pointer"] --> L
    L --> EM["Emitter<br/>wasmenc"]
```

Große Parameter-Gruppen werden ab einer Schwelle als Pointer/SlotRange
übergeben; große Rückgaben laufen über einen Out-Pointer.

## IR und Emitter

`ir.rs` lowert `TExpr`/`TStmt` in ID-basierte Arenen:

- `IrExpr`/`IrStmt` enthalten Kinder als `u32`.
- Blöcke sind `Vec<u32>`.
- `lower_fn_into` kann Arenen wiederverwenden.

`irmit.rs` emittiert daraus direkt Wasm-Bytes:

- `compile_streamed` prüft, lowert und encodiert Funktion für Funktion.
- `emit_streamed` schreibt Sections und Codebytes.
- `wasmenc` liefert ULEB/SLEB, Namen, Sections und Instruktionen.
- `wasmmeta` liest später Exporte/Signaturen für Glue und `.d.ts`.

Der Streaming-Pfad hält den Speicherbedarf niedrig; der Selfhost-Compiler
profitiert davon besonders.

## Backends

### wasmrustwasm (Standard)

`backend-wasmrustwasm` ist das Standard-Backend:

1. `project_source` löst Cargo.toml, Workspace-Member und Pfad-Dependencies auf
   und konkateniert die Quelldateien.
2. `compiler::compile` erzeugt das Wasm-Modul.
3. `gluegen` erzeugt `<name>.js` (Minimal-Mode) sowie `.d.ts`/`index.html`.

`GlueMode::Minimal` exportiert die rohen Funktionen und einen kleinen Loader.
`GlueMode::Bindgen` ist nur mit wasm-bindgen sinnvoll und wird im
wasmrustwasm-Pfad abgelehnt.

### C-Backend

`backend-c` ist ein C99-Emitter für die native Teilmenge. Er nutzt eine
32-Bit-Speicherruntime (Strings/Vecs/Structs/Enums/Multi-Return) und wird über
`wasmrustwasm emit-c` bzw. `build-native` verwendet. Die Tests kompilieren mit
clang und führen die Binaries aus (ignored Tests).

## Host-ABI / D4 (Prototyp)

`hostabi/` beschreibt die künftige Host-Schicht für D4 (`fs`, `path`, `time`,
`env`, `io`): VFS/OPFS/Node-Adapter, Capability-Flags und ABI v1 mit
`wasmrust.*`-Importen oder HostEnv-Block (Zeiger 1016). Der Prototyp ist
getestet (`node hostabi/run_hostabi.mjs` → **141/141 OK**, inkl.
`fs_roundtrip` über Memory/Node/Fake-OPFS/Import-ABI), aber **nicht** in
`compiler::compile`, den Emitter oder den Glue-Pfad eingebunden. Die
bestehenden Builtins/VFS bleiben aktiv; die File-/Handle-ABI **v1**
(`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
Handles/128 MiB) ist hostseitig fertig und über `file_*`-Importe nutzbar;
der Kern-Handle-Typ und `std::fs::File`/`OpenOptions` fehlen noch
(Memory-Modus-Handles = ABI-2). Die Kern-Anbindung (Path/Duration/
`io::Error`, Result-Signaturen, Result-Match, `HostRuntime`/Capabilities,
Kern-Handle-Typ) ist offen; Checkliste: `hostabi/INTEGRATION.md`. Details:
`hostabi/REPORT.md`, `hostabi/ABI.md`.

## ZIP und Projektform

`zipio` liest Store- und Deflate-ZIPs tolerant, schreibt aber immer Store-only.
Es gelten:

- maximal 4096 Dateien,
- maximal 128 MiB pro Datei,
- maximal 512 MiB gesamt,
- Pfad-Sanitizer: kein `..`, keine absoluten Pfade,
- Cargo-Root: `Cargo.toml` im Root oder genau ein Top-Level-Ordner; tiefere
  Manifeste als Fallback; mehrere Top-Level-Kandidaten sind ein Fehler.

## Selfhost und Bootstrap

Die Bootstrap-Kette:

1. `cargo` baut den nativen Compiler.
2. Der native Compiler kompiliert den Compiler-Quelltext zu `compiler.wasm`.
3. `compiler.wasm` kompiliert denselben Quelltext erneut.
4. Die beiden erzeugten Module sind byte-identisch (Fixpoint `c2 == c3`).

Wichtige Artefakte:

- `target/wasmrustwasm/compiler_project.wasm` — vom Selfhost-Project-Test erzeugt.
- `target/wasmrustwasm/compiler.wasm` — kanonischer Stand (von `check_all`
  kopiert).
- `dist/compiler.wasm` — veröffentlichter Stand (von `scripts/dist.sh` kopiert).

Der Selfhost-Test schreibt den Quelltext in eine Datei und ruft
`scripts/selfhost_build.mjs`/`selfhost_fixpoint.mjs` auf. Der Fixpoint ist der
stärkste Nachweis, dass der Compiler seine eigene Teilmenge beherrscht.

```mermaid
flowchart LR
    SRC["Compiler-Quelltext<br/>+ Bootstrap-Entry"] --> C1["nativer Compiler"]
    C1 --> W1["compiler1.wasm"]
    W1 --> C2["selfhosted Compiler"]
    SRC --> C2
    C2 --> W2["compiler2.wasm"]
    W2 --> C3["selfhosted Compiler"]
    SRC --> C3
    C3 --> W3["compiler3.wasm"]
    W2 -. "c2 == c3" .- W3
```

## Einstiegspunkte

| Pfad | Einstieg |
|---|---|
| CLI | `crates/cli/src/main.rs` → `wasmrustwasm ...` |
| Native Kompilierung | `compiler::compile(src)` |
| Externe Quelle im WASM | `compile_source(ptr, len)` |
| Browser | `dist/wasmrust.js` → `createRunner`/`loadRunner` |
| Builder | `examples/builder_web/` → `app.mjs` → `build_worker.mjs` |
| Selfhost | `crates/compiler/tests/selfhost.rs` + `scripts/selfhost_*.mjs` |

## Weiterlesen

- Wie ändere ich was? → [`development.md`](development.md)
- Tests und Gates → [`testing.md`](testing.md)
- Sprachumfang → [`subset.md`](subset.md)
- Bauen und `dist/` → [`building.md`](building.md)
- Erste Schritte → [`tutorial-t0.md`](tutorial-t0.md)
- Std-API → [`std-api.md`](std-api.md)
- Nativer Pfad → [`native.md`](native.md)
- Deployment → [`deployment.md`](deployment.md)
