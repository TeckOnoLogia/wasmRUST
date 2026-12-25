# wasmRUST

> **Status: Early Preview (version 3.014).** This is a defined Rust
> subset (T0–T3), not full Rust. T0/T1 are production-usable; T2/T3,
> C9/C10/C3/D4, and native signing are still being expanded.
> Independent project — not affiliated with the Rust project or the Rust
> Foundation.

A standalone compiler for a Rust subset that emits **WebAssembly directly**
(no LLVM, no cargo/wasm-bindgen in the production path) and **compiles
itself**: the compiler running in WASM reproduces its own source byte-for-byte
(fixpoint `c2 == c3`).

It accepts a ZIP/Rust project and returns a store-only ZIP containing
`<name>.wasm`, `<name>.js` (minimal glue), `<name>.d.ts`, and `index.html`.
There is also a **serverless browser builder** (project → Wasm directly in the
page) and a native C backend path.

**Version:** 3.014 · snapshot/Wasm hash: `dist/BUILD-INFO.txt`

## Weekly upload

The plan is to publish an updated project snapshot to the public repository
**on as many Fridays as possible** — best effort, manually by the maintainer.
Every upload is tagged `snapshot-YYYY-MM-DD`; the latest Friday snapshot is
the public reference. Some weeks may be skipped. Until the 1.0 release, uploads
are marked as **pre-release**. The public weekly plan is in
[`NEXT-WEEK.md`](NEXT-WEEK.md).

