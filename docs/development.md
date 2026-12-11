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
| `tests/differential.rs` | rustc-native differential (active: 306/434, 0 mismatches) |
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

## Current state (v2.704)

- 942 tests (gate), rust100+apps **454/454** (405 rust100 + 49 apps),
  CLI E2E **56/56**, corpus **469/469** (t0 297, t1 98, t2 59, t3 15),
  compile-fail 158.
- Apps runner **50/50** (49 corpus apps + internal regression `app_matrix_nested`
  from `apps/red/`, green); oracle **276** (212 green / 0 red /
  32 rejected / 32 extension); security **480 cases / 474 PASS /
  0 FINDING / 6 INFO** (strict green).
- Prep **294 expected** (269/5/20); T3 vendor **114 cases** (114 green,
  0 open); J2 std **159/159** (4 open).
- **split_whitespace next/last (v2.704):** `s.split_whitespace()
  .next()/last()` as `Option<&str>` (temp vec, tag=len>0);
  regression `str_split_whitespace_next_last_rustc_parity` = 8191
  (rustc-verified).
- **lines next/last option (v2.703):** `s.lines().next()/last()` as
  `Option<&str>` (byte scans, trailing-newline trim, empty -> None);
  regression `str_lines_next_last_rustc_parity` = 4095 (rustc-verified).
- **split next/last option (v2.702):** `s.split(sep).next()/last()` as
  `Option<&str>` (if-let, comparisons, is_some/is_none) via
  `opt_str_chain_parts`; regression
  `str_split_next_last_rustc_parity` = 1023 (rustc-verified).
- **rev/enumerate+skip/take count (v2.701):** `iter_adapter_count`
  (clamped length for skip/take combined with rev/enumerate);
  regression `iter_adapter_count_rev_skip_take_rustc_parity` = 1023
  (rustc-verified).
- **bytes nth option (v2.700):** `s.bytes().nth(k)` via parser collapse
  to `__wrs_chars_nth` (reads `as_bytes()[n]`); regression
  `bytes_nth_option_rustc_parity` = 255 (rustc-verified).
- **next/last is_some/is_none (v2.699):** `chars()/bytes(..).next()/last()`
  with `.is_some()`/`.is_none()` via `infer_chain` (tag slot);
  regression `chars_bytes_next_last_is_some_rustc_parity` = 255
  (rustc-verified).
- **to_degrees/to_radians (v2.698):** `x.to_degrees()`/`x.to_radians()`
  for `f64`/`f32` as multiplication with the exact factor
  (57.29577951308232 / 0.017453292519943295); regression
  `float_to_degrees_radians_rustc_parity` = 63 (rustc-verified).
- **find/rfind option compare (v2.697):** `s.find/rfind(pat)` in
  option comparisons (`Some(k)`/`None`) via `str_find_expr` +
  `str_find_option_base` (`[tag,fd]` from `str_find_scan`); regression
  `str_find_option_compare_rustc_parity` = 127 (rustc-verified).
- **bytes next/last option (v2.696):** `s.bytes().next()/last()` in option
  comparisons (`Some`/`None`) via `bytes_next_last_from_str`
  (`[tag,byte]`, tag = `len>0`); regression
  `bytes_next_last_option_rustc_parity` = 95 (rustc-verified).
- **chars last option (v2.695):** `s.chars().last()` in option
  comparisons (`Some`/`None`, ASCII) via `chars_last_from_str` +
  `chars_next_from_pair`; regression
  `chars_last_option_rustc_parity` = 31 (rustc-verified).
