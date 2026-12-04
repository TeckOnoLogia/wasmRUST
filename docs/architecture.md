# Architecture

## Goal and constraints

wasmRUST is a standalone compiler for a defined Rust subset that emits
**WebAssembly directly**. The production path uses neither LLVM nor
`cargo`/`wasm-bindgen`; those tools exist only as a bootstrap/comparison
exception. The compiler is written so that it can translate itself
(selfhost): the compiler running in WASM reproduces its own source and
reaches a byte fixpoint.

Important constraints:

- The compiler core stays within its own Rust subset (see `subset.md`).
- Output ZIPs are always store-only (method 0).
- Error messages are in German and name the phase/function/context.
- No `anyhow` in the core; explicit error types (`thiserror`) with context.
- The browser path is primary: `dist/compiler.wasm` + `dist/wasmrust.js` +
  serverless builder.

## Pipeline

```
Rust source
   │
   ▼
lexer.rs ── tokens ──► parser.rs ── AST arena ──► typecheck.rs
                                                   │
                                                   ├─ TExpr/TStmt (typed)
                                                   ▼
                                                ir.rs (IR arenas)
                                                   │
                                                   ▼
                                               irmit.rs (streaming emitter)
                                                   │
                                                   ▼
                                               wasmenc.rs (bytes/sections)
                                                   │
                                                   ▼
                                              .wasm module
```

For the browser/Node path, the source enters the compiler running in WASM via
`compile_source(ptr, len)`; the result is a `Vec<u8>` containing the module.
For the native CLI path, `zipio` reads the project ZIP, `backend-wasmrustwasm`
concatenates the source files, and calls `compiler::compile`.

```mermaid
flowchart LR
    IN["ZIP / source file"] --> Z["zipio"]
    Z --> B["backend-wasmrustwasm"]
    B --> C["compiler<br/>lexer → parser → typecheck"]
    C --> IR["ir.rs / irmit.rs"]
    IR --> W["wasmenc"]
    W --> OUT[".wasm + glue"]
    C --> CC["backend-c"]
    CC --> C99["C99 → clang"]
    C99 --> NAT["native artifacts"]
```

Both backends share the typecheck/IR foundation; the C backend
produces C99 instead of Wasm bytes.

## Crates

| Crate | Task |
|---|---|
| `crates/compiler` | Lexer, parser, typecheck, IR, emitter, `wasmenc`, `wasmmeta`, selfhost entry |
| `crates/zipio` | Read ZIPs (store/deflate), write (always store), path sanitizer, limits, Cargo root detection |
| `crates/gluegen` | JS glue: `Minimal` (raw exports + loader) or `Bindgen` (wasm-bindgen) |
| `crates/backend` | Domain types (`BuildOptions`, `CompileOutput`, `GlueMode`, manifest), trait `CompileBackend` |
| `crates/backend-wasmrustwasm` | Default backend: `compiler::compile` + `gluegen` minimal |
| `crates/backend-c` | C99 emitter for the native subset (`emit-c`), tests with clang |
| `crates/cli` | `wasmrustwasm` command line: build/check/probe/serve/daemon/emit-c/build-native/ir-* |

## Compiler modules

| Module | Responsibility |
|---|---|
| `ast.rs` | AST arena: `Expr` children are `u32` IDs (`NO_EXPR = 0`); `AstProgram.exprs` holds the arena |
| `lexer.rs` | ASCII lexer: tokens, attributes, strings/bytes, numbers/suffixes, comments |
| `parser.rs` | Precedence climbing, statements/expressions, items (fn/struct/enum/impl/trait/mod/const/static), patterns, macros |
| `typecheck.rs` | Name resolution, type inference, layout, lowering to `TExpr`/`TStmt`; largest file |
| `ir.rs` | ID-based IR arenas (`IrExpr`/`IrStmt`), lowering from `TExpr`/`TStmt` |
| `irmit.rs` | Streaming emitter: one function after another, encoding directly into bytes |
| `wasmenc.rs` | Byte foundation: LEB128, sections, header, instructions (no `wasm-encoder` in selfhost) |
| `wasmmeta.rs` | Export/signature metadata from the generated module (for glue/`.d.ts`/demo) |
| `lib.rs` | `compile`, `compile_source`, `prepare`, `subset_doc`, error/phase codes |