**Status v3.014 (2026-12-18, including named results of Option<Struct>/Option<Enum>::map_or/map_or_else (struct/enum defaults, closures, chains and inline fields), speed checkpoint (FnCx 315→198 slots, module 24.87 MB, release fixpoint 70.6 s, guest peak 1,287 MiB, reserve 761 MiB), float exponent precision 16–256 with exact rounding, float precision 17–256, signed exponent literal helper detection, string-match guards with side effects/pending expressions, unannotated struct `if` expressions, method privacy (private methods rejected across modules), struct-`if` with diverging branches (return/panic!/unreachable!/else-if), memory checkpoint: parser token/source copies, guest peak 1,594 → 1,428 MiB, including `addr_of!`/`addr_of_mut!` on Vec element fields, Vec/field-Vec indices, field places, nested `offset_of!`, `transmute` turbofish source literals, custom struct/enum + String elements in unannotated tuple `if` expressions, tuple target assignments on `Vec<Struct/Enum>` elements, deeper tuple target paths (multi-field chains after index and double indices), direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`), tuple target assignments on nested field chains and field-vec indices, `split_at` Vec annotations `(&[T], &[T])`, custom struct/enum elements in unannotated tuple `if` expressions, custom struct/enum elements in tuple locals and destructuring, tuple target assignments on struct fields and Vec indices (`(p.x, p.y) = ...`, `(v[0], v[1]) = ...`), literal `Some(..)`/`None` scrutinees in `match`/`if let` with a block-init pending fix, unannotated tuple `if` expressions with mixed default/suffix literals, guards and `panic!`/`unreachable!` arm values in string-valued matches, unannotated tuple locals from `?` (`let t = mkq(n)?; let (a, b) = t;`, `t.0`/`t.1`, String/mixed tuples), tuple-pattern type annotations with `?`/`split_once`/`split_at` init (`let (a, b): (i32, i32) = mkq(n)?;`), `match` on `Option<Enum>` variables with inner enum patterns and bindings (`Some(E::A(v))`, `Some(F::Y(y))`), tuple target assignments `(a, b) = ...` (swap, `&mut` calls, String tuples, `_` placeholders), string-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings, tuple `if` expressions in lets, destructuring and field access, unannotated empty `Vec::new()`/`vec![]` element-type inference from later `push`, string concatenation with `+`/`+=` on variables, fields and Vec elements, string operations and comparisons on field results of chains (`mks(n).0.len()`, `==`, `starts_with`), tuple-pattern type annotations `let (a, b): (i32, i32) = ...`, tuple-local destructuring `let (a, b) = t`, tuple field .0/.1 on chain expressions and unannotated tuple lets from calls, unannotated vec! lets and Vec clone() aliases, String assignment s = <map_or/unwrap_or/String methods> and clone() chains, String-returning Option<Struct>/Option<String> map_or/map_or_else, call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains, Option<Struct>/Option<Enum> map_or/map_or_else, field access on chain expressions, raw pointer methods on chain receivers, Instant::checked_duration_since match guards and Option<Duration> lets, matches! guards on SystemTime::duration_since/elapsed, match guards on SystemTime::duration_since/elapsed, custom Option<Struct>/<Enum> adapter chains and clone() receivers, raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq, for loops over filter+rev+enumerate/step_by, inline/unannotated Option<Struct>::and_then with conditional bodies, for loops over filter+rev+take/skip bounds, Option<E>::map with match over payload enum literals and enum value matches, inline if-let on var-rooted Option map/filter->map chains, Option<String>::zip with clone/some-literal arguments, Option<Struct>/<Enum> block-body closures, chain unwrap lets and is_some_and/is_none_or predicates, Option<Struct>/<Enum> map/and_then struct/enum literals and clone() terminal chains, option-returning call adapters map/filter/unwrap/comparison, Option<T>::clone and Option<Struct>/<Enum>::zip, Option<Struct> parameters in free functions, methods and mut params with call arguments, Option<Struct>/Option<Enum> logical adapters or/or_else/and/xor, split_once/rsplit_once map/filter chains, for pipeline map/filter over Vec<Named> struct/enum elements, Option<Struct>/Option<Enum> rest with unwrap_or_else, Option<Enum>::unwrap_or/unwrap_or_default and and_then if/match/block bodies, Option<Struct> adapter rest with inline filter().map() chains, and_then String/None and Option<Enum>::unwrap/expect, Option<Struct>/Option<Enum> adapters with unwrap/expect/unwrap_or/unwrap_or_default, map, filter and and_then, for pipeline filter with take/skip/enumerate/step_by, for iterator pipeline with multiple skip/take and map with skip/take/enumerate, if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied(), Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain, for iterator pipeline with enumerate/rev/skip/take in correct order, String::trim_end_matches with String patterns, for loops over rev().take()/skip(), skip()/take() inside rev() in collect and sum/count, skip()/take() at arbitrary positions in Vec iterator chains, Vec iterator adapter chains with more than 2 adapters, rev() between Vec iterator adapters in collect and sum/count, Vec<String> enumerate().map(..).collect() with String target, Vec<String> enumerate().sum/count with String elements, Vec iterator enumerate().map/filter().sum/count, Vec iterator enumerate().rev() collect, Vec iterator enumerate().map/filter().collect(), Option copied/cloned on Vec/field/map lookups, Option-valued if bodies in option adapters, string-option and_then with Option<scalar> results, String-option map with scalar results, Option<String>/Option<&str> locals as source for string-option adapters, Option<&str> lookup adapters filter/or/and/xor/or_else/and_then, Option local adapters in expression position and closure parameter shadowing, Option scalar adapters filter/or/and/xor/or_else/and_then on Vec lookups, scalar Option map/map_or/map_or_else on Vec lookups and unannotated Option lets, String::push non-char diagnostic and SystemTime::elapsed Result forms, scalar field Vec lookups/pop and push_back/push_front, Result-match for SystemTime::duration_since Ok/Err, field Vec<String> push_back/push_front via emit_str_vec_push, field Vec<String> lookups first/last/get/pop with map/predicates/discard, Option<String> lookup map and is_some_and/is_none_or predicates, VecDeque/LinkedList<String> push_back/push_front and front/back Option<String>, Vec<String>::pop for if-let/annotated+unannotated lets/comparisons/chains/discard, SystemTime duration_since Err path with e.duration() and expect chain, Option discard for peek/front/back/first/last on BinaryHeap/VecDeque/LinkedList/Vec, Vec pop discard statements and `let _ =` for Vec/VecDeque/LinkedList/BinaryHeap, wildcard let `let _ =` for mutating String/Vec methods and String pop, pop closure adapters is_some_and/is_none_or/unwrap_or_default/unwrap_or_else on String vars/fields, field pop chain methods without frame growth, trim_start_matches string patterns, String::clear and String::pop statements/field options, String field methods round 2 (split_once/rsplit_once field if-let, mutating field methods, rustc truncate no-op), String field methods and field option chains, Option<String> local comparisons and string chain methods, Path expression chains, PathBuf::new/as_path and path helper injection, Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH, String split_once/rsplit_once option chains, tuple locals and unwrap_or let-tuples, Option<String> values for map insert/remove and == None on Option<String> sources, HashMap/BTreeMap insert/remove option chains, locals and get_mut predicates, String::find/rfind option chains and locals, Option<String> container chains (Vec<String>/Map-String), HashMap/BTreeMap get option chains, Vec first/last/get option chains, Option<&str> locals for get/strip_prefix/strip_suffix, Vec/VecDeque/LinkedList/BinaryHeap Option method chains, Option<&str> methods for get/strip_prefix/strip_suffix, String into_bytes + Vec<u8> copy fix, chars/bytes next_back + rev terminals, Duration mul/div f64/f32, Instant checked_duration_since direct chains, Result local is_ok_and/is_err_and, Option<String> is_some_and/is_none_or, split next_back + rsplit_terminator char, Instant duration_since direct chains, split next/last closures, Duration abs_diff, split next/last unwrap, Instant saturating_duration_since, Duration saturating_sub fix, Option<String>::map, Instant checked_duration_since, Option scalar unwrap_or_default, from_utf8 is_err_and, from_utf8 is_ok_and, from_utf8 unwrap_or_else, ASCII classification, duration_since defaults, ASCII case compare, Instant duration_since and sleep mock, from_utf8 match, Path/Vec join expressions, Option string tuple literals, Option<String> methods, split_once option locals, env args rest forms, char to_digit, env current_dir, Path extension, char is_digit/is_control, Path file_name/file_stem/parent, split_once let-tuples, Path::read_dir alias, get_or_insert expressions, Instant elapsed subset, SystemTime elapsed/chains, Option replace/insert/get_or_insert, Option zip, Option filter/is_some_and, Option xor, Option or/and, Result ok/err, Option map/and_then/or_else, String::split_at, Path::strip_prefix component semantics, Path::starts_with component semantics, Path::ends_with component semantics, fs::write bytes, Path::with_file_name + to_path_buf, Path convenience methods, fs::read bytes, fs::read_to_string result methods, fs::read_to_string result forms, for matches, for splitn, for rsplit_terminator, float exp precision <1e-4, small floats <1e-4 + lexer exact negative exponents, String to_owned, env unwrap_or_default, {:.p} any magnitude + lexer exact exponents, {:.p} >= 1e22, float display < 1e23, Vec join compare, for rsplit, matches next/last/nth, Vec iter position compare, chars/bytes rev position, rsplit_terminator next/last/nth, rsplit next/last/nth, lines/split nth, split nth, splitn/rsplitn next/last, bytes rposition, chars/bytes position, split_terminator next/last, split_whitespace next/last, lines next/last option, split next/last option, rev/enumerate+skip/take count, bytes nth option, next/last is_some/is_none, to_degrees/to_radians, find/rfind option compare, bytes next/last option, chars last option, rev/enumerate count, map/filter-map count, split filter count, replacen char patterns, rsplit collect, find/rfind as values, to_ascii_case string aliases, chars enumerate/char_indices, env result methods, lines/split skip/take collect, Vec iter collect chains, String::from_iter, String::replacen, skip/take chain adapters, trailing rev after adapters, {:e} precision < 1e22, Vec<char> chains, filter/map adapter chains, float display/debug magnitudes < 1e22, Vec<u8> from bytes chains, the Path subset, bytes map collect, bytes views and bytes iteration, chars map collect, chars filter collect, string collect from chars, splitn collect, Vec::capacity/extend_from_slice/fill, Duration foundations, float magnitudes >= 9.2e18, struct statics with Vec fields, methods on struct statics, struct statics, iterator adapters over array statics, for/iter over array statics, const/static arrays `[T; N]`, `{:.16}` float precision, literal receivers for parse, `?` on parse, str::parse as Result locals, documented J2 boundaries for proc-macros/build.rs, flat_map with field/call closures, flat_map with Vec-variable closures, flat_map collect, flat_map-lite sum/count, fold over Vec<String>, min_by/max_by for Vec<String> with rustc tie semantics, min/max for Vec<String>, split_at tuple variables, match-split_at guards, match split_at value form, split-match guards, match split_first/split_last, Vec::split_last, Vec::split_first, Vec::split_at, filter().map().step_by() for sum/count/collect, filter().map().count() and rev().filter().map(), step_by().filter() and filter().step_by() for sum/count/collect, step_by().sum()/collect(), the step_by iterator adapter and chars().rev() loops, Vec::binary_search and String::chars().nth, Option::map_or/map_or_else and String::matches(pat).count, trait-object vtables for heterogeneous layouts via pointer/thunk ABI, Rc/Arc refcount with Drop, rustc-compatible return-before-drop ordering, the rustc-style ptr,len,cap layout for all String struct fields and Vec<String> elements, gate --extended, and prep message harmonization):** **1252** compiler tests, rust100+apps **454/454**
(405 + 49), corpus **469/469**
(297/98/59/15), cf **157**, CLI E2E **56/56**, 61 C differential examples,
oracle **276** (212/0/32/32) with differential **327/434**, fuzz
**360/360** (seed 10), and bench **20/20**, security **480 cases / 474 PASS /
0 FINDING / 6 INFO** (strict green),
apps runner **50/50**, Prep **294 expected** (269/5/20), T3 vendor
**114 cases** (114/114). Fixpoint **27,829,960 B** (c2==c3), selfhost `whole`
**27,824,987 B**; guest **228/1098/1444 MiB** (2 GiB budget); dist
**27,830,644 B** (SHA `1d5d8482…`). Toolchain: managed
Zig **0.13.0**, platform matrix **7/9 shared+link** (2 MSVC skips),
release self-test **21/21**; goal **44/35/2/4** (51.8 % done-only / 75.9 % weighted).

## What v3.014 can do

- **String layout:** String **struct fields** (incl. generic/`@vtup`),
  **`Vec<String>` elements** (12 bytes), **String locals**, **String
  parameters and returns**, and **`Option<String>`/`Result<String,_>`
  payloads** use rustc-style `ptr,len,cap` records; callers pass the cap (or
  0) and functions return it. To keep the selfhost browser stack margin, the
  compiler receiver `FnCx` was reduced by 20 slots by bundling parallel
  metadata tables, and the numeric method-dispatch block of
  `infer_methodcall` now lives in a separate helper (browser big stack
  minimum 0.70 MB). The global 512–768 cap table was removed in v2.626:
  every String local grows through its own cap slot (`base+2`); string
  assignments reset the cap to 0, and non-3-slot payload binds fall back to
  an always-reallocating append. Vec<String> element cap slots (bytes 8–11
  of each 12-byte record) are written explicitly (0 on push/store/collect/
  insert/get_mut) and moved as a third word by swap/sort/dedup/retain;
  in-place growth on elements (`v[i].push_str(..)`/`v[i].push(..)`) loads the
  element record, grows via its cap slot (bounds-checked) and writes
  ptr/len/cap back.
- **Restricted viewers:** `examples/fallback/index.html` is a fully static
  app gallery (no WebAssembly, no WebGL, no external scripts); the browser
  demos link to it. The project uses no WebGL; only WebAssembly is required.

- **Result payloads:** Result locals with scalar, String, and named
  payloads; `match res`, `if let Ok/Err`, and `?` chains with
  `From` conversion (slot-compatible). **Unit-Ok (`Result<(), E>`) is
  complete** — annotation, locals, assignment, `Ok(())`/`Err(())`,
  match (statement/value), `if let Ok(())`, return, and `?`.
- **App findings closed:** `name(n).len()`, enum init via `if`,
  enum field assignment from a call, and `Vec<Struct>::sort_by`.
- **`std::time::Duration`:** from_*/as_*/subsec_*/checked_* and arithmetic
  (oracle 8/8); **`std::env`** is WASM-static (`var`=Err, `var_os`=None,
  `args()`=0, `set_var`/`remove_var` trap; oracle 7/7);
  **Option adapters** `ok_or(..)?`, `and_then(fn)`, `filter`, `take`/`replace`;
  `v.push(<call>)`, `Vec<Struct>::swap`, `matches!(EnumLit, ..)`, and
  `field.push_str(..)`, `m.remove(k).is_none()/is_some()`,
  `s.get(a..b)`, `s.chars().collect()`, `v.drain(a..b).collect()`,
  `fold`/`zip` over `Vec<Struct>`, and `SystemTime`/`UNIX_EPOCH`.
- **Hardened names:** `[glue] name` is validated against
  `[A-Za-z0-9_-]{1,128}` (no path/newline/quote); this closes path
  traversal, ZIP slip, and JS/HTML injection through the name (F12).
- **Stability:** oracle R13/R14 (**276** cases: 212/0/32/32), security
  **480/473/0/7**; the String-store fix closes `v[i] = s` on
  `Vec<String>` (OOB traps).
- **Host-ABI prototype (D4, internal):** the mainline repository contains a
  `hostabi/` prototype with VFS/OPFS/Node, path/time/env/IO, capabilities,
  and ABI v1 (**141/141** tests); `fs_roundtrip` runs as an E2E test over
  memory, Node, fake OPFS, and import ABI paths. It is **not part of this
  public snapshot** and not yet in the compiler/glue path. The file/handle
  ABI v1 (`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
  handles/128 MiB) is complete on the host side; the core handle type and
  `std::fs::File`/`OpenOptions` are missing. Checklist: internal
  `hostabi/INTEGRATION.md`.