- **rev/enumerate count (v2.694):** `chars/bytes(..).rev().count()` and\n  `v.iter/into_iter().rev()/enumerate().count()` as 1:1 terminals;\n  regression `rev_enumerate_count_rustc_parity` = 63 (rustc-verified).\n- **map/filter-map count (v2.693):** `split/lines.map(f).count()` and\n  `.filter(p).map(f).count()` use the base/filter counters (map is\n  1:1 and lazy); regression `str_split_lines_map_count_rustc_parity`\n  = 63 (rustc-verified).\n- **split filter count (v2.692):** `split/rsplit/split_terminator\n  (sep).filter(pred).count()` for `Vec<&str>` via temp vec +\n  predicate counter; regression `str_split_filter_count_rustc_parity`\n  = 63 (rustc-verified).\n- **replacen char patterns (v2.691):** parser coercion\n  `map_char_pattern_args` covers `replacen` position 0; regression\n  `str_replacen_char_pattern_rustc_parity` = 31 (rustc-verified).\n- **rsplit collect (v2.690):** `s.rsplit(sep).collect()` for `Vec<&str>`\n  via temp vec + backwards VecPushStr copy; regression\n  `str_rsplit_collect_rustc_parity` = 31 (rustc-verified).\n- **find/rfind as values (v2.689):** `s.find(pat)`/`rfind(pat)` with\n  `.is_some()`, `.is_none()`, `.unwrap_or(..)` via `str_find_scan`;\n  regression `str_find_rfind_value_rustc_parity` = 255 (rustc-verified).\n- **to_ascii_case aliases (v2.688):** `String::to_ascii_uppercase()`/\n  `to_ascii_lowercase()` as aliases of the ASCII case helpers (var,\n  chains, literals, unannotated lets); regression\n  `string_to_ascii_case_rustc_parity` = 31 (rustc-verified).\n- **chars enumerate/char_indices (v2.687):** `for (i, c)` over
  `chars().enumerate()`/`char_indices()` (byte index = char index for
  ASCII) plus `char_indices().count()`/`chars().enumerate().count()`;
  regression `chars_char_indices_enumerate_rustc_parity` = 127
  (rustc-verified).
- **env result methods (v2.686):** `env::var(..).unwrap_or(..)` (eager)\n  and `unwrap_or_else(|_| ..)` (lazy) for String results; regression\n  `env_var_unwrap_or_unwrap_or_else_rustc_parity` = 63/47 (rustc-verified).\n- **lines/split skip/take collect (v2.685):** `lines()/split()/\n  split_terminator().skip(k)/take(k).collect()` for `Vec<&str>`\n  via temp vec + VecPushStr copy loop; regression\n  `str_split_lines_skip_take_collect_rustc_parity` = 1023 (rustc-verified).\n- **Vec iter collect chains (v2.684):** into_iter/iter with rev,
  skip(k), take(k) and map/filter (1-2 adapters, both rev positions)
  for Vec<scalar/String> via `lower_iter_collect_chain`; regression
  `vec_iter_collect_rev_skip_take_rustc_parity` = 32767 (rustc-verified).
- **String::from_iter (v2.683):** collect alias for chars/bytes chains
  (rewritten onto the collect machinery, annotated and unannotated);
  regression `string_from_iter_rustc_parity` = 63 (rustc-verified).
- **String::replacen (v2.682):** limit-aware `str_replace_from`
  (replace stays unlimited), dynamic n, empty replacement,
  non-overlapping matches; regression `string_replacen_rustc_parity` =
  4095 (rustc-verified). Empty pattern with replacen is a documented
  boundary.
- **skip/take chain adapters (v2.681):** `chars()/bytes().skip(k)/take(k)`
  (incl. map/filter after, rev before) for String/`Vec<u8>`/`Vec<char>`
  via an if guard on the loop index; regression
  `chars_bytes_skip_take_chains_rustc_parity` = 1023 (rustc-verified).
  `map().skip()` stays out of scope.
- **trailing rev after adapters (v2.680):** `.filter().map().rev()` and
  relatives for String/`Vec<u8>`/`Vec<char>` via outer-rev peeling with
  XOR against inner rev; regression
  `adapter_chain_trailing_rev_rustc_parity` = 1023 (rustc-verified).
- **{:e} precision < 1e22 (v2.679):** `{:.pe}`/`{:.pE}` (p 0–15)
  for f64/f32 via the f64 digit path with a 16-digit rounding window and
  carry; `>= 1e22` traps; regression
  `float_exp_precision_big_magnitude_rustc_parity` = 2047 (rustc-verified,
  oracle 1242/1242).
- **Vec<char> chains (v2.678):** identity, rev, map, filter,
  filter+map and bytes->char collect into `Vec<char>` via
  `vec_char_collect_chain`; regression
  `vec_char_collect_chains_rustc_parity` = 479 (rustc-verified).
