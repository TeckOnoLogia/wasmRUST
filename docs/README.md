# wasmRUST — Documentation

This documentation describes the compiler, browser/JS usage, and development.
It is structured so that humans **and AI agents** can get up to speed quickly.

> **Status (v3.014):** Early Preview — a defined Rust subset, not full Rust.
> Public snapshots are planned for **as many Fridays as possible** (best
> effort, manual, pre-release). Details:
> [`releases.md`](releases.md) and [`security.md`](security.md).

> **Weekly plan:** [`../NEXT-WEEK.md`](../NEXT-WEEK.md) — what will likely be
> worked on in the coming week (updated every Friday).

## Reading order

### For users

1. [`../README.md`](../README.md) — overview and quick start
2. [`tutorial-t0.md`](tutorial-t0.md) — project → Wasm → run
3. [`dist.md`](dist.md) — the ready-to-use package in `dist/`
4. [`usage.md`](usage.md) — CLI, ZIP rules, JS API
5. [`browser.md`](browser.md) — serverless browser builder
6. [`std-api.md`](std-api.md) — supported std APIs
7. [`subset.md`](subset.md) — supported Rust subset and limits

### For developers and AI agents

1. [`architecture.md`](architecture.md) — pipeline, crates, data model
2. [`development.md`](development.md) — where to change what, style rules, debugging
3. [`testing.md`](testing.md) — test pyramid, oracle, selfhost/fixpoint, gates
4. [`building.md`](building.md) — toolchain, building, creating `dist/`
5. [`ci.md`](ci.md) — CI matrix, reproducibility, SBOM, signing scaffold, release
6. [`subset.md`](subset.md) — language scope and intentional rejections

## Contents

| File | Purpose |
|---|---|
| [`tutorial-t0.md`](tutorial-t0.md) | T0/T1 tutorial: project ZIP, CLI, Node, browser, `dist/` |
| [`architecture.md`](architecture.md) | Structure: lexer → parser → typecheck → IR → emitter; crates and data flow |
| [`native.md`](native.md) | Native path: C backend, cross targets, packaging, signing, platform matrix, host-ABI prototype |
| [`building.md`](building.md) | Toolchain 1.100, build, tests, gates, `dist/` |
| [`usage.md`](usage.md) | CLI, ZIP/manifest, T0–T4, JS API, error codes |
| [`subset.md`](subset.md) | Rust subset, std API matrix, limits, rejections |
| [`std-api.md`](std-api.md) | Supported std APIs and open items |
| [`testing.md`](testing.md) | Unit/E2E, rust100, corpus, differential, selfhost, browser |
| [`development.md`](development.md) | AI onboarding, change paths, style, debug playbook |
| [`browser.md`](browser.md) | Browser builder, OPFS, service worker, deployment |
| [`deployment.md`](deployment.md) | Static deployment, Node, native packages, security |
| [`dist.md`](dist.md) | Contents/hashes of `dist/`, Node/browser usage |
| [`releases.md`](releases.md) | Release notes, migration, verification, release process |
| [`ci.md`](ci.md) | CI matrix, reproducibility, SBOM/provenance, signing, release artifacts |
| [`release-handoff.md`](release-handoff.md) | Owner checklist: secrets, certificates, publish, rotation |
| [`faq.md`](faq.md) | Common questions and limits |
| [`security.md`](security.md) | Security status, reporting, and known INFO cases |

## Quick start

```sh
# tools: rustc/cargo 1.100, wasm32 target, Node 20+, optional clang/Chrome
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler

# ready-to-use package (Wasm + JS driver)
./scripts/dist.sh
node dist/example.mjs          # run(5) = 6

# browser builder
python3 -m http.server 8000
# http://localhost:8000/examples/builder_web/
```

## Status