- **Apps:** 50 apps under `examples/apps/` (JSON, INI, CSV, ledger,
  scheduler, template, diff, matrix, …); the apps runner is **50/50** green,
  including the internal regression `app_matrix_nested` (from `apps/red/`).
- **Language/std:** traits/generics/display, Vec/map subset, VFS,
  formatting, async ready futures; details in `docs/subset.md` and
  `docs/std-api.md`.
- **Native:** C99 emitter, cross targets, static archives, shared
  libraries, package manifest, and signing scaffold.
- **Release status:** native binaries are currently **unsigned** (no
  certificates/Apple ID in the repository); checksums are included. Public
  uploads are **pre-releases** until 1.0.

## Use it now (`dist/`)

`dist/` contains the built compiler and the JS driver:

```
dist/compiler.wasm     the compiler
dist/wasmrust.js       ESM driver (createRunner/loadRunner/compile/run)
dist/example.mjs       minimal Node example
dist/SHA256SUMS        checksums
```

```sh
node dist/example.mjs
# run(5) = 6
```

Or in the browser:

```js
import { loadRunner } from './dist/wasmrust.js';

const runner = await loadRunner();          // loads ./compiler.wasm
const wasm = runner.compile(source);        // Uint8Array
const value = await runner.run(source, 'run', [5]);
```