- **filter/map adapter chains (v2.677):** `filter().map()`, `map().filter()`,
  `filter().filter()`, `map().map()` and rev variants for String and
  `Vec<u8>` collect via `collect_chain_parts` +
  `bytes_collect_chain_build`; regression
  `chars_bytes_adapter_chains_rustc_parity` = 32767 (rustc-verified).
- **float display/debug magnitudes < 1e22 (v2.676):** `{}`/`{:?}`
  (incl. `{:#?}`) for f64/f32 up to < 1e22 via shortest search over a
  15-digit rounding window; `>= 1e22` traps; regression
  `float_display_big_magnitude_rustc_parity` = 8191 (rustc-verified,
  oracle 1182/1182).
- **Vec<u8> from bytes chains (v2.675):** `bytes().map/filter/rev()`
  collect via `vec_u8_from_bytes`; regression
  `bytes_vec_map_filter_rev_rustc_parity` = 63 (rustc-verified).
- **Path subset (v2.674):** `is_absolute` stub fixed (real first-byte
  check), `is_relative`, `join` on String vars, `with_extension`,
  `display().to_string()` and `to_str().unwrap_or`; path parts
  (`file_name/extension/file_stem/parent().unwrap_or`) are a documented
  subset extension. Regression `path_absolute_join_extension_rustc_parity`
  = 1023 plus subset `path_parts_subset` = 63 (rustc-verified).
- **bytes map collect (v2.673):** `bytes().map(..).collect()` as String
  incl. rev via bytes sources in `chars_source_of`; regression
  `str_bytes_map_collect_rustc_parity` = 31 (rustc-verified).
- **bytes views and bytes iteration (v2.672):** `for b in s.bytes()`
  incl. rev, `Vec<u8>` collect, `as_bytes().to_vec()` and `&[u8]` views;
  regression `str_bytes_views_rustc_parity` = 127 (rustc-verified).
- **chars map collect (v2.671):** `chars().map(..).collect()` incl. rev
  and `to_ascii_uppercase/lowercase` via value-slot map params and
  StoreByte; regression `str_collect_map_chars_rustc_parity` = 127
  (rustc-verified).
- **chars filter collect (v2.670):** `chars().filter(..).collect()` and
  `chars().rev().filter(..).collect()` via value-slot closure params and
  StoreByte matches; regression `str_collect_filter_chars_rustc_parity` =
  511 (rustc-verified).
- **string collect from chars (v2.669):** `s.chars().collect()`,
  `s.chars().rev().collect()` and `Vec<char>` iter/into_iter collect via
  alloc + StoreByte loops; regression
  `str_collect_from_chars_rustc_parity` = 1023 (rustc-verified). Byte/ASCII
  semantics.
- **splitn collect (v2.668):** `s.splitn(n, sep).collect()` as
  `Vec<&str>` via the `limit` slot in `split_collect_stmt` (n=0 empty,
  n=1 whole, take-rest branch); regression
  `strings_splitn_collect_rustc_parity` = 2047 (rustc-verified).
- **Vec capacity/extend_from_slice/fill (v2.667):** `capacity()` reads the
  cap slot, `extend_from_slice` shares the grow path, `fill` sets every
  element (scalar/String, var and field Vecs); regression
  `vec_capacity_extend_fill_rustc_parity` = 2047 (rustc-verified).
- **Duration foundations (v2.666):** `Duration::ZERO`, `is_zero` and the
  deterministic surface (from/as units, `+ - * /`, comparisons, min/max,
  checked/saturating_add); regression
  `duration_zero_is_zero_rustc_parity` = 24575 (rustc-verified). Boundary:
  Duration is erased to i64, negative results follow i64 semantics.
- **float magnitudes >= 9.2e18 (v2.665):** `{:.p}` for f64/f32 is exact
  below < 1e22 via f64 digit extraction (`tb` path in f64); `>= 1e22` traps
  as the documented boundary; regression
  `float_format_big_magnitude_rustc_parity` = 959 (rustc-verified); the C
  backend now emits float literals >= 1e19 in exponent form.