The former legacy emitter `codegen.rs` is removed; `irmit` is the only
Wasm emitter.

## AST arena

The parser does not return deeply nested `Box` trees but an arena:

- `ast::Expr` nodes live in `AstProgram.exprs`.
- Children are `u32` indices; `NO_EXPR` is the null value.
- `Stmt` fields also carry IDs.
- The typecheck moves the arena into `FnCx.exprs` and accesses it via
  `ast_of`/`infer_id`.

Advantages: few allocations, stable IDs, better selfhost suitability. The
price is that you always have to carry the arena while reading.

## Types, slots, and layout

WebAssembly knows only a few value types. The compiler maps all composite
values onto **linear slots** (I32/I64/F32/F64) that live in locals or on the
heap:

- Scalars: 1 slot.
- `String`: 2 slots `(ptr, len)`.
- `Vec<T>`: 3 slots `(ptr, len, cap)`; `Vec<u8>` has stride 1.
- Struct: fields in declaration order, each with its slot requirement.
- Enum: 1 tag slot + payload slots; the layout is chosen per variant with as
  much overlap as possible (greedy union).
- `Option<T>`: synthetic enum `__opt_<T>` with `None`/`Some`.
- `Box<T>`: 1 pointer slot; the content lives on the heap (`alloc` + `StoreAt`).
- Large parameter groups are passed as a pointer/SlotRange above a threshold;
  large returns go through an out-pointer.
- `&mut` parameters return their slots at the end via the multi-return list
  (copy-back).

The typecheck produces `TStmt`/`TExpr` with slot indices; the emitter no longer
knows any names. Pending statements (e.g. materialization of call arguments)
must be emitted before use; the ordering is a frequent source of errors.

### Slot model (schematic)

```mermaid
flowchart TB
    S["scalar<br/>1 slot"] --> L["locals / heap"]
    STR["String<br/>(ptr, len)"] --> L
    V["Vec<br/>(ptr, len, cap)"] --> L
    E["enum<br/>tag + payload"] --> L
    O["Option&lt;T&gt;<br/>synthetic enum"] --> L
    BX["Box&lt;T&gt;<br/>1 pointer"] --> L
    L --> EM["emitter<br/>wasmenc"]
```

Large parameter groups are passed as a pointer/SlotRange above a threshold;
large returns go through an out-pointer.

## IR and emitter

`ir.rs` lowers `TExpr`/`TStmt` into ID-based arenas:

- `IrExpr`/`IrStmt` contain children as `u32`.
- Blocks are `Vec<u32>`.
- `lower_fn_into` can reuse arenas.

`irmit.rs` emits Wasm bytes directly from them:

- `compile_streamed` checks, lowers, and encodes function by function.
- `emit_streamed` writes sections and code bytes.
- `wasmenc` provides ULEB/SLEB, names, sections, and instructions.
- `wasmmeta` later reads exports/signatures for glue and `.d.ts`.

The streaming path keeps memory usage low; the selfhost compiler benefits
from this in particular.

## Backends

### wasmrustwasm (default)

`backend-wasmrustwasm` is the default backend:

1. `project_source` resolves Cargo.toml, workspace members, and path
   dependencies, and concatenates the source files.
2. `compiler::compile` produces the Wasm module.
3. `gluegen` produces `<name>.js` (minimal mode) as well as `.d.ts`/`index.html`.

`GlueMode::Minimal` exports the raw functions and a small loader.
`GlueMode::Bindgen` only makes sense with wasm-bindgen and is rejected in the
wasmrustwasm path.

### C backend