## Browser builder (serverless)

`examples/builder_web/` compiles a project entirely in the browser
(Web Worker + `compiler.wasm`, no build server): editor, multi-file projects,
progress/cancel, `run(n)` preview, download as `.wasm`/`loader.js`/ZIP,
project import/export, OPFS persistence, and an offline service worker.

```sh
./scripts/dist.sh
python3 -m http.server 8000
# -> http://localhost:8000/examples/builder_web/
```

Details: `docs/browser.md`.

## Release/CI and toolchains

- `.github/workflows/ci.yml` tests macOS ARM64, Linux x86_64, and Windows
  x86_64 with pinned toolchains; `release.yml` builds release artifacts
  (tag `v*` or manual, publish opt-in).
- `node scripts/ci/selftest.mjs` checks workflows, reproducibility, SBOM,
  signing dry-run, and release verification.
- `toolchains/zig.json` + `wasmrustwasm toolchain install zig@0.13.0` make
  Zig a managed cross-toolchain addon (cache/offline/SHA256).
- Details: `docs/ci.md`, `docs/release-handoff.md`, `docs/native.md`.

## Build from source

```sh
# Rust 1.100 + wasm32 target, Node 20+
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler

./target/debug/wasmrustwasm build app.zip -o out.zip
./target/debug/wasmrustwasm check app.zip --json
./target/debug/wasmrustwasm probe app.zip

# ready-to-use package
./scripts/dist.sh
```