- **struct statics with Vec fields (v2.664):** `Vec::new()` is
  rustc-verified (127), `vec![..]` in statics is a documented subset
  extension (2047) covering index, len/is_empty, iter/rev, methods with Vec
  fields and String-Vec index lets; regressions
  `struct_statics_vec_new_rustc_parity` and `struct_statics_vec_extension`.
- **methods on struct statics (v2.663):** `P.sum()`, `Q.scaled(2)`,
  `P.moved()` and static/const structs as arguments via temp-struct
  materialization and ArgKind::Custom; regression
  `struct_static_methods_rustc_parity` = 7430584 (rustc-verified). Open:
  struct statics with Vec fields.
- **struct statics (v2.662):** `const`/`static NAME: Pt = Pt { .. };`
  with field access folding and let copies; regression
  `struct_statics_rustc_parity` = 255 (rustc-verified). Open: struct
  statics with methods/Vec fields.
- **iterator adapters over array statics (v2.661):** `.rev()`,
  `.filter(..)`, `.enumerate()`, `.map(..)` via `const_arr_iter_subst` on
  the temp Vec; regression `static_array_iter_adapters_rustc_parity` =
  1058534855 (rustc-verified).
- **for/iter over array statics (v2.660):** `for x in TABLE` and
  `for x in TABLE.iter()` via `const_arr_iter_src` plus a synthetic temp Vec
  before the loop; regression `static_array_for_iter_rustc_parity` =
  345626070 (rustc-verified). Open: rev/adapters over array statics.
- **const/static arrays (v2.659):** `const`/`static NAME: [T; N] = [..];`
  with constant/dynamic indexing (OOB traps), len/is_empty folding and
  let copies; regressions `static_array_consts_rustc_parity` = 12707/12710
  and `static_array_out_of_bounds_traps` (rustc-verified). Open: for/iter
  over array statics, struct/String arrays.
- **{:.16} float precision (v2.658):** `format!("{:.16}", x)` for
  non-exponential specs (mid-path routing for |x| >= 1 at prec > 9, plain
  fractions < 0.9 direct); regression
  `float_format_precision16_rustc_parity` = 1023 (rustc-verified, 10
  checks incl. f32 promotion). Open: magnitudes >= 9.2e18.
- **literal receivers for parse (v2.657):** `"42".parse::<i32>()` via the
  parser postfix collapse and `parse_terminal_build` (unwrap/unwrap_or/
  expect/is_ok/is_err on literal and variable receivers, i32/f64);
  regressions `str_parse_literal_receiver_rustc_parity` = -121053694 and
  `str_parse_literal_receiver_subset` = 128. Match-call on a literal stays a
  parser boundary.
- **`?` on parse (v2.656):** `s.parse::<T>().map_err(|_| 1)?` and the
  direct subset form `s.parse::<T>()?` in Result fns via
  `parse_question_call` rewrites (infer_question, try_let_question,
  try_let_map_err, result_question_map_err); regressions
  `str_parse_question_rustc_parity` = -165071942 and
  `str_parse_question_subset` = 13990496. Literal receivers stay a parser
  boundary.
- **str::parse as Result locals (v2.655):** `let r = s.parse::<i32>();`
  binds a real Result local (prepare helpers `__parse_res_*`, `@res`
  machinery, annotated form included) with is_ok/is_err/unwrap/unwrap_or/
  expect and statement match; regression `str_parse_result_rustc_parity` =
  763834818 (rustc-verified). Open: `?` on parse chains, literal receivers.
- **J2 boundaries documented (v2.654):** `compat/j2-std-report.json` now
  carries a structured `boundaries` section (proc-macros, build.rs) with
  reasons instead of counting them as open work; the dashboard line shows
  "0 unsupported, 2 boundaries". Both features require rustc/cargo-side
  expansion, while the selfhost path is cargo-free and the T4 gate rejects
  them (only forced with `--allow-unsupported`, no support promise).
- **flat_map with field/call closures (v2.653):**
  `|_x| bag.xs.clone()` (FieldGet/vec_ref) and `|_x| mk()` (Vec-returning
  call via CallStore temp) for sum/count/collect; regression
  `iter_flat_map_field_call_closure_rustc_parity` = -84098067
  (rustc-verified, i32 overflow parity).
