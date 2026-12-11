# wasmRUST — Documentation

This documentation describes the compiler, browser/JS usage, and development.
It is structured so that humans **and AI agents** can get up to speed quickly.

> **Status (v2.704):** Early Preview — a defined Rust subset, not full Rust.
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

This documentation is a **snapshot v2.704** (2026-12-11, including split_whitespace next/last, lines next/last option, split next/last option, rev/enumerate+skip/take count, bytes nth option, next/last is_some/is_none, to_degrees/to_radians, find/rfind option compare, bytes next/last option, chars last option, rev/enumerate count, map/filter-map count, split filter count, replacen char patterns, rsplit collect, find/rfind as values, to_ascii_case string aliases, chars enumerate/char_indices, env result methods, lines/split skip/take collect, Vec iter collect chains, String::from_iter, String::replacen, skip/take chain adapters, trailing rev after adapters, {:e} precision < 1e22, Vec<char> chains, filter/map adapter chains, float display/debug magnitudes < 1e22, Vec<u8> from bytes chains, the Path subset, bytes map collect, bytes views and bytes iteration, chars map collect, chars filter collect, string collect from chars, splitn collect, Vec::capacity/extend_from_slice/fill, Duration foundations, float magnitudes >= 9.2e18, struct statics with Vec fields, methods on struct statics, struct statics, iterator adapters over array statics, for/iter over array statics, const/static arrays `[T; N]`, `{:.16}` float precision, literal receivers for parse, `?` on parse, str::parse as Result locals, documented J2 boundaries for proc-macros/build.rs, flat_map with field/call closures, flat_map with Vec-variable closures, flat_map collect, flat_map-lite sum/count, fold over Vec<String>, min_by/max_by for Vec<String> with rustc tie semantics, min/max for Vec<String>, split_at tuple variables, match-split_at guards, match split_at value form, split-match guards, match split_first/split_last, Vec::split_last, Vec::split_first, Vec::split_at, filter().map().step_by() for sum/count/collect, filter().map().count() and rev().filter().map(), step_by().filter() and filter().step_by() for sum/count/collect, step_by().sum()/collect(), the step_by adapter + chars().rev(), Vec::binary_search + String::chars().nth, Option::map_or/map_or_else + String::matches(pat).count, trait-object vtables for heterogeneous layouts via pointer/thunk ABI, Rc/Arc refcount with Drop, the
rustc-style 3-slot String struct layout, the FnCx frame reduction, cross-call
string growth, gate --extended, and prep messages); the mainline may already
be newer. The current version
is in [`../VERSION`](../VERSION); hashes, sizes, and the `source_newest`
timestamp are in `dist/BUILD-INFO.txt`.

| Metric | Value v2.704 |
|---|---|
| Compiler tests (gate) | **942** (0 failed, 11 ignored) |
| rust100 + apps | **454/454** (405 rust100 + 49 apps) |
| Apps runner | **50/50** (49 corpus apps + internal regression `app_matrix_nested` from `apps/red/`, green) |
| Corpus | **469/469** (T0 297, T1 98, T2 59, T3 15) |
| Compile-fail | **158** |
| Prep (C9/C10/C3/D4/P7) | **294 expected** (269 green / 5 red / 20 rejected) |
| T3 vendor | **114 cases: 114 green, 0 open** |
| CLI E2E | **56/56** |
| C-vs-WASM differential | **61 examples** |
| Oracle | **276** (212 green / 0 red / 32 rejected / 32 extension) |
| Oracle measurement | Differential **327/434**, fuzz **360/360** (seed 10), bench **20/20** |
| Security | **480 cases / 474 PASS / 0 FINDING / 6 INFO** (strict green) |
| Fixpoint | **26,172,995 B / 133.5 s** (c2==c3); selfhost `whole` **26,167,988 B**; dist **26,173,645 B** |
| Guest memory | **972/1301 MiB** (reserve ~747 MiB, 2 GiB budget) |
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