Native execution: `wasmrustwasm build-native app.zip -o dir --binary <export>`
(C99 emitter + clang). Other entry points: `serve` (HTTP build server),
`daemon` (JSON-RPC), `ir-check`/`ir-emit`/`emit-c`.

## Supported project shape (T0/T1)

| Tier | Meaning | Status |
|---|---|---|
| T0 | no external dependencies, no build scripts | fully supported |
| T1 | path dependencies/workspace members only | fully supported |
| T2 | standard library/system APIs | subset (std matrix) |
| T3 | registry/vendor dependencies | only with `vendor/<name>` sources |
| T4 | build.rs, proc macros, native deps | **clear rejection** (`--allow-unsupported` forces) |

- The entry point is `src/lib.rs`; for bin-only projects (`src/main.rs`),
  `main()` is compiled and the export `__main_entry` is generated.
- `probe` classifies the tier, including workspace members, path-dependency
  recursion, `[lib] proc-macro = true`, and dev/build dependencies.
- `build`/`check` reject T4 and registry dependencies without
  `vendor/<name>`.

## Documentation

The detailed documentation lives in `docs/`:

- [`docs/README.md`](docs/README.md) — index and reading order
- [`docs/tutorial-t0.md`](docs/tutorial-t0.md) — project → Wasm → run
- [`docs/architecture.md`](docs/architecture.md) — pipeline, crates, IR, selfhost
- [`docs/native.md`](docs/native.md) — C backend, cross targets, packaging, signing
- [`docs/usage.md`](docs/usage.md) — CLI, ZIP/manifest, JS API, error codes
- [`docs/subset.md`](docs/subset.md) — Rust subset and limits
- [`docs/std-api.md`](docs/std-api.md) — supported std APIs
- [`docs/building.md`](docs/building.md) — toolchain, tests, `dist/`
- [`docs/testing.md`](docs/testing.md) — test pyramid, rust100, corpus, fixpoint
- [`docs/development.md`](docs/development.md) — AI onboarding and change paths
- [`docs/browser.md`](docs/browser.md) — browser builder, OPFS, offline
- [`docs/deployment.md`](docs/deployment.md) — static deployment, Node, native packages
- [`docs/dist.md`](docs/dist.md) — the ready-to-use package
- [`docs/releases.md`](docs/releases.md) — release notes and migration
- [`docs/faq.md`](docs/faq.md) — FAQ
- [`docs/security.md`](docs/security.md) — security status and reporting