- **flat_map with Vec-variable closures (v2.652):**
  `v.iter().flat_map(|_x| w.clone()).sum()/count()` — non-literal body as a
  Vec reference, inner index loop for sum, length slot for count,
  Vec<String> for count; regression
  `iter_flat_map_vec_closure_rustc_parity` = 9060081 (rustc-verified).
  Named elements/call closures stay open.
- **flat_map collect (v2.651):** `let w: Vec<T> = v.iter().flat_map(|x|
  vec![...]).collect()` via `lower_flat_map_collect` (VecPush/VecPushStr,
  destination type match incl. Vec<String>); regression
  `iter_flat_map_collect_rustc_parity` = 615825700 (rustc-verified).
  Non-literal closures stay open.
- **flat_map-lite (v2.650):** `v.iter().flat_map(|x| vec![...]).sum()/
  count()` for Vec<scalar/String> sources, side-effect faithful; non-literal
  closures and collect stay rejected; regression
  `iter_flat_map_sum_count_rustc_parity` = 66065720 (rustc-verified);
  subset trap `Vec<(TExpr, TExpr)>` fixed via parallel Vecs.
- **fold over Vec<String> (v2.649):** `v.iter().fold(init, |acc, s| ...)`
  with scalar accumulator, Str element pair, Str-multi closure param;
  regression `iter_fold_string_rustc_parity` = 7124317 (rustc-verified).
  map+fold on String rejected.
- **min_by()/max_by() for Vec<String> + rustc tie semantics (v2.648):**
  comparator params as Str multis, chain cmp on MethodCall receivers live;
  max/max_by/max_by_key return the last maximal element on ties, min/min_by
  the first; regression `iter_minmax_by_string_rustc_parity` = 1944259970
  (rustc-verified; tie oracle 210).
- **min()/max() for Vec<String> (v2.647):** lexicographic via the str_cmp
  builtin, two-slot pairs for best/cur, Str bind as multi, filter support;
  map/by_key/by on String rejected; regression
  `iter_minmax_string_rustc_parity` = 1006150702 (rustc-verified).
- **split_at tuple variables (v2.646):** `let t = v.split_at(i); let (a, b)
  = t;` via `CompositeId::VecPair(Ty)` (6 slots); destructuring aliases the
  halves; multiple destructuring, field receivers, `_` names; regressions
  `vec_split_at_pair_rustc_parity` = 4236905 and
  `vec_split_at_pair_out_of_bounds_traps` (rustc-verified). Side finding:
  guest rejects enum assignment from clone (helper restructured).
- **match-split_at guards (v2.645):** `(a, b) if guard` in
  `match v.split_at(i)` — guard after the tuple binds, split unconditional
  (OOB panic preserved), failing guard runs the `_` fallback (required with a
  guard); regression `match_split_at_guard_rustc_parity` = 572563058
  (rustc-verified).
- **match split_at as a value expression (v2.644):**
  `match v.split_at(i) { (a, b) => ... }` as statement and value; parser
  tuple pattern, `infer_matchcall_split_at` with the shared `split_at_build`
  core; regression `match_split_at_rustc_parity` = 1303526612
  (rustc-verified). Open: guards, temporary tuple variable.
- **split-match guards (v2.643):** `Some((a, b)) if guard` for
  `match v.split_first()/split_last()` — guard inferred after the tuple
  binds, evaluated only in the non-empty branch, failure falls to `None/_`;
  Unit matches emit the inner guard If as a statement; regression
  `match_split_guard_rustc_parity` = 608063179 (rustc-verified).
- **match split_first/split_last (v2.642):** `match v.split_first() {
  Some((a, b)) => ..., None/_ => ... }` via `infer_matchcall_split_edge`
  (TExpr::If with guard/binds, value and statement arms); regression
  `match_split_edge_rustc_parity` = -314136251 (rustc-verified). Side finding:
  `if let V(x) = &v[0]` is misrouted as an expression by the parser
  (workaround: element let). Open: split-match guards.
- **Vec::split_last (v2.641):** `if let Some((last, rest)) =
  v.split_last()` for Vec<scalar/String> (last at len-1, rest from the first
  len-1 elements, shared helper `iflet_split_edge`); regression
  `vec_split_last_rustc_parity` = 660860 (rustc-verified). Open: match forms.
