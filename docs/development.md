# Development and AI onboarding

This page is the entry point for changes to the compiler. It explains where
to add which kind of feature, which rules apply, and how to find bugs.

## Get oriented in 10 minutes

1. [`architecture.md`](architecture.md) — pipeline and crates.
2. [`testing.md`](testing.md) — how to verify changes.
3. [`subset.md`](subset.md) — what the language can and cannot do.
4. `crates/compiler/src/lib.rs` — `compile`, `compile_source`, `prepare`.
5. `crates/compiler/tests/common/mod.rs` — shared E2E sources and calls.

## Repository layout

```
crates/
  compiler/        lexer, parser, typecheck, IR, emitter, wasmenc, wasmmeta
  cli/             wasmrustwasm command line
  backend/         domain types + CompileBackend trait
  backend-wasmrustwasm/  default backend
  backend-c/       C99 emitter (native subset)
  gluegen/         JS glue (minimal/bindgen)
  zipio/           ZIP I/O, limits, Cargo root
examples/
  rust100/         Rust 1.100 oracle (T0/T1)
  apps/            combined apps (T2)
  t3/              platform/native cases
  builder_web/     serverless browser builder
  browser_smoke/   internal browser smoke
hostabi/           D4 host ABI prototype (VFS/path/time/env/IO; internal, not part of this public snapshot)
scripts/           gates, selfhost, build server, runner, P0, dist
compat/            generated reports (corpus, browser, budgets, std matrix)
docs/              this documentation
dist/              ready-to-use package (Wasm + JS + hashes)
```

## Where do I change what?

| Change | File(s) |
|---|---|
| New token/keyword | `lexer.rs` |
| New syntax / statement / expression | `parser.rs` + `ast.rs` (arena nodes) |
| New item (struct/enum/impl/trait/mod/const) | `parser.rs`, possibly `ast.rs` |
| Name resolution / type inference / layout | `typecheck.rs` |
| Lowering to `TExpr`/`TStmt` | `typecheck.rs` |
| New IR operation | `ir.rs` + `irmit.rs` (and possibly `wasmenc.rs`) |
| Wasm byte encoding | `wasmenc.rs` |
| Export/signature metadata | `wasmmeta.rs` |
| JS glue / `.d.ts` / demo | `gluegen` |
| CLI option / error code | `crates/cli/src/main.rs` |
| ZIP/project resolution | `zipio`, `backend-wasmrustwasm` |
| C backend | `crates/backend-c` |
| Host ABI/D4 prototype | `hostabi/` (host, VFS, ABI; not in the core path; internal) |
| E2E test case | `crates/compiler/tests/common/mod.rs` + matching suite |
| Docs | `docs/` and `docs/public-README.md` |

## Workflow for a language feature

1. Write a **minimal example** that fails today. Check whether rustc accepts
   it (subset!) and what result it produces.
2. **Lexer/parser**: token, AST node, parser branch. For patterns, watch
   ordering/disambiguation (struct literal vs. block, `if let`,
   match arms, paths).
3. **Typecheck**: name resolution, types, slots/layout, pending order.
   New `TStmt`/`TExpr` variants first here.
4. **IR/emitter**: `ir.rs` nodes, `irmit.rs` emission, possibly `wasmenc.rs`.
5. **Tests**: positive case in the matching E2E suite, negative case in
   `compile_fail.rs`, possibly a rust100 program.
6. **Gates**: `./scripts/gate.sh --quick`; for core changes selfhost whole +
   fixpoint; for browser changes `browser_smoke.mjs`.
7. **Docs**: update `docs/subset.md`/`usage.md` when behavior
   changes; rebuild `dist/`.

## Style rules

### General

- No comments except where strictly necessary.
- Error messages in German, with function/context; no `unwrap` panics in the
  compiler path where a `CompileError` is possible.
- No `anyhow` in the core; `thiserror` + explicit error types.
- No new dependencies in the compiler core; convenience crates only in CLI,
  tests, or tools.
- Tests with exact values; no "approximate" asserts.
- No personal paths/internal details in public files.

### Selfhost subset

The compiler must compile itself. Therefore additional rules apply in
`crates/compiler/src`:

- No `HashMap`/`HashSet` in the core (use parallel Vecs/indices).
- No iterator adapter chains where an index `while` loop suffices.
- No `Option<Composite>`/`Box` patterns that selfhost does not parse;
  instead sentinels, `has` flags, struct returns, or out parameters.
- No tuple/Result returns with `if let Ok((..))` in hot paths when
  a struct/out-param form is possible.
- AST nodes remain arena IDs; no new `Box` trees.
- Do not confuse enum payloads/layouts with declaration order.
- `&mut` copy-back, pending statements, and String/Vec slots are delicate.

The rules above are the authoritative summary for the compiler core.

## Debug playbook

```sh
# syntax/typecheck
wasmrustwasm check project.zip --json
wasmrustwasm check src/lib.rs

# IR lowering
wasmrustwasm ir-check project.zip
wasmrustwasm ir-emit src/lib.rs -o out.wasm

# C backend
wasmrustwasm emit-c project.zip -o out.c
clang out.c -o app && ./app

# validate / run Wasm
node -e "const fs=require('fs');const b=fs.readFileSync('out.wasm');console.log(WebAssembly.validate(b))"
```

Other tools:

| Tool | Purpose |
|---|---|
| `cargo test ... -- --nocapture` | test output/error messages |
| `tests/differential.rs` | rustc oracle (ignored) |
| `tests/selfhost.rs` | selfhost wall/whole |
| `scripts/selfhost_lint.sh` | subset baseline counters |
| `scripts/arena_stage_probe.mjs` | guest memory per stage |
| `scripts/memory_report.sh` | native allocations/peak |
| `scripts/browser_smoke.mjs` | browser path incl. builder |
| `compat/*.json` | latest reports |

## Invariants and common pitfalls

- **Pending statements:** materializations (call arguments, literals,
  payload copies) must be emitted **before** use. A
  `CallStore` in an `if` branch must not overwrite the condition of another
  statement.
- **Slots:** `String` = `(ptr,len)`, `Vec` = `(ptr,len,cap)`, enum =
  tag + payload, `Option<T>` = synthetic enum. Wrong slot counts lead
  to OOB/traps.
- **Enum layout:** payload offsets are variant-specific and intentionally
  overlap; never assume field order.
- **`&mut`:** copy-back via the multi-return list; check all paths for
  tail/return/`?`.
- **Box:** 1-pointer model; deref only at the intended places; `Box::new`
  allocates and writes slots.
- **If/match values:** unit vs. value form; diverging branches; missing
  `else`.
- **Literals:** strings are interned; mind float suffixes/bits.
- **Comparisons:** `f() == g()` materializes both sides into temps; mind order
  and pending.
- **Selfhost:** New language in the compiler itself often means the
  selfhosted parser/typecheck must support it first. Prefer conservative
  constructs.

## Definition of done

A change is done when:

- the feature works natively and in the browser/Wasm,
- at least one E2E test + one negative case exist,
- `cargo test -p compiler` and the affected crates are green,
- rust100/corpus do not regress,
- for compiler core changes, selfhost whole and fixpoint are green,
- `./scripts/gate.sh --quick` (larger changes: `--full`) is green,
- `wasmrustwasm check` produces good error messages,
- the documentation is updated,
- `target/wasmrustwasm/compiler.wasm` is rebuilt and `dist/` is updated,
- no warnings, no PII, no internal notes in public staging.

## Current state (v2.613)

- 701 tests (gate), rust100+apps **454/454** (405 rust100 + 49 apps),
  CLI E2E **56/56**, corpus **469/469** (t0 297, t1 98, t2 59, t3 15),
  compile-fail 124.
- Apps runner **50/50** (49 corpus apps + internal regression `app_matrix_nested`
  from `apps/red/`, green); oracle **276** (212 green / 0 red /
  32 rejected / 32 extension); security **480 cases / 471 PASS /
  0 FINDING / 9 INFO** (strict green).
- Prep **290 expected** (122/150/17); T3 vendor **105 cases** (102 green, 3 open:
  default-members, glob, build=false); J2 std **146/146** (16 open).