## Tests

```sh
cargo +1.100.0 test -p compiler
./scripts/gate.sh --quick          # build + targeted gates
./scripts/gate.sh --full           # full matrix (check_all)
./scripts/p0_check.sh              # browser P0: standard/offline/stress
```

The browser smoke test runs in headless Chrome (`scripts/browser_smoke.mjs`)
and is part of `check_all`; optional cross-browser runs use
`scripts/browser_smoke_cross.mjs` (Playwright, Firefox tested).
Rust 1.100 oracle: `tests/rust100_compare.rs`; corpus: `scripts/corpus.sh`.

## Repository

```
crates/        compiler (lexer/parser/typecheck/IR/emitter), CLI, backends, ZIP/glue
examples/      rust100 oracle, apps, browser builder, browser smoke
scripts/       gates, build server, runner, selfhost drivers, P0, dist
compat/        std API matrix, corpus/budget/browser reports
docs/          public documentation (architecture, usage, tests, development)
dist/          ready-to-use package (compiler.wasm + wasmrust.js + hashes)
```

## Known limits

- **Rust subset:** documented in `docs/subset.md`; no claim to cover all of
  Rust/the ecosystem.
- **Adapter chains:** `ok_or`/`ok_or_else`/`map_err`/`and_then`/`filter`/`take`
  are supported only in the documented individual/test forms, not as
  arbitrary chains.