- **Vec::split_first (v2.640):** `if let Some((first, rest)) =
  v.split_first()` for Vec<scalar/String> (first via Load, rest via
  alloc+MemCopy from index 1, None branch for empty vectors; field receivers,
  `_` names); regression `vec_split_first_rustc_parity` = 1496497230
  (rustc-verified). Open: `match v.split_first()`, split_last.
- **Vec::split_at (v2.639):** `let (a, b) = v.split_at(i)` for
  Vec<scalar/String> (guard 0<=i<=len with trap, alloc+MemCopy, String split);
  regressions `vec_split_at_rustc_parity` = 1122682487/1122684287/1122686987
  and `vec_split_at_out_of_bounds_traps` (rustc-verified). Open: split_at as
  value expression, split_first.
- **filter().map().step_by() for sum/count/collect (v2.638):** match
  counter after the map, rev support (rev changes the selection under step);
  closes the step_by adapter matrix; regression
  `filter_map_step_by_rustc_parity` = 853604860/852804860/852904860/852404860
  (rustc-verified).
- **filter().map().count() and rev().filter().map() (v2.637):** count
  without running the map closure; rev works for filter+map sum/count/collect
  (reversed collect order); regression
  `filter_map_count_and_rev_rustc_parity` = 391805050 (rustc-verified).
  Still open: filter+map+step_by.
- **step_by().filter() for sum/count/collect (v2.636):** `elem_step` in the
  three filter helpers (step first, then filter; count without ceil);
  regression `step_by_filter_sum_count_collect_rustc_parity` =
  218942453/218882453/218842453/218802453 (rustc-verified). Still open:
  filter+map+sum.
- **filter().step_by() for sum/count/collect (v2.635):** match counter
  `mi % k`, step+rev in `infer_iter_filter_sum`, step in
  `lower_filter_collect`, `ceil(matches/k)` in `count_step_by`; regressions
  `filter_step_by_sum_count_rustc_parity` =
  6814260/6806260/6807260/6802260 and `filter_step_by_collect_rustc_parity`
  = 4453204 (rustc-verified). The opposite direction `step_by().filter()`
  remains open.
- **step_by().sum()/collect() (v2.634):** step slot in
  `infer_iter_sum`/`lower_map_collect`, both map chain orders, rev peel,
  copied/cloned identity, trap on k=0; regressions
  `step_by_sum_adapter_rustc_parity` = 1669978567/1669978507/1669978467/1669978477
  and `step_by_collect_adapter_rustc_parity` =
  1472933266/1472933206/1472933166/1472933126 (rustc-verified).
- **step_by adapter + chars().rev() (v2.633):** `for x in
  v.iter().step_by(k)` (temp step, trap on k<=0, continue scales by k,
  rev/enumerate, `count()` = ceil(len/k)), `chars().rev()` loops
  (backwards from len−1, byte semantics); regressions
  `step_by_iterator_adapters_rustc_parity` = 3166050/3160050/3156050/3152050,
  `step_by_zero_traps`, `chars_rev_loop_rustc_parity` = 24111173.
- **`Vec::binary_search` + `String::chars().nth` (v2.632):** binary_search
  (i32/i64/String) uses the prepare-injected monomorphic helpers; `chars().nth`
  folds onto `__wrs_chars_nth(s: &str, n: i32) -> Option<i32>` (byte
  semantics, negative/OOB = None; variable and struct-field receivers).
  Regression `chars_nth_and_binary_search_combo_rustc_parity` =
  1121948/1121968/1121008/1121008 (rustc-verified).
- **`Option::map_or`/`map_or_else` + `String::matches(pat).count()` (v2.631):**
  eager default (temp before the if) and lazy map_or_else branches with
  per-branch pending isolation; matches counts non-overlapping occurrences
  (empty pattern = chars+1, empty haystack = 1). Regression
  `option_map_or_and_string_matches_count_rustc_parity` =
  10640411/100740412/100740413 (rustc-verified).
