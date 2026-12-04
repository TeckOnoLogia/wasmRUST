# Release Notes and Migration

**As of:** v2.613 (2026-12-04, incl. unit-Ok, kernel P0 fixes, and
helper rounds 13/14)

wasmRUST is a compiler for a defined Rust subset. Releases are
snapshot-based; public delivery happens via `dist/` and a
GitHub staging.

## Release cadence

A **public snapshot on as many Fridays as possible** is planned — best
effort and manually by the maintainer, tag `snapshot-YYYY-MM-DD`. The
latest Friday state is the public reference;
intermediate states may be skipped. Until the 1.0 release, the uploads are
**pre-releases**: no stable API or compatibility promise.
The public weekly plan is in [`../NEXT-WEEK.md`](../NEXT-WEEK.md).

## Release process (CI scaffold, pre-1.0)

Status of the release infrastructure: **v2.613** (2026-12-04, release round 2,
helper rounds 13/14).
The process runs without secrets; real signatures remain an
owner task (`docs/release-handoff.md`).

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

node scripts/ci/workflow_check.mjs   # workflows: pins, matrix, no secrets
node scripts/ci/repro.mjs            # two release runs, identical SHA256
node scripts/ci/compiler_wasm.mjs    # compiler.wasm from the selfhost test
node scripts/ci/release.mjs --out release --with-compiler
node scripts/ci/verify.mjs --release release
node scripts/ci/release_reports.mjs --release release   # j6/i4 consistency
node scripts/ci/selftest.mjs         # overall run
node scripts/ci/ci_local.mjs --profile release --linux   # host + Linux
```

Release content (`release/`, internal build output): `compiler.wasm` (with `--with-compiler`),
`manifest.json`, `SBOM.json`, `SHA256SUMS`, `CHECKSUMS.txt`,
`ATTESTATION.json`, `LICENSE` from `scripts/release.sh`; `native/` with
host/cross artifacts; `SBOM.cdx.json`, `PROVENANCE.json`, `LICENSES.md`;
`SIGNING.json` + `SIGNING-PREFLIGHT.json` (`signed:false`, no secrets);
`TOOLCHAIN-ADDON.json` (Zig manifest/checksums) and `ASSETS.json`
(cross/host targets); `RELEASE.json`, `CI-CHECKSUMS.txt`.
Reproducibility: `SOURCE_DATE_EPOCH=1796083200`, two runs,
`compat/rel-repro.json` (portable hash) and
`compat/rel-repro-platform.json` (host vs. Linux, core/core hash).
Details: [`ci.md`](ci.md), signing: [`release-handoff.md`](release-handoff.md).

## Addendum — minimal glue fix (docs test)

- The generated minimal glue declared `instance` twice
  (`let instance` + `export function instance`) and was therefore not a valid
  ES module. Fixed by `instanceState`; new CLI E2E syntax test.
- The Node path in the tutorial passes the Wasm bytes to `load(bytes)` because
  `fetch(file://…)` is not supported in Node.

## v2.613 — Unit-Ok, kernel P0 fixes, and helper rounds 10–13

### Core (Unit-Ok)

- **P7 differential (3):** `wrapping_shl`/`wrapping_shr` for i32/i64
  (shift mask 31/63, arithmetic `shr`); prep P7 39/9.
- **P7 differential (8):** `#[repr(C)]` size/align/field offsets
  (`std::mem::offset_of!`, `size_of_val`/`align_of_val` on
  `let v = T { .. }`); fixed `u8`/`bool` casts to i64 in the emitter;
  prep P7 44/4.
- **P7 differential (7):** unannotated `let p = part.trim();`,
  `for part in s.trim().split(',')`, and `trim().to_uppercase()`;
  prep P7 43/5.
- **P7 differential (6):** `Option::take()` on mutable options and the
  `take/filter/map/unwrap_or` chain; prep P7 42/6.
- **P7 differential (5):** unannotated Option `if` lets and
  `ok_or(..)`/`map_err(..)` Result tails (scalar payloads); prep P7 41/7.
- **P7 differential (4):** unannotated `let o = Some(n);` infers the
  payload type; Option `filter`/`map` chains can be mixed
  (`filter(..).map(..).unwrap_or(..)`, `map(..).filter(..)`); prep P7 40/8.
- **P7 differential (2):** `i32::MAX/MIN.checked_add/sub(...)` and
  wrapping/saturating comparisons on int literals (chain receiver
  is materialized); prep P7 38/10.
- **P7 differential:** `String::with_capacity(n)` (capacity hint)
  and `Vec::binary_search` for `Vec<i32>`/`Vec<i64>`/`Vec<String>`
  (injected helpers, `Ok`/`Err` comparison, `is_ok`/`is_err`,
  `if let Ok(i)/Err(i)`); prep P7 37/11.
- **D7 await positions:** struct/tuple binds on `.await`
  (`let p: P = mk(n).await`, `let (a,b) = pair(n).await`),
  methods on await results (`.is_ok()`, `.len()`),
  catch-all bind in int match, `join!` with unit task
  (`let (a, ()) = join!(..)`) and loop break values
  (`break add(n,1).await;`). Oracle D7: **0 red, 32 extension**.
- **`Result<(), E>` complete:** annotation, locals, assignment,
  `Ok(())`/`Err(())`, `match` (statement/value), `if let Ok(())`, return, and
  `?` are green. The earlier silent match miscompile (`Ok(_)`/`Err(_)`
  ignored the tag) is fixed; wildcard pins
  `result_unit_ok_match_wildcard`/`_first_arm`/`_match_err_bind`/`_match_stmt`
  are green.
- **`std::time::Duration`:** from_secs/from_millis/from_micros/from_nanos/new,
  from_secs_f64/f32, as_secs/as_millis/as_micros/as_nanos, subsec_*,
  checked_add/sub/mul/div and arithmetic (oracle 8/8).
- **Macros:** nested `macro_rules!` repetitions (`$($($x:expr),*);*)`,
  matrix expansion with outer/inner separators) and
  block expressions followed by an operator (`{..} + x`).
- **Closure locals:** `let f = |x| x + k; f(2)` is expanded at the call as an
  inline block (`let p = arg; <body>`); captures resolve in the
  caller env; `async_closure` is runnable as an extension as a result.
- **Entry compound:** `*m.entry(k).or_default() += x` and
  `or_insert(v) += x` are desugared to `let mut tmp = entry..; tmp = tmp + x`
  (entry-ref write-back).
- **Tuple returns:** `(String, String)`/`(String, i32)` as a
  synthetic `@tret(...)` struct with `f0`/`f1` fields; `p.0.len()`
  runs through String field methods.
- **String replace:** `s.replace("", sep)` (empty pattern) inserts
  `sep` at all character boundaries (rustc parity).
- **Compile-fail rejects:** `repr(align/packed)` rules (power of two,
  packed+align conflict), `repr(transparent)` with >1 field, and `.await`
  on async blocks outside async (7/7 compile_fail).
- **Patterns (2):** `v[i].clone().feld` (field after clone) and
  `x @ lo..=hi` in match arms (synthetic range guard).
- **Patterns/macros:** `matches!(e, E::A(x) if guard)` (MatchE arm with
  binding) and int ranges in `matches!` (`1..=9`); `#[cfg]` match arms
  with block body are skipped correctly (skip_item_tokens fix).
- **String parse/element fields:** `s.parse()/parse::<i32|f64>()
  .unwrap_or(..)` (injected `__parse_*` helpers) and
  `v[i].field += x` (StoreElemField compound).
- **D1 options/bytes:** `s[.as_str()].get(..)/strip_prefix/strip_suffix ==/!= Some("…")`
  (Option<String> comparison) and `for x in s.as_bytes().iter()` (byte loop).
- **D1/C4 minor items:** ascii/char predicates on literals
  (constant-folded) and `continue` in `for ... lines()/split()`
  (advance rewrite before continue).
- **C11 chains:** `f(..).map_err(|e| ..)?` (result fn) and
  `f(..).ok_or_else(|| d).unwrap_or(x)` (option call) are implemented;
  oracle 2/2, regression `map_err_und_ok_or_else_ketten`.
- **Export ABI:** `#![deny(improper_ctypes_definitions)]` rejects exports with
  `Option`/`Result`/`String`/`Vec` (6/6 compile_fail, D6 0 red).
- **Path:** `Path`/`PathBuf` as a String alias, `Path::new`, `file_name`,
  `extension`, `file_stem`, `parent`, `components()` (split), `starts_with`,
  `to_string_lossy`; `is_absolute` = rustc-wasm (`false`), oracle 7/7.
- **SystemTime:** `UNIX_EPOCH`, `SystemTime` i64, `checked_add`,
  `duration_since` + `is_ok`/`is_err`/`if let Ok(d)` (oracle 4/4).
- **C4 details:** `fold`/`zip` over `Vec<Struct>` (multi-slot binds).
- **Vec details:** `v.drain(a..b).collect()` (range extraction + Vec memcopy).
- **String details:** `String::get(a..b)`/`is_some`/`is_none`/`if let`
  (range guards) and `s.chars().collect()` → `Vec<char>` (ASCII path).
- **Map details:** `m.remove(k).is_none()/is_some()` (with mutation effect).
- **Vec/match details:** `v.push(<call>)` for `Vec<Struct/Enum>`,
  `Vec<Struct>::swap(i,j)` (bounds + `StoreIndexComp`) and
  `matches!(EnumLit, Variant)` (constant-folded).
- **String fields:** `feld.push_str(..)` on `mut` structs/`&mut self`
  (fallback O(n²), stage-1 locals remain amortized).
- **Option adapters:** `ok_or(..)?`, `and_then(fn)`, `filter(..)`, and
  `take()`/`replace(..)` in `if let`/`Option` locals (oracle 4/4).
- **`std::env` (wasm-static):** `var`=Err, `var_os`=None, `args()`=0,
  `set_var`/`remove_var` trap (rustc-wasm parity; oracle 7/7).
- **App findings closed:** `name(n).len()` (String return chains),
  enum init via `if`, enum field assignment from a call, and
  `Vec<Struct>::sort_by` (comparator with field access, i32/i64).

### Kernel P0 fixes

- **Bounds:** **23/23 oracle cases green** — scalar/named/byte/VecVec store,
  LoadAt named/double index, StrSlice; typecheck guards, no IR/ABI change.
- **Entry:** binding form writes back (`EntryRefSlot`); `and_modify`,
  `or_default`, two-key, struct-field maps green; differential **36/36**.
- **String:** stage 1 amortizes String locals and by-value `mut String`
  parameters (40k/100k/200k → 42–84 ms, guest 64 MiB); fallback O(n²) for
  fields/Vec/`&mut`/returns.
- **Security F13/F14:** `v[i].len()`/`is_empty()` bounds-checked;
  `Vec::with_capacity` size overflow traps. Security **480/471/0/9**
  (strict green).

### Helper rounds 10–13

- **Oracle R13:** **269 cases — 145 green / 83 red / 19 rejected /
  22 extension**; differential **36/36**, fuzz **335/360** (seed 10), bench
  **18/18**, security 9/9.
- **Prep R9:** **290 expected (122/150/17)**; C10/C9/D4/D6/C3/P7 expanded;
  `string_push_str_100k` red → green.
- **Apps R9:** **50/50** (49 corpus apps + red regression), five new
  domain apps, benchmark 50; new P2 finding `entry_binding_mutless`.
- **Security R4:** **480 cases / 471 PASS / 0 FINDING / 9 INFO**; F13/F14
  fixed in the kernel.
- **T3 R4:** **105 cases / 102 green / 3 open** (default-members, glob,
  `build=false`); 15 corpus apps.

### Numbers

- 701 tests, rust100+apps **454/454** (405 + 49), corpus **469/469**
  (297/98/59/15), CLI **56/56**, cf **124**; fixpoint **19,568,935 B /
  53.16 s** (c2==c3), selfhost `whole` **19,565,493 B**;
  guest **716/985 MiB**, reserve **~1063 MiB**; dist **19,571,032 B**
  (SHA `5c866f60…`).

## v2.612 — Result payloads and helper rounds 2–9

### Core (Result)

- **Result:** String/named payloads as locals, `match res` (statement), and
  `if let Ok/Err` on locals; `?` From conversion corrected for slot-identical
  payloads.
- **Limits:** chained option/result adapters (`ok_or`, `ok_or_else`,
  `map_err`, `and_then`, `filter`, `take`) remain open; individual forms are
  documented (`subset.md`/`std-api.md`). Unit-Ok is complete.

### Helper round 5 (2026-12-02)

- **Oracle R7:** **162 cases — 79 green / 58 red / 19 rejected /
  6 extension**; differential **16/16**, fuzz **186/200** (seed 3), bench
  **6/6**, security **9/9**. New: D6 platform cases (path/time/env) and
  D7 async edge cases.
- **Prep R3:** **140 expected (34 green / 89 red / 17 rejected)**;
  C9/C10/C3/D4/P7 expanded.
- **Apps R5:** **30/30** (29 corpus apps + red fixture
  `app_matrix_nested`); corpus **445/445** (297/98/39/11), rust100+apps
  **434/434** (405 + 29), T2 **39** programs.
- **Security R3:** **315 cases / 308 PASS / 0 FINDING / 7 INFO**;
  `--strict` green. **F12 fixed:** `[glue] name` is centrally validated in
  `crates/backend/src/config.rs` against `[A-Za-z0-9_-]{1,128}`
  (no path/newline/quote); the selfhost driver checks the same pattern.
  This closes path traversal (F12a), output ZIP slip (F12b), and
  JS/HTML injection (F12c).
- **T3 R3:** **74 cases — 73 green, 1 open**
  (`workspace-default-members`); 53 fixtures, 2 new `examples/t3` apps.
- **Goal matrix:** `run`/`test` set to `done` (subset); §10.1
  **9 done / 1 partial / 0 open**; ratio **29.41% done-only /
  62.96% weighted**.

### Release and toolchain

- **Toolchain:** managed Zig 0.13.0, platform matrix **7/9 shared+link**
  (2 MSVC without Windows SDK), cross tests **11/11**.
- **Release:** CI workflows (macOS/Linux/Windows), repro **72 files
  identical**, SBOM **55 components / 0 unknown licenses**, selftest
  **21/21**, verify **29 checks**, i4 **16/16**, **10 report artifacts /
  70 release files**, `signed:false`.

### Numbers (final state R11/R9)

- 660 tests, rust100+apps **449/449** (405 + 44), corpus **462/462**
  (297/98/54/13), CLI **56/56**, cf **124**; fixpoint **17,698,457 B /
  36.45 s** (c2==c3), selfhost `whole` **17,695,107 B**;
  guest **646/897 MiB**, reserve **~1151 MiB**; dist **17,700,559 B**.

### Helper round 7 (2026-12-02)

- **Oracle R9:** **197 cases** (165 positive cases + 32 compile-fail):
  **83 green / 82 red / 19 rejected / 13 extension**, `abgelehnt-anders` 0.
  Measurement: differential **23/24** (C backend **21/24**, 3 skips), fuzz
  **242/260** (seed 5), bench **10/10**, security checks **9/9**.
  New: O43 bounds matrix, O44 unit-Ok forms, O45 D6/D7 edges,
  O47 measurement expansion (`btree_entry_default`, `format_hex_width`,
  `option_tuple_local`, `enum_vec_count`; `vec_grow_heavy`,
  `string_split`).
- **Prep R5:** **190 expected (52 green / 121 red / 17 rejected)**;
  C9/C10/C3/D4/P7 consolidated.
- **Host-ABI R2:** **136/136** tests; `fs_roundtrip` as an E2E test over
  memory, Node, fake OPFS, and import ABI path; D6 comparison
  path/Duration/SystemTime/env; Node/OPFS save limits and
  symlink rejection. The file/handle ABI (`FileTable`:
  open/read/write/seek/flush/close) was implemented host-side, but at that time
  there was no ABI-v1 import yet (`File`/`OpenOptions` → ABI-2). Checklist:
  `hostabi/INTEGRATION.md` (internal).
- **More numbers:** apps **35/35**, corpus **452/452**
  (297/98/44/13), security **320/313/0/7** (strict green), T3 vendor
  **74 cases (73 green, 1 open)**, J4 **7/9 shared+link**
  (2 MSVC skips), release selftest **21/21**.
- **New P0 findings (kernel, open):**
  - **Bounds:** The fix covers scalar loads, String pair loads, and
    byte loads (`vec_index_oob`, `vec_string_read_oob`,
    `vec_byte_read_oob` green). Older P0 notes that still list `LoadByte` as
    open are therefore outdated. **R9 state: 7 red cases:**
    `StoreIndex` (`v[i] = x`, scalar and String), `LoadAt` (named read,
    named field, double index inner/outer), and `StrSlice` (`s[0..hi]` with
    `hi > len`).
  - **`entry()` binding form (still called "write-back" in R9):**
    `let mut c = m.entry(k).or_insert(0); *c += 1;` does not affect the
    map (map stays 0; differential `btree_entry_default`: 10000
    instead of 10321). The core binds the entry value as a copy.
- **Compat R6 / Docs R4** are integrated; Docs R5 then updated the
  public numbers and limits.

### Helper round 8 (2026-12-02)

- **Oracle R10:** **215 cases** (183 positive cases + 32 compile-fail):
  **85 green / 96 red / 19 rejected / 15 extension**, `abgelehnt-anders` 0.
  Measurement: differential **27/28** (C backend **24/28**, 4 skips), fuzz
  **259/280** (seed 6), bench **12/12**, security checks **9/9**.
  New: O49 bounds additional paths (4), O50 entry semantics, O52 D6/D7 edges,
  O54 measurement expansion (`entry_insert_read`, `char_escape_count`,
  `bool_vec_ops`, `string_repeat_count`; `char_iter_loop`,
  `bool_vec_ops`).
- **Prep R6:** **215 expected (57 green / 141 red / 17 rejected)**;
  C9/C10/C3/D4/P7 expanded.
- **Host-ABI R3:** **141/141** tests; file/handle ABI **v1**
  (`file_open/read/write/seek/tell/flush/close`, `FileTable` from fd 3,
  flags read/write/append/truncate/create/create_new, max. 64 handles,
  128 MiB per file, mode deny, default deny without `fs`), persistence via
  memory/Node/fake OPFS. Handles run via `file_*` imports, not via
  the HostEnv block; memory-mode handles and the core handle type
  (`std::fs::File`/`OpenOptions`) are open (ABI-2).
- **More numbers:** apps **35/35**, corpus **452/452**
  (297/98/44/13), security **320/313/0/7** (strict green), T3 vendor
  **74 cases (73 green, 1 open)**, J4 **7/9 shared+link**
  (2 MSVC skips), release selftest **21/21**.
- **New P0 findings (kernel, open):**
  - **Bounds:** 3 paths are checked (scalar load, String pair load,
    byte load), **8 path classes (11 cases)** are open: `StoreIndex`
    scalar/String/named/byte, `LoadAt` named, double-index reads
    (inner/outer), double-index store, and `StrSlice` (upper/lower bound).
  - **`entry()` binding form:** `let mut c = m.entry(k).or_insert(0);
    *c += 1;` (also `*c = *c + 1`) does not write back into the map
    (map stays 0; differential `btree_entry_default`: 10000 instead of 10321).
    **Green:** statement form (`m.entry(k).or_insert(v);`) and
    `and_modify(|v| *v += 1).or_insert(1)`. **Parse-red:**
    `*m.entry(k).or_default() += 1`.
  - **`push_str` memory:** no amortized growth; 10k×4 characters
    (`char_iter_loop`) **2,000,814,080 B ≈ 2.0 GiB guest** (at the 2 GiB limit),
    5k ≈ 250 MiB, 200k OOM.
- **Compat R7 / Docs R5** are integrated; this docs round (Docs R6)
  updates the public numbers and limits.

### Helper round 9 (2026-12-03)

- **Oracle R11:** **229 cases** (197 positive cases + 32 compile-fail):
  **89 green / 104 red / 19 rejected / 17 extension**,
  `abgelehnt-anders` 0. Measurement: differential **29/30** (C backend
  **22/30**), fuzz **278/300** (seed 7; 1 symptom
  `matches!` literal operand), bench **14/14**, oracle security **9/9**.
  New: O55 bounds variants (empty Vec/inverted range),
  O56 entry forms, O57 push measurement series, O59 D6/D7 additions, and
  O60 measurement expansion.
- **String store bounds fix (2026-12-03):** `v[i] = s` on `Vec<String>`
  checks `0 <= i < len` and traps on OOB (`vec_string_store_oob` green).
  This makes **oracle 90 green / 103 red** (19 rejected / 17 extension) and
  **4 of 11 bounds path classes checked, 7 open**. Dist rebuilt:
  16,862,037 B, SHA `65d3ff76…`; fixpoint/selfhost sizes remain the
  last measurement (16,799,728 B / 16,850,364 B).
- **Prep R7:** **240 expected (63 green / 160 red / 17 rejected)**;
  newly green include `drop_tail_call_move_chain`, `drop_panic_in_drop_vec`,
  `assoc_type_gat_bound`, `string_push_str_10k`,
  `string_push_str_1k_interleaved`, `option_unwrap_or_else_chain`.
- **Apps R7:** **40/40** (39 corpus apps + regression `app_matrix_nested`
  from `apps/red/` (internal), now green); corpus **457/457** (297/98/49/13),
  rust100+apps **444/444** (405 + 39), J1 **646/457**.
- **Security:** **325 cases / 318 PASS / 0 FINDING / 7 INFO**
  (strict green); areas: ZIP/path 14, limits 9, manifest/vendor 18,
  parser 6, build server 5, CLI 33, fuzz 200, apps 40.
- **More numbers:** T3 vendor **74 cases (73 green, 1 open)**,
  J2 **146/146** (16 open), J4 **7/9 shared+link** (2 MSVC skips),
  host-ABI **141/141**, release selftest **21/21**.
- **P0 bounds (7 open):** `StoreIndex` scalar/named/byte, `LoadAt`
  named, double-index reads (inner/outer), double-index store, and
  `StrSlice` (upper/lower bound) do not check. Checked: scalar load
  (incl. empty Vec), String pair load, byte load, and String store.
- **P0 `entry()` binding form:** `entry_count_explicit`,
  `entry_count_100_keys`, and `entry_mixed_forms` (difference exactly 1)
  remain red; differential `btree_entry_default`: 10000 instead of 10321.
  **Green:** statement form, `and_modify`, first-wins;
  `*m.entry(k).or_default() += 1` is parse-red.
- **P0 `push_str`/`push(char)`:** both append paths are unamortized.
  Measurement series 5k×2 → ~250 MiB, 10k×1 → ~500 MiB, 10k×4 → 2.0 GiB
  (at the limit), 40k → 763 MiB/13 s, 100k → 441 s/4 GiB OOM.
  amortized growth (P2) needs to be planned.
- **Docs R7** updates the public numbers, bounds/entry/push limits,
  and the host-ABI file/handle ABI v1.

### Helper rounds 3–6 (addendum)

- **Round 6:** oracle R8 (**174 cases: 80/66/19/9**, differential 20/20,
  fuzz 223/240, bench 8/8), apps R6 (**35/35**: 34 corpus apps +
  regression), prep R4 (**165 expected**), security **320/313/0/7**
  (strict green), Compat R5 and Docs R3.
- **Bounds fix (after R8):** The P0 finding (OOB read at `vec_index_oob`)
  is closed for `v[i]` reads of scalar/String: `TExpr::Load` checks
  `0 <= i < len` and traps on OOB (rustc parity); the local
  re-run counted **81/65/19/9**. The byte load followed in R9. **Open:**
  `StoreIndex` (`v[i] = x`), `LoadAt` (struct/enum elements), and
  `StrSlice`.
- **Host-ABI R1 (before R2):** host-side prototype `hostabi/` (internal)
  (**122/122** tests; VFS/OPFS/Node, path/time/env/IO, capabilities,
  ABI v1), not yet in the compiler path. R2 expands to **136/136** and
  the `fs_roundtrip` E2E path (see above).
- **Round 3:** oracle R5 (**136 cases: 79/35/19/3**, security 9/9),
  Compat R3 (goal status patch, metrics, audit v2.612), apps R3
  (**20/20**: 19 corpus apps + regression `app_matrix_nested`).
- **Round 4:** oracle R6 (**147 cases: 79/46/19/3**), apps R4 (**25/25**:
  24 corpus apps + regression, 5 new T2 apps), prep R2 (115 expected),
  Compat R4 (goal matrix patch), and Docs R2.

## v2.607–v2.611 — Apps, security, Result

- **v2.607:** `Vec<Vec<T>>` as a parameter; apps **10/10**.
- **v2.608:** security P0: parser depth, T4 `package.build`, `/build-native` timeout.
- **v2.609:** ZIP hardening (absolute paths, duplicates, symlinks, name/count limits), probe escape protection.
- **v2.610:** Result locals with methods.
- **v2.611:** Result annotation and `match f(n) { Ok/Err }`.
- **Integration:** apps **15/15**, security **44 PASS / 0 FINDING / 1 INFO**,
  654 tests, corpus **429/429**, rust100+apps **418/418**, CLI **56/56**.
- Fixpoint **16,729,132 B / 32.00 s**; guest **619/831 MiB**, reserve **1217 MiB**.

## v2.604–v2.606 — Oracle P0 fixes

- **v2.604:** `write!`/`writeln!` duplication, `HashSet::remove -> bool`,
  `%` overflow (`MIN % -1` traps), pending probe fix.
- **v2.605:** `?` on `Option` parameters/locals, incl. None propagation
  and compile-fail for invalid combinations.
- **v2.606:** `RefCell::borrow_mut` write-back; mutations take effect again.
- **Integration:** apps (9/10), security (31 PASS/13 FINDING), compat audit
  (645 tests, 421 corpus, J2 146/16, J4 9/9).
- C differential **57 examples**, corpus **421/421**, rust100+apps **410/410**,
  CLI E2E **54/54**, 645 tests.
- Fixpoint **16,599,937 B / 41.02 s**; guest **615/827 MiB**, reserve **1221 MiB**.

## v2.595–v2.603 — Vec index and filter chains

- **v2.595:** `v[i].len()/is_empty()` on Vec elements (String, `Vec<Vec<T>>`, field Vecs).
- **v2.596:** double index `v[i][j]` read; C emitter fix for scalar loads.
- **v2.597:** assignment `v[i][j] = x`.
- **v2.598:** `filter(..).position(..)`.
- **v2.599:** `v[i][j].len()/is_empty()`.
- **v2.600:** `lines().filter(..).position(..)`.
- **v2.601:** `filter(..).any/all(..)` incl. bool return fix (`!all`).
- **v2.602:** `filter(..).find(..)`.
- **v2.603:** `filter(..).last()` and `filter(..).sum()`.
- C differential **52 examples**, corpus **410/410**, rust100 **399/399**,
  CLI E2E **54/54**, 638 tests.
- Fixpoint **16,572,606 B / 46.81 s**; guest **614/826 MiB**, reserve **1222 MiB**.

## v2.594 — `Vec<Vec<T>>::push(vec![…])`

- Inline Vec literals may be pushed directly as an element into `Vec<Vec<T>>`
  (`v.push(vec![1, 2])`, also empty and as an expression); applies to
  scalar/String inner types and field Vecs. Additionally native 9-target matrix,
  reproducibility, and browser P0 merge (see below).
- **T3 core patch applied:** Cargo parity for `..` paths, vendor config,
  `package` aliases, `[lib] path`, target-active deps, `links`/`staticlib`, and
  crate module namespace; T3 **47/47**, CLI E2E **54/54**.
- Oracle `vec_push_veclit` (4 checks, 15), C differential 43 examples,
  corpus 401/401, rust100 390/390, CLI E2E 54/54 (after native merge).
- Fixpoint 16,289,688 B / 28.57 s; guest 606/813 MiB, reserve 1235 MiB.

## v2.593 — `Option::filter(..)`

- `Option<T>::filter(..)` for scalar payloads, as chain and
  method form; `is_some`/`is_none`/`unwrap`/`unwrap_or`/`expect` and
  `ok_or_else(..)?` work on the result.
- Oracle `option_filter` (10 checks, 1023), C differential 42 examples,
  corpus 397/397, rust100 389/389.
- Fixpoint 16,283,512 B / 36.92 s; guest 606/813 MiB, reserve 1235 MiB.

## v2.592 — `filter` chains at `min`/`max`

- `iter().filter(..).min()/max()/min_by_key()/max_by_key()/min_by()/max_by()`
  for Vec bases; no match → else branch.
- Oracle `iter_filter_minmax` (10 checks, 1023), C differential 41 examples,
  corpus 396/396, rust100 388/388.
- Fixpoint 16,245,363 B / 39.47 s; guest 605/812 MiB, reserve 1236 MiB.

## v2.591 — nested `matches!` wildcard

- `matches!(x, E::V(Inner::M(_)))` compares only the inner variant and
  ignores the payload (rustc semantics), including `&&`/`!` combinations.
- Oracle `matches_nested_wildcard` (11 checks, 2047), C differential 40
  examples, corpus 395/395, rust100 387/387.
- Fixpoint 16,230,849 B / 39.30 s; guest 604/811 MiB, reserve 1237 MiB.

## v2.590 — `macro_rules!` repetition with literal prefix

- Rules such as `(sum $($x:expr),*)`, `(prod …)`, `(total $($x:expr);*)`, and
  `(plus $($x:expr),+)` are selected by their literal prefix; an empty
  `*` repetition is allowed, `+` requires at least one item.
- Oracle `macro_rules_literal_repetition` (7 checks, 127), compile-fail 116.
- C differential 39 examples, corpus 394/394, rust100 386/386, CLI E2E 49/49.
- Fixpoint 16,229,534 B / 27.12 s.

## v2.589 — `iter().rposition(..)`

- Returns the **last** match as `Option<usize>`; usable in
  `if let`, `unwrap_or`, `is_some`/`is_none`, and Option tails.
- Predicate: one closure parameter, `bool`; only Vec bases (not
  `lines()`/`chars()`).
- Oracle `iter_rposition` (15 checks, 32767), C differential 38 examples,
  corpus 393/393, rust100 385/385.
- Fixpoint 16,226,108 B / 34.31 s.

## v2.588 — char patterns in String methods

- `split(';')`, `split_once(',')`, `find(':')`, `contains(';')`,
  `starts_with('a')`, `replace(':', "-")`, `strip_prefix('!')`, and other
  String methods accept ASCII char literals as patterns.
- `trim_matches` keeps its existing char lowering.
- Oracle `char_patterns` (15 checks, 32767), C differential 37 examples,
  corpus 392/392, rust100 384/384.
- Fixpoint 16,225,684 B / 42.18 s.

## v2.587 — `Box<T>` fields in structs and Vec elements

- `Box<i32>`/`Box<String>` (also `Box<str>` → `String`) as a struct field
  (1 slot); `Box::new(..)` in struct literals.
- Equality compares the **pointees** instead of the pointers, also for
  `Vec<B>` elements with Box fields.
- Limits: no direct field read access (`*b.x`), no
  `Box<Struct/Enum/Vec>` as a field, no mutation through the Box.
- Oracle `struct_box_fields` (12 checks, 4095), compile-fail
  `box_feld_lesen_lehnt_ab`; C differential 36 examples, corpus 391/391,
  rust100 383/383.
- Fixpoint 16,223,445 B / 52.82 s.

## v2.586 — `count()` over more adapters

- `take(n).count()`, `skip(n).count()`, `rev().count()`, and `bytes().count()`
  for the documented Vec/String subset.
- Oracle `iter_count_adapters` (17 checks), regression.
- C differential 35 examples, corpus 390/390, rust100 382/382, CLI E2E 49/49.
- Fixpoint 16,193,438 B / 54.67 s.

## v2.585 — `cfg`/`cfg_attr` on parameters/variant fields

- `cfg`/`cfg_attr` are evaluated on function parameters and enum variant fields;
  conditional `self` is clearly rejected.
- Oracle `cfg_attr_params_variants` (55), C differential 34 examples.
- Corpus 389/389, rust100 381/381, CLI E2E 49/49.
- Fixpoint 16,171,998 B / 45.45 s.

## v2.584 — `take_while`/`skip_while` count

- `iter().take_while(..).count()` and `iter().skip_while(..).count()` for
  scalar/String elements; closure parameter, capture, and early stop
  like rustc.
- Oracle `iter_while_count` (16 checks), regression.
- Corpus 388/388, fixpoint 16,170,056 B.

## v2.583 — native/C backend hardening

- C backend: `LoadAt`/`LoadByte` check the address against `RT_MEM_SIZE`
  (`rt_ld_*_ck`, overflow-safe); no more undeclared locals.
- C-vs-WASM differential expanded to **33 examples** (incl. trap parity).
- Native platform matrix: **8 targets** (ELF x86_64/aarch64 glibc+musl,
  COFF x86_64/ARM64, Mach-O x86_64/ARM64) with objects and static archives.
- `build-native --target` additionally creates `static=` (`.a`/`.lib`).
- New: `scripts/native_sign.mjs` (codesign/notary scaffold, `--dry-run`).
- Agent limits: `native_c_agent.mjs --timeout-ms`, `--max-zip-bytes`.
- Docs: `docs/native.md`.

## v2.582 — struct-in-struct in Vec elements

- `Vec<Struct>` equality with struct-in-struct fields (recursive, correct
  outer stride).
- Oracle `vec_struct_in_struct_eq` (15 checks), regression green again.

## v2.581 — C-vs-WASM differential

- 16 more rust100 examples in the C differential (32 total).
- 0 skips/deviations incl. trap parity.

## v2.580 — Vec equality with nested payloads

- `Vec<Vec<T>>`/`Vec<Option<T>>` equality.
- More nested enum/Vec payload cases.

## v2.579 — Vec<Struct> with enum fields

- `Vec<Struct>` equality accepts enum fields (recursive, depth guard).
- `named_elem_eq_stmts`/`texpr` with relative slot offsets.

## v2.575–v2.578 — Language/patterns

- v2.578: Vec equality incl. nested payloads.
- v2.577: `var == var` with nested enum payloads.
- v2.576: nested enum payload equality and `matches!`.
- v2.575: `macro_rules!` literal patterns and `expr` fragment parenthesization.
- v2.574: lint/item attributes at stable positions.
- v2.573: float literals with long decimal places (exact 5^k shortening).

## v2.560–v2.572 — Std/manifest/packaging

- v2.572: manifest targets (`[lib] name`, `[[bin]] name`) and
  `[profile.dev/release] debug-assertions`.
- v2.571: `Vec<Struct/Enum>::get_mut` on struct field Vecs.
- v2.570: `get_mut` for scalar/String with arbitrary body.
- v2.569: `Vec<Named>::get_mut` with arbitrary body.
- v2.568: `Vec<scalar/String>::iter().find`.
- v2.567: `matches!` payload literals + `Vec<Named>::iter().find`.
- v2.563: float precision `{:.p}` in the range 1e15…2^53.
- v2.560: static libraries `.a`/`.lib` in `build-native`.

## Browser/P0

- Serverless builder under `examples/builder_web/`.
- OPFS persistence, localStorage fallback, reset, memory display.
- Service worker/offline, update notice, `?nosw=1`.
- Progress/cancel, error panel, ZIP import/export, ZIP download.
- **Local versions** (`versions.mjs`, max. 8, export) and **opt-in diagnostics**
  (`telemetry.mjs`, local, max. 50 events, no PII).
- **Mobile budget:** 64 MiB standard/big, ~230 MiB stress, budget 512 MiB
  (`guest.mobileOk`).
- Chrome headless smoke, Firefox cross smoke; WebKit 27.2 tested with a
  documented stack skip (`webkit-wasm-stack`), until the core frames shrink.

## Fixpoint / Selfhost

- The compiler compiles its own source; `c2 == c3` is
  byte-identical.
- As of v2.612: approx. **16.80 MB** fixpoint artifact (`c2==c3`
  16,799,728 B); selfhost `whole` 16,850,364 B; guest peak approx. **620/834
  MiB** (reserve ~1214 MiB).
- The fixpoint is the strongest bound for changes to the compiler core.

## Migration

### From v2.5xx to v2.594

- **Language:** Box fields in structs/Vec elements, char patterns in
  String methods, `rposition`, macro rules with literal prefix,
  `Option::filter`, `filter` chains at `min`/`max`, and
  `Vec<Vec<T>>::push(vec![…])` are new; no breaking changes to the
  T0/T1 surface.
- **Native:** `build-native --target` now additionally returns `static=`; new
  scripts `platform_matrix.mjs`/`native_sign.mjs`. Existing calls remain
  compatible.
- **Browser:** builder loads `dist/compiler.wasm`/`dist/wasmrust.js`; for
  self-hosting set `?compiler=`/`?runner=`.
- **Docs:** `docs/native.md`, `tutorial-t0.md`, `std-api.md`,
  `deployment.md`, `faq.md` new; `docs/README.md` is the index.
- **Package:** include `dist/package.json` (`type: module`) and `SHA256SUMS`.

### Breaking changes

There are no intentional breaking changes to the T0/T1 surface. Unsupported
APIs remain clear errors; T4 (`build.rs`, proc macros, native
deps) is still rejected.

## Verifying a release

```sh
cargo +1.100.0 build --workspace
cargo +1.100.0 test -p compiler
./scripts/gate.sh --full
node dist/example.mjs
(cd dist && shasum -a 256 -c SHA256SUMS)
```

`scripts/release.sh` creates `release/` with manifest, SBOM, hashes, and
`ATTESTATION.json` (`signed:false` as long as no certificates are present).
`scripts/release_verify.mjs` checks the binding; `scripts/ci/verify.mjs` checks
additionally SBOM/provenance, `TOOLCHAIN-ADDON.json`/`ASSETS.json`,
signing preflight, and `CI-CHECKSUMS.txt`. `scripts/ci/release_reports.mjs`
writes `compat/j6-release.json` and `compat/rel-consistency.json`; the
release only counts as consistent when `i4-release.json`, `rel-verify.json`,
and the version match.

## Known limits

- No complete Rust std; see [`std-api.md`](std-api.md).
- Panics produce a trap without a message.
- Cross-link needs `zig`; without zig, objects/archives remain.
- Codesign/notary need certificates/Apple ID.
- Maps/sets are Vec-based (O(n)); performance is not LLVM level.
- **D6:** `std::path`/`std::time`/`std::env` are missing (oracle O31/O37;
  **27 red D6 cases**, R11 +2: path/Duration/SystemTime/env).
- **D7:** async only ready futures; async closures, async struct return, and
  `await` in sync fn are open (oracle O32/O33).
- **Adapters:** chained option/result adapters remain open; unit-Ok is
  complete.
- **String fields/tuple String/`Vec<char>`:** app findings, open.
- **Vec index bounds:** **23/23 oracle cases green** (store/named/byte/
  VecVec/LoadAt/StrSlice); internal copy/comparison loops remain
  as a limit.
- **`entry()` binding form:** fixed (entry reference); inline
  `*m.entry(..) += 1` and String entry bindings remain open.
- **Historical state:** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` had no map effect; statement form and `and_modify`
  work.
- **Host-ABI:** prototype `hostabi/` (internal; 141/141, `fs_roundtrip` +
  file/handle ABI **v1**), but not yet in the compiler/glue path.
  `file_*` imports/`FileTable` are done host-side; core handle type
  and `std::fs::File`/`OpenOptions` are missing (memory mode = ABI-2).
- **`push_str`/`push(char)`:** allocates per call; repeated appending
  is O(n²) (5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 characters ≈ 2.0 GiB
  guest, 100k OOM).

## Versioning scheme

`VERSION` is a sequential number (e.g., `2.583`). Every snapshot contains
`dist/BUILD-INFO.txt` with version, date, Wasm hash, and `source_newest`.