- **Platform (D6):** `std::path` is implemented (`Path`/`PathBuf`,
  `Path::new`, `file_name`/`extension`/`file_stem`/`parent`, `components`,
  `to_string_lossy`); `std::time::Duration`/`UNIX_EPOCH` and a WASM-static
  `std::env` (`var`=Err, `args`=0) are available;
  `SystemTime::now()`, threads, and networking are open.
- **Async (D7):** `async fn`/blocks, `.await`, `block_on`, and `join!` work
  for ready futures; async closures, async struct returns, `await` in sync
  fns, and real executors/`spawn` are open.
- **Vec index bounds:** the R8 OOB finding is closed for `v[i]` reads
  (scalar/String/bytes): `v[i]` checks `0 <= i < len` and traps on OOB
  (rustc parity; `vec_index_oob`, `vec_string_read_oob`,
  `vec_byte_read_oob` green). Since the String-store fix, this also applies
  to `v[i] = s` on `Vec<String>`. Since the kernel P0 fix, **23/23 bounds
  oracle cases are green** (store/named/byte/VecVec/LoadAt/StrSlice).
  The `entry()` binding form writes back; open items are inline
  `*m.entry(..) += 1` (parser) and String entry bindings.
- **String growth:** stage 1 is implemented: local String variables and
  by-value `mut String` parameters grow amortized (40k/100k in
  42–84 ms/64 MiB). String fields, Vec elements, `&mut` parameters, and
  returns are still O(n²); `field.as_str()` on local String fields is open.
- **Tuple String / `Vec<char>`:** tuple returns with `String` and
  `collect::<Vec<char>>()` are open.
- **Locations:** the parser reports line/column (`P001`); typecheck/emit
  errors name the function and context.
- **Std scope:** defined matrix (`docs/std-api.md`); threads, networking,
  real trait-object vtables, refcounted `Rc/Arc`, and GATs are open.
- **Panic messages:** `panic!`/`assert!` produce a Wasm trap without a
  message.
- **Native:** C backend + system C toolchain (clang); cross shared/link
  needs Zig (managed 0.13.0), 2 MSVC targets remain skipped.
- **Performance:** maps/sets are Vec-based; intended for small/medium
  projects. String growth is amortized only for local variables/by-value
  `mut String`; fields/Vec/`&mut`/returns can still be O(n²)
  (5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 chars ≈ 2.0 GiB, 100k OOM).

## Security

- Security suite: **480 cases / 474 PASS / 0 FINDING / 6 INFO**
  (`compat/security-report.json`, strict green).
- Reporting, supported versions, and known INFO cases:
  [`docs/security.md`](docs/security.md) and [`SECURITY.md`](SECURITY.md).
- Native binaries are unsigned; checksums are in `dist/SHA256SUMS`.

## Contributing

Bug reports, T0/T1 examples, and documentation corrections are welcome.
Please **do not** post security vulnerabilities publicly (see
[`SECURITY.md`](SECURITY.md)). New core features must stay within the
self-hostable subset (`docs/subset.md`).

## License

MIT — see `LICENSE`.