This documentation is a **snapshot v3.014** (2026-12-18, including named results of Option<Struct>/Option<Enum>::map_or/map_or_else (struct/enum defaults, closures, chains and inline fields), speed checkpoint (FnCx 315→198 slots, module 24.87 MB, release fixpoint 70.6 s, guest peak 1,287 MiB, reserve 761 MiB), float exponent precision 16–256 with exact rounding, float precision 17–256, signed exponent literal helper detection, string-match guards with side effects/pending expressions, unannotated struct `if` expressions, method privacy, struct-`if` with diverging branches, memory checkpoint: parser token/source copies, guest peak 1,594 → 1,428 MiB, including `addr_of!`/`addr_of_mut!` on Vec element fields, Vec/field-Vec indices, field places, nested `offset_of!`, `transmute` turbofish source literals, custom struct/enum + String elements in unannotated tuple `if` expressions, tuple target assignments on `Vec<Struct/Enum>` elements, deeper tuple target paths (multi-field chains after index and double indices), direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`), tuple target assignments on nested field chains and field-vec indices, `split_at` Vec annotations `(&[T], &[T])`, custom struct/enum elements in unannotated tuple `if` expressions, custom struct/enum elements in tuple locals and destructuring, tuple target assignments on struct fields and Vec indices (`(p.x, p.y) = ...`, `(v[0], v[1]) = ...`), literal `Some(..)`/`None` scrutinees in `match`/`if let` with a block-init pending fix, unannotated tuple `if` expressions with mixed default/suffix literals, guards and `panic!`/`unreachable!` arm values in string-valued matches, unannotated tuple locals from `?` (`let t = mkq(n)?; let (a, b) = t;`, `t.0`/`t.1`, String/mixed tuples), tuple-pattern type annotations with `?`/`split_once`/`split_at` init (`let (a, b): (i32, i32) = mkq(n)?;`), `match` on `Option<Enum>` variables with inner enum patterns and bindings (`Some(E::A(v))`, `Some(F::Y(y))`), tuple target assignments `(a, b) = ...` (swap, `&mut` calls, String tuples, `_` placeholders), string-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings, tuple `if` expressions in lets, destructuring and field access, unannotated empty `Vec::new()`/`vec![]` element-type inference from later `push`, string concatenation with `+`/`+=` on variables, fields and Vec elements, string operations and comparisons on field results of chains (`mks(n).0.len()`, `==`, `starts_with`), tuple-pattern type annotations `let (a, b): (i32, i32) = ...`, tuple-local destructuring `let (a, b) = t`, tuple field .0/.1 on chain expressions and unannotated tuple lets from calls, unannotated vec! lets and Vec clone() aliases, String assignment s = <map_or/unwrap_or/String methods> and clone() chains, String-returning Option<Struct>/Option<String> map_or/map_or_else, call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains, Option<Struct>/Option<Enum> map_or/map_or_else, field access on chain expressions, raw pointer methods on chain receivers, Instant::checked_duration_since match guards and Option<Duration> lets, matches! guards on SystemTime::duration_since/elapsed, match guards on SystemTime::duration_since/elapsed, custom Option<Struct>/<Enum> adapter chains and clone() receivers, raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq, for loops over filter+rev+enumerate/step_by, inline/unannotated Option<Struct>::and_then with conditional bodies, for loops over filter+rev+take/skip bounds, Option<E>::map with match over payload enum literals and enum value matches, inline if-let on var-rooted Option map/filter->map chains, Option<String>::zip with clone/some-literal arguments, Option<Struct>/<Enum> block-body closures, chain unwrap lets and is_some_and/is_none_or predicates, Option<Struct>/<Enum> map/and_then struct/enum literals and clone() terminal chains, option-returning call adapters map/filter/unwrap/comparison, Option<T>::clone and Option<Struct>/<Enum>::zip, Option<Struct> parameters in free functions, methods and mut params with call arguments, Option<Struct>/Option<Enum> logical adapters or/or_else/and/xor, split_once/rsplit_once map/filter chains, for pipeline map/filter over Vec<Named> struct/enum elements, Option<Struct>/Option<Enum> rest with unwrap_or_else, Option<Enum>::unwrap_or/unwrap_or_default and and_then if/match/block bodies, Option<Struct> adapter rest with inline filter().map() chains, and_then String/None and Option<Enum>::unwrap/expect, Option<Struct>/Option<Enum> adapters with unwrap/expect/unwrap_or/unwrap_or_default, map, filter and and_then, for pipeline filter with take/skip/enumerate/step_by, for iterator pipeline with multiple skip/take and map with skip/take/enumerate, if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied(), Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain, for iterator pipeline with enumerate/rev/skip/take in correct order, String::trim_end_matches with String patterns, for loops over rev().take()/skip(), skip()/take() inside rev() in collect and sum/count, skip()/take() at arbitrary positions in Vec iterator chains, Vec iterator adapter chains with more than 2 adapters, rev() between Vec iterator adapters in collect and sum/count, Vec<String> enumerate().map(..).collect() with String target, Vec<String> enumerate().sum/count with String elements, Vec iterator enumerate().map/filter().sum/count, Vec iterator enumerate().rev() collect, Vec iterator enumerate().map/filter().collect(), Option copied/cloned on Vec/field/map lookups, Option-valued if bodies in option adapters, string-option and_then with Option<scalar> results, String-option map with scalar results, Option<String>/Option<&str> locals as source for string-option adapters, Option<&str> lookup adapters filter/or/and/xor/or_else/and_then, Option local adapters in expression position and closure parameter shadowing, Option scalar adapters filter/or/and/xor/or_else/and_then on Vec lookups, scalar Option map/map_or/map_or_else on Vec lookups and unannotated Option lets, String::push non-char diagnostic and SystemTime::elapsed Result forms, scalar field Vec lookups/pop and push_back/push_front, Result-match for SystemTime::duration_since Ok/Err, field Vec<String> push_back/push_front via emit_str_vec_push, field Vec<String> lookups first/last/get/pop with map/predicates/discard, Option<String> lookup map and is_some_and/is_none_or predicates, VecDeque/LinkedList<String> push_back/push_front and front/back Option<String>, Vec<String>::pop for if-let/annotated+unannotated lets/comparisons/chains/discard, SystemTime duration_since Err path with e.duration() and expect chain, Option discard for peek/front/back/first/last on BinaryHeap/VecDeque/LinkedList/Vec, Vec pop discard statements and `let _ =` for Vec/VecDeque/LinkedList/BinaryHeap, wildcard let `let _ =` for mutating String/Vec methods and String pop, pop closure adapters is_some_and/is_none_or/unwrap_or_default/unwrap_or_else on String vars/fields, field pop chain methods without frame growth, trim_start_matches string patterns, String::clear and String::pop statements/field options, String field methods round 2 (split_once/rsplit_once field if-let, mutating field methods, rustc truncate no-op), String field methods and field option chains, Option<String> local comparisons and string chain methods, Path expression chains, PathBuf::new/as_path and path helper injection, Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH, String split_once/rsplit_once option chains, tuple locals and unwrap_or let-tuples, Option<String> values for map insert/remove and == None on Option<String> sources, HashMap/BTreeMap insert/remove option chains, locals and get_mut predicates, String::find/rfind option chains and locals, Option<String> container chains (Vec<String>/Map-String), HashMap/BTreeMap get option chains, Vec first/last/get option chains, Option<&str> locals for get/strip_prefix/strip_suffix, Vec/VecDeque/LinkedList/BinaryHeap Option method chains, Option<&str> methods for get/strip_prefix/strip_suffix, String into_bytes + Vec<u8> copy fix, chars/bytes next_back + rev terminals, Duration mul/div f64/f32, Instant checked_duration_since direct chains, Result local is_ok_and/is_err_and, Option<String> is_some_and/is_none_or, split next_back + rsplit_terminator char, Instant duration_since direct chains, split next/last closures, Duration abs_diff, split next/last unwrap, Instant saturating_duration_since, Duration saturating_sub fix, Option<String>::map, Instant checked_duration_since, Option scalar unwrap_or_default, from_utf8 is_err_and, from_utf8 is_ok_and, from_utf8 unwrap_or_else, ASCII classification, duration_since defaults, ASCII case compare, Instant duration_since and sleep mock, from_utf8 match, Path/Vec join expressions, Option string tuple literals, Option<String> methods, split_once option locals, env args rest forms, char to_digit, env current_dir, Path extension, char is_digit/is_control, Path file_name/file_stem/parent, split_once let-tuples, Path::read_dir alias, get_or_insert expressions, Instant elapsed subset, SystemTime elapsed/chains, Option replace/insert/get_or_insert, Option zip, Option filter/is_some_and, Option xor, Option or/and, Result ok/err, Option map/and_then/or_else, String::split_at, Path::strip_prefix component semantics, Path::starts_with component semantics, Path::ends_with component semantics, fs::write bytes, Path::with_file_name + to_path_buf, Path convenience methods, fs::read bytes, fs::read_to_string result methods, fs::read_to_string result forms, for matches, for splitn, for rsplit_terminator, float exp precision <1e-4, small floats <1e-4 + lexer exact negative exponents, String to_owned, env unwrap_or_default, {:.p} any magnitude + lexer exact exponents, {:.p} >= 1e22, float display < 1e23, Vec join compare, for rsplit, matches next/last/nth, Vec iter position compare, chars/bytes rev position, rsplit_terminator next/last/nth, rsplit next/last/nth, lines/split nth, split nth, splitn/rsplitn next/last, bytes rposition, chars/bytes position, split_terminator next/last, split_whitespace next/last, lines next/last option, split next/last option, rev/enumerate+skip/take count, bytes nth option, next/last is_some/is_none, to_degrees/to_radians, find/rfind option compare, bytes next/last option, chars last option, rev/enumerate count, map/filter-map count, split filter count, replacen char patterns, rsplit collect, find/rfind as values, to_ascii_case string aliases, chars enumerate/char_indices, env result methods, lines/split skip/take collect, Vec iter collect chains, String::from_iter, String::replacen, skip/take chain adapters, trailing rev after adapters, {:e} precision < 1e22, Vec<char> chains, filter/map adapter chains, float display/debug magnitudes < 1e22, Vec<u8> from bytes chains, the Path subset, bytes map collect, bytes views and bytes iteration, chars map collect, chars filter collect, string collect from chars, splitn collect, Vec::capacity/extend_from_slice/fill, Duration foundations, float magnitudes >= 9.2e18, struct statics with Vec fields, methods on struct statics, struct statics, iterator adapters over array statics, for/iter over array statics, const/static arrays `[T; N]`, `{:.16}` float precision, literal receivers for parse, `?` on parse, str::parse as Result locals, documented J2 boundaries for proc-macros/build.rs, flat_map with field/call closures, flat_map with Vec-variable closures, flat_map collect, flat_map-lite sum/count, fold over Vec<String>, min_by/max_by for Vec<String> with rustc tie semantics, min/max for Vec<String>, split_at tuple variables, match-split_at guards, match split_at value form, split-match guards, match split_first/split_last, Vec::split_last, Vec::split_first, Vec::split_at, filter().map().step_by() for sum/count/collect, filter().map().count() and rev().filter().map(), step_by().filter() and filter().step_by() for sum/count/collect, step_by().sum()/collect(), the step_by adapter + chars().rev(), Vec::binary_search + String::chars().nth, Option::map_or/map_or_else + String::matches(pat).count, trait-object vtables for heterogeneous layouts via pointer/thunk ABI, Rc/Arc refcount with Drop, the
rustc-style 3-slot String struct layout, the FnCx frame reduction, cross-call
string growth, gate --extended, and prep messages); the mainline may already
be newer. The current version
is in [`../VERSION`](../VERSION); hashes, sizes, and the `source_newest`
timestamp are in `dist/BUILD-INFO.txt`.

| Metric | Value v3.014 |
|---|---|
| Compiler tests (gate) | **1252** (0 failed, 11 ignored) |
| rust100 + apps | **454/454** (405 rust100 + 49 apps) |
| Apps runner | **50/50** (49 corpus apps + internal regression `app_matrix_nested` from `apps/red/`, green) |
| Corpus | **469/469** (T0 297, T1 98, T2 59, T3 15) |
| Compile-fail | **157** |
| Prep (C9/C10/C3/D4/P7) | **294 expected** (269 green / 5 red / 20 rejected) |
| T3 vendor | **114 cases: 114 green, 0 open** |
| CLI E2E | **56/56** |
| C-vs-WASM differential | **61 examples** |
| Oracle | **276** (212 green / 0 red / 32 rejected / 32 extension) |
| Oracle measurement | Differential **327/434**, fuzz **360/360** (seed 10), bench **20/20** |
| Security | **480 cases / 474 PASS / 0 FINDING / 6 INFO** (strict green) |
| Fixpoint | **27,829,960 B / 81.9 s** (release profile; c2==c3); selfhost `whole` **27,824,987 B**; dist **27,830,644 B** |
| Guest memory | **228/1098/1444 MiB** (reserve ~604 MiB, 2 GiB budget) |
| Toolchain / release | Managed Zig **0.13.0**, J4 **7/9** shared+link, release self-test **21/21** |
| Host-ABI (D4) | Internal prototype, **141/141** tests; file/handle ABI **v1** (`file_*`), `fs_roundtrip` (memory/Node/OPFS/ABI), path/time/env/VFS; core handle type open. Not part of this public snapshot |

**Bounds (R8 P0, R13/R14: 23/23 green):** `v[i]` reads are closed for
scalars, String pairs, and bytes: `0 <= i < len`, OOB traps
(`vec_index_oob`, `vec_string_read_oob`, `vec_byte_read_oob` green).
Since the String-store fix, `v[i] = s` on `Vec<String>` also checks bounds
and traps on OOB (`vec_string_store_oob` green). This makes
**23/23 bounds cases green (11 path classes covered):** `StoreIndex`
scalar/named/byte, `LoadAt` named (read/field), double-index reads
(inner/outer), double-index store, and `StrSlice` with upper and lower
bounds. The **`entry()` binding form** is fixed (write-back):
`let mut c = m.entry(k).or_insert(0); *c += 1;` now writes back into the map
(entry reference); `and_modify`, `or_default`, two-key and struct-field maps
are green. Open: inline `*m.entry(..) += 1` and String entry bindings.
**Unit-Ok (`Result<(), E>`) is complete:** annotation, locals, assignment,
`Ok(())`/`Err(())`, `match` (statement/value), `if let Ok(())`, return, and
`?` are green; the earlier silent match miscompile is fixed. Details:
[`subset.md`](subset.md), [`std-api.md`](std-api.md).

**`push_str`/`push(char)` memory (P0):** stage 1 amortizes String locals and
by-value `mut String` parameters:
40k/100k → 42–46 ms, guest 64 MiB; 500k/1M ≈ 44–47 ms. The fallback
(O(n²)) remains for fields, `Vec<String>`, `&mut` parameters, returns, and
Strings with copy/comparison/format in the same body.

Exact test/API numbers are in `compat/*.json` and the gate log. Public
documentation is maintained alongside the source; internal working notes do
not belong in this repository.

## If you are an AI

- Read `architecture.md` first, then `development.md`, then `testing.md`.
- Run `./scripts/gate.sh --quick` before changes; after larger changes run
  `./scripts/gate.sh --full`.
- The compiler core (`crates/compiler/src`) follows its own Rust subset
  (selfhost). New dependencies/iterator adapters/HashMaps are off-limits
  there — details in `development.md` and `subset.md`.
- After changes to `crates/compiler/src`, `target/wasmrustwasm/compiler.wasm`
  must be rebuilt (selfhost test); otherwise the freshness guard in
  `scripts/dist.sh` and `scripts/public_sync.sh` blocks.
- Compiler diagnostics are in German; tests may be in German. Public
  documentation is in English. Internal handover notes remain in German.
- Do not publish personal paths or internal working notes.