- **Vec index bounds:** `v[i]` reads check `0 <= i < len` for scalars, String
  pairs, and bytes, and trap on OOB (`vec_index_oob`,
  `vec_string_read_oob`, `vec_byte_read_oob` green). Since the
  String-store fix, `v[i] = s` on `Vec<String>` is checked as well
  (`vec_string_store_oob` green). Since the kernel P0 fix, **23/23
  bounds oracle cases are green** (store/named/byte/VecVec/LoadAt/StrSlice).
- **`entry()` binding form (fixed):** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` now writes back (entry reference); `and_modify`, `or_default`,
  two-key and struct-field maps are green. Open: inline form
  `*m.entry(..) += 1` (parser) and String entry bindings (value copy).
- **Unit-Ok (`Result<(), E>`) complete:** annotation, locals, assignment,
  `Ok(())`/`Err(())`, `match` (statement/value), `if let Ok(())`, return, and
  `?` are green; the earlier silent match miscompile is fixed.
- ***App findings closed:** `name(n).len()` (String return chains),
  enum init via `if`, enum field assignment from a call, and
  `Vec<Struct>::sort_by` are green.
- **`push_str`/`push(char)` memory:** stage 1 amortizes String locals
  and by-value `mut String` parameters: 40k/100k → 42–46 ms, guest 64 MiB;
  500k/1M ≈ 44–47 ms. Fallback O(n²) for fields, `Vec<String>`,
  `&mut` params, returns, and Strings with copy/comparison/format in the body.
- **Host ABI (D4):** prototype `hostabi/` (**141/141** tests; VFS/OPFS/Node,
  path/time/env/IO, capabilities, ABI v1); `fs_roundtrip` runs as an
  E2E test via the memory, Node, fake-OPFS, and import-ABI paths. Not yet
  in the compiler path. The file/handle ABI v1 (`file_open/read/write/seek/
  tell/flush/close`, `FileTable`, max. 64 handles/128 MiB) is complete on the
  host side; the core still lacks the handle type and `std::fs::File`/`OpenOptions`.
  Memory-mode handles are ABI-2. Checklist: `hostabi/INTEGRATION.md`.
  The `hostabi/` prototype is **not part of this public snapshot**.
- F12 (`[glue] name`) is validated centrally in `backend::config`
  (`[A-Za-z0-9_-]{1,128}`, no path); the selfhost driver checks the same
  pattern.
- C-vs-WASM differential **61 examples** (0 skips); oracle differential
  **36/36**, fuzz **335/360** (seed 10), bench **20/20**.
- Fixpoint **19,568,935 B / 53.16 s** (c2==c3);
  selfhost `whole` **19,565,493 B**; dist **19,571,032 B**
  (SHA `5c866f60…`).
- Guest **716/985 MiB**, reserve **~1063 MiB** (budget 2 GiB).
- Toolchain: managed Zig **0.13.0**, platform matrix **7/9 shared+link**
  (2 MSVC skips), release self-test **21/21**, repro **72 files**.
- Browser P0: standard/offline/stress green; Firefox 159 green.
- Open expansion areas: language/std remainder (among others adapter chains,
  D6 `std::path`/`std::time`/`std::env`, D7 async edge cases, String
  entry bindings, inline entry form, push fallback paths,
  `Vec<Struct>::sort_by` is green by now),
  host ABI integration including the core handle type, native C, platform,
  browser/deployment, docs/release. Details in `subset.md` and the reports.

## AI notes

- Read tests/sources first, then change; do not "guess" features.
- Before building, check: git-free workflow, no PII, no internal
  MDs in public staging.
- After core changes: rebuild the Wasm, otherwise the freshness guard blocks.
- For conflicting walls: build the smallest repro, use `--nocapture`,
  do not do multiple features at once.
- Public docs remain standalone; internal working notes do not belong
  in `docs/`.

## Further reading

- [`tutorial-t0.md`](tutorial-t0.md) — getting started
- [`std-api.md`](std-api.md) — std API matrix
- [`native.md`](native.md) — C backend/platform
- [`deployment.md`](deployment.md) — deployment
- [`releases.md`](releases.md) — changes