`backend-c` is a C99 emitter for the native subset. It uses a
32-bit memory runtime (strings/Vecs/structs/enums/multi-return) and is used via
`wasmrustwasm emit-c` or `build-native`. The tests compile with clang and run
the binaries (ignored tests).

## Host ABI / D4 (prototype, internal)

`hostabi/` describes the future host layer for D4 (`fs`, `path`, `time`,
`env`, `io`): VFS/OPFS/Node adapters, capability flags, and ABI v1 with
`wasmrust.*` imports or a HostEnv block (pointer 1016). The prototype is
tested (`node hostabi/run_hostabi.mjs` → **141/141 OK**, including
`fs_roundtrip` via memory/Node/fake OPFS/import ABI), but is **not** wired into
`compiler::compile`, the emitter, or the glue path. The existing
builtins/VFS remain active; the file/handle ABI **v1**
(`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
handles/128 MiB) is complete on the host side and usable via `file_*` imports;
the core handle type and `std::fs::File`/`OpenOptions` are still missing
(memory-mode handles = ABI-2). The core integration (path/Duration/
`io::Error`, Result signatures, Result match, `HostRuntime`/capabilities,
core handle type) is open; checklist: `hostabi/INTEGRATION.md`. Details:
`hostabi/REPORT.md`, `hostabi/ABI.md`. This prototype is **not part of this
public snapshot**.

## ZIP and project shape

`zipio` reads store and deflate ZIPs tolerantly but always writes store-only.
The following apply:

- at most 4096 files,
- at most 128 MiB per file,
- at most 512 MiB total,
- path sanitizer: no `..`, no absolute paths,
- Cargo root: `Cargo.toml` in the root or exactly one top-level folder; deeper
  manifests as fallback; multiple top-level candidates are an error.

## Selfhost and bootstrap

The bootstrap chain:

1. `cargo` builds the native compiler.
2. The native compiler compiles the compiler source to `compiler.wasm`.
3. `compiler.wasm` compiles the same source again.
4. The two generated modules are byte-identical (fixpoint `c2 == c3`).

Important artifacts:

- `target/wasmrustwasm/compiler_project.wasm` — produced by the selfhost project test.
- `target/wasmrustwasm/compiler.wasm` — canonical state (copied by `check_all`).
- `dist/compiler.wasm` — published state (copied by `scripts/dist.sh`).

The selfhost test writes the source to a file and calls
`scripts/selfhost_build.mjs`/`selfhost_fixpoint.mjs`. The fixpoint is the
strongest proof that the compiler masters its own subset.

```mermaid
flowchart LR
    SRC["compiler source<br/>+ bootstrap entry"] --> C1["native compiler"]
    C1 --> W1["compiler1.wasm"]
    W1 --> C2["selfhosted compiler"]
    SRC --> C2
    C2 --> W2["compiler2.wasm"]
    W2 --> C3["selfhosted compiler"]
    SRC --> C3
    C3 --> W3["compiler3.wasm"]
    W2 -. "c2 == c3" .- W3
```

## Entry points

| Path | Entry |
|---|---|
| CLI | `crates/cli/src/main.rs` → `wasmrustwasm ...` |
| Native compilation | `compiler::compile(src)` |
| External source in WASM | `compile_source(ptr, len)` |
| Browser | `dist/wasmrust.js` → `createRunner`/`loadRunner` |
| Builder | `examples/builder_web/` → `app.mjs` → `build_worker.mjs` |
| Selfhost | `crates/compiler/tests/selfhost.rs` + `scripts/selfhost_*.mjs` |

## Further reading

- How do I change what? → [`development.md`](development.md)
- Tests and gates → [`testing.md`](testing.md)
- Language scope → [`subset.md`](subset.md)
- Building and `dist/` → [`building.md`](building.md)
- First steps → [`tutorial-t0.md`](tutorial-t0.md)
- Std API → [`std-api.md`](std-api.md)
- Native path → [`native.md`](native.md)
- Deployment → [`deployment.md`](deployment.md)