- **Trait-object vtables (v2.629/v2.630):** dynamic dyn dispatch uses a
  data-section vtable (`InitVt`) and `call_indirect` for equal-layout impls;
  heterogeneous slot counts (prefix-compatible layouts, incl. i64/f64 and
  String prefixes) dispatch through synthesized
  `__dyn_t_<Impl>_<method>` thunks (pointer ABI, payload copied to the heap).
  Vtable data carries function names resolved by the emitter. Regressions
  `dyn_vtable_call_indirect_rustc_parity` = 6500525/-4300401/2600208,
  `dyn_vtable_fallback_heterogeneous_layout` = 5/-18/12 and
  `dyn_vtable_thunk_heterogeneous_prefix_rustc_parity` = 1503/409/709
  (rustc-verified).
- **Rc/Arc refcount (v2.628):** `Rc/Arc` (scalar payload) keep a real heap
  counter: `Rc::new` allocates it (1), `Rc::clone` increments and shares it,
  `Rc::strong_count` reads it; scope/early-exit/loop/match drops decrement it
  via `DropInfo.rc_cnt`. Counters are stored base-keyed in `drop_flags`
  (`RC_FLAG_KEY | base`), shadowing is last-wins; `rc_cell.rs` 9/9
  (rustc-verified).
- **Return-before-drop ordering (v2.627):** branch tails materialize into a
  temporary before scope drops; exit-drop injection materializes
  `return`/`MultiReturn` values (including nested in `Assign`/`Let`/
  `StoreAtTy` expressions) before emitting drops. `return <expr>` therefore
  evaluates before locals drop, like rustc (regression
  `drop_ordering_return_value_before_scope_drops` = 11233404).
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
  and by-value `mut String` parameters (40k/100k → 42–46 ms). Since v2.619/v2.620
  **all String struct fields** (hot fields, generic instances, and `@vtup`
  tuple fields) and **`Vec<String>` elements** use the rustc-style 3-slot
  layout (`ptr,len,cap`; Vec<String> elements are 12-byte records). Struct
  literals, assignments, copies, and Vec elements carry/reset the capacity;
  index, push, drain, range, equality, iteration, and VFS paths all use the
  new stride. Since v2.621 every `let` String local reserves a 3-slot
  record. Since v2.622 String **parameters and returns** carry
  `ptr,len,cap` (signatures and call sites pass/return three slots; `&mut`
  copy-back is guarded to 3-slot targets). Since v2.623 `Option<String>`
  payloads are four slots (tag + ptr,len,cap) and `Result<String,_>`
  payloads three (ptr,len,cap); the callers allocate the fourth/third slot
  consistently. The selfhost receiver `FnCx` was reduced from 320 to 300
  slots by bundling parallel metadata vectors (`ArrParam`, `CurConst`,
  interleaved `fn_ret` tables). To recover the browser `big` stack margin
  after the extra caller slots, the numeric method-dispatch block of
  `infer_methodcall` (2,124 lines) was extracted into
  `infer_methodcall_single`; the browser stack minimum dropped from
  0.73 MB to 0.70 MB (v2.622: 0.72 MB). Since v2.624 the global 512–768
  cap table is gone: every String local grows through its own cap slot
  (`base+2`), string assignments reset that slot to 0 (or copy a fresh
  callee cap), and non-3-slot payload binds fall back to an
  always-reallocating append. Since v2.625 every `Vec<String>` element's
  cap slot (bytes 8–11 of the 12-byte record) is written explicitly: 0 on
  push/store/collect/insert/get_mut, and moved as a third word by
  swap/sort/dedup/retain. Since v2.626 in-place growth on elements is
  supported: `v[i].push_str(..)`/`v[i].push(..)` load the record into a
  scratch triple, grow via its cap slot (bounds-checked) and write
  ptr/len/cap back — 100k in-place pushes run in <0.1 s. The old
  `StrLocalUse`/`StrFieldUse` scans are deleted; the compiler module shrank
  by ~0.69 MB and the guest emit peak dropped to 1,186 MiB.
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
  **327/434**, fuzz **360/360** (seed 10), bench **20/20**.
- Fixpoint **26,172,995 B / 133.5 s** (c2==c3, c1 26,173,645);
  selfhost `whole` **26,167,988 B**; dist **26,173,645 B**
  (SHA `7bb7234a…`). **Pause point.**
- Guest **917/1230 MiB**, reserve **~818 MiB** (budget 2 GiB).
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
