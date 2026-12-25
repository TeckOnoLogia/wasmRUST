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

## Current state (v3.014)

- 1252 tests (gate), rust100+apps **454/454** (405 rust100 + 49 apps),
  CLI E2E **56/56**, corpus **469/469** (t0 297, t1 98, t2 59, t3 15),
  compile-fail 157.
- Apps runner **50/50** (49 corpus apps + internal regression `app_matrix_nested`
  from `apps/red/`, green); oracle **276** (212 green / 0 red /
  32 rejected / 32 extension); security **480 cases / 474 PASS /
  0 FINDING / 6 INFO** (strict green).
- Prep **294 expected** (269/5/20); T3 vendor **114 cases** (114 green,
  0 open); J2 std **159/159** (4 open).
- **Named results of Option<Struct>/Option<Enum>::map_or/map_or_else (v3.014):**
  `let q: Q = o.map_or(Q{..}, |p| Q{..})` and `let q = o.map_or_else(|| Q{..}, |p|
  Q{..})` now work for struct and enum results in annotated and unannotated lets.
  Defaults may be literals, variables, clones or blocks with pre-statements
  (eager for `map_or`, lazy only in the else branch for `map_or_else`); closure
  block bodies with pre-statements, inline field access
  (`o.map_or(Q{..}, |p| Q{..}).a`), match closures with enum/struct literals and
  identity/clone (`|x| x`, `|x| x.clone()`, cross-type variable), `Option<Enum>`
  results from `Option<Struct>`/`Option<Enum>` as well as chains
  (`o.clone().map_or(..)`, `o.filter(..).map_or(..)`,
  `o.iter().find(..).map_or(..)`, `mkp(n).map_or(..)`,
  `mkp(n).clone().map_or(..)`) are supported. Examples: f1 `2409`/`4064`/`1416`
  (n=0/5/-3), f2 `261`/`491`/`133`, f3 `1095`/`920`/`1011`, f4 `72`/`87`/`77`,
  f5 `354`/`639`/`183`. Implementation: new helper `opt_expr_named_typename`
  (473) determines the named result type (StructLit/EnumLit/Var/Clone/Block
  tail/If branches/MatchE arms+wild); `try_let_map_or_named` (222) synthesizes an
  annotated let for unannotated lets; `opt_map_or_named_init` (598) materializes
  default and closure via `named_value_slots` with `env_mark`/`env_restore` and
  pending isolation in `Void(If(tag==1))`. Hooks: `check_let_tyname` 2,065 ->
  2,117 (+52, struct/enum branch), `check_let_unnannotated` 4,156 -> 4,161 (+5),
  `opt_ad_src_ok` 97 -> 102 (+5, `clone`/`to_owned` transparent for call-root
  chains). Regression `option_map_or_named_result_rustc_parity` = `2409 261 1095
  72 354 4064 491 920 87 639 1416 133 1011 77 183` (for each `n=0/5/-3`; f1
  `Option<P>` `map_or`/`map_or_else` `Q`: Some/None, default var/clone, block
  default + closure block, eager/lazy counters incl. closure laziness, inline
  fields; f2 `Option<E>`/`Option<ES>` enum/struct results with match closures,
  String payload, identity/clone/default enum; f3 chains
  `clone`/`filter`/`find`/`mkp`/`mkp.clone` with Some/None paths; f4 String-field
  struct `S` defaults/closure/inline; f5 `Option<Struct>`->enum and
  `Option<Enum>`->struct match closures). Limits: method call directly on an
  inline field, `.clone()` on named values outside adapter closures/lets, deeper
  pattern nesting, option fields and `&mut` receivers remain outside. 1252 tests,
  release fixpoint `c2 == c3` 27,829,960 B (c1 27,830,644; **81.9 s**; native
  2,827 ms, guest1 38,288 ms, guest2 40,382 ms), selfhost `whole` 27,824,987 B,
  guest **228/1098/1,444 MiB** (peak 1,444 MiB, reserve 604 MiB), browser big ok
  (Chrome 159, gz 4.11 MB, compiler 26.5 MB), J5 454 / 9,580 ms / 1,444 MiB,
  J1 1319 tests / 24 suites, dashboard 1263 tests (1252/11), audit 240/240
  (653 skipped), dist 27,830,644 B (SHA `1d5d8482…`), gate `--extended` ALL
  GREEN.
- **Option<Struct>/Option<Enum> adapter rest (v3.013):**
  struct/enum lets from Option adapter chains now work without a type annotation:
  `let q = o.clone().unwrap();`, `let q = o.map(|p| P{..}).unwrap();`,
  `let q = o.filter(..).unwrap();`, `let q = o.filter(..).map(|p| Q{..}).unwrap();`,
  `let zq = z.map(|p| p).map(|p| Q{..});`, `let oq = o.clone().map(|p| p);` as
  well as inline field access through the `.field` desugaring
  (`o.map(|p| P{..}).unwrap().x`, `o.clone().unwrap().x`,
  `o.filter(..).map(|p| Q{..}).unwrap().a`). Examples: f1 `282`/`1062`/`-186`
  (n=0/5/-3), f2 `111`/`171`/`85`, f3 `251`/`626`/`80`, f4
  `1111158`/`1111173`/`1111149`, f5 `1500`/`1560`/`1464`. Named value bodies
  in `map`/`and_then` now work: `o.map(|p| p)`, `o.map(|p| p.clone())`,
  cross-type variables (`o.map(|p| qv)` with `Q`), block tails with
  pre-statements (`|p| { let t = ...; p }`), `o.and_then(|p| if ... { Some(p) }
  else { None })`, `Option<Enum>` identity/clone/cross-type as well as
  `Option<Struct>` with String fields (`so.clone().map(|s| s)`, `|s| s.clone()`).
  Implementation: new helper `opt_ad_probe_named_sfx` (72) probes the result type
  of a custom-root adapter chain with rollback (pending/env/slots/locals) and
  `check_let_unnannotated` (4,094 -> 4,156, +62) synthesizes a typed let;
  `try_let_option` (601 unchanged) additionally accepts custom-root adapter
  chains; `opt_named_value_kind_name` (59) determines the named type of
  variables/clones and `option_custom_closure_make` (1,620 -> 1,678, +58)
  materializes the values via `named_value_slots` + `opt_custom_lit_some_res`.
  Regression `opt_adapter_rest_unannot_unwrap_named_rustc_parity` = `282 111 251
  1111158 1500 1062 171 626 1111173 1560 -186 85 80 1111149 1464` (for each
  `n=0/5/-3`; f1 P clone/map/filter/identity/clone-identity/cross-type/block/
  and_then/inline; f2 `Option<E>` identity/match/filter/cross-type +
  `Option<ES>` String payload clone/identity/filter; f3 String-field struct
  unannotated lets/inline; f4 counters/laziness in `filter`/`map`/identity +
  `is_none`; f5 intermediate `Option<Q>` lets/`unwrap_or` defaults/None
  chains/identity). Limits: method call directly on an inline field
  (`so.clone().unwrap().name.len()`), named results of `map_or`/`map_or_else`
  (struct/enum), `.clone()` on named values outside adapter closures/lets,
  deeper pattern nesting, option fields and `&mut` receivers remain outside.
  1251 tests, release fixpoint `c2 == c3` 27,741,804 B (c1 27,742,488; **81.0 s**;
  native 2,824 ms, guest1 37,568 ms, guest2 40,288 ms), selfhost `whole`
  27,736,831 B, guest **228/1095/1,441 MiB** (peak 1,441 MiB, reserve 607 MiB),
  browser big ok (Chrome 159, gz 4.10 MB, compiler 26.5 MB), J5 454 / 8,053 ms /
  1,441 MiB, J1 1318 tests / 24 suites, dashboard 1262 tests (1251/11), audit
  240/240 (652 skipped), dist 27,742,488 B (SHA `8b1e767c…`), gate `--extended`
  ALL GREEN.
- **D4 time rest: Duration::default, SystemTime elapsed/duration_since Result terminals and Result-local ok/err (v3.012):**
  `SystemTime::now().elapsed()` chains now support `.unwrap_or(dur)` (eager:
  the default expression is evaluated), `.unwrap_or_else(|_e| ...)` (lazy: the
  closure body is only typechecked, never executed) and `.expect(msg)`;
  `t.duration_since(x).ok()`/`.err()` and `t.elapsed().ok()`/`.err()` return
  `Option<i64>` (`__opt_i64`) in annotated/unannotated lets (`let o:
  Option<Duration> = ...`) and inline in chains (`...ok().is_some()`,
  `.ok().is_none()`, `.err().is_some()`, `.ok().unwrap_or_default()`,
  `.ok().unwrap_or_else(...)`, `.ok().is_some_and(...)`,
  `.ok().unwrap_or_default().as_secs()`); `@res(i64,i32)` locals from
  `duration_since`, `elapsed` or user `Result` functions support `.ok()`/`.err()`
  for scalar payloads. `Duration::default()` returns `Duration::ZERO`. Examples:
  f1 `2147`/`2197` (n=0/5), f2 `1115`/`1115`, f3 `75510`/`83510`, f4 `385`/`435`,
  f5 `32207`/`37757`. Implementation: `duration_call` (467 -> 469, +2) for
  `Duration::default`; new helper `elapsed_chain_terminal` (352) for the elapsed
  chain terminals; `stime_result_kind` (110) detects `SystemTime`
  `elapsed()`/`duration_since()` results, `stime_result_ok_err_make` (404) and
  `res_local_ok_err_make` (208) materialize the `Option<i64>` temporaries
  (`__opt_i64`), `time_okerr_chain_call` (136) wires inline `ok()`/`err()` chains
  via a synthetic env variable into the existing option terminal logic,
  `okerr_src_temp` (92) collects let detection for `try_let_option` (588 -> 601,
  +13) and `check_let_opt` (3,923 -> 3,954, +31). `infer_chain` 14,709 -> 14,749
  (+40) only through the two hook calls. Regression
  `duration_default_and_time_result_terminals_rustc_parity` = `2147 1115 75510
  385 32207 2197 1115 83510 435 37757` (for each `n=0/5`; f1
  `Duration::default` + `duration_since` ok/err unannotated/annotated + inline
  chains; f2 `elapsed` `unwrap_or` eager counter/`unwrap_or_else` lazy
  counter/`expect`/`unwrap`/`ok`/`err`; f3 `@res` locals ok/err for
  `duration_since`/`elapsed`/user `Result` `g`; f4 inline chains + receiver
  expressions; f5 option methods `map_or_else`/`unwrap_or_default`/
  `unwrap_or_else`/`is_some_and` on ok result). Limits: `.err()` payload as
  `SystemTimeError` (`.duration()` on an option error binding),
  `Result::unwrap_or_default`, `Default::default()` for `Duration` and further
  time APIs remain outside. 1250 tests, release fixpoint `c2 == c3` 27,715,193 B
  (c1 27,715,877; **88.1 s**; native 2,825 ms, guest1 43,035 ms, guest2 42,023
  ms), selfhost `whole` 27,710,220 B, guest **227/1095/1,440 MiB** (peak
  1,440 MiB, reserve 608 MiB), browser big ok (Chrome 159, gz 4.10 MB, compiler
  26.4 MB), J5 454 / 8,047 ms / 1,440 MiB, J1 1317 tests / 24 suites, dashboard
  1261 tests (1250/11), audit 240/240 (651 skipped), dist 27,715,877 B (SHA
  `ede61559…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() find_map with named struct/enum results (v3.011):**
  `Option<Struct>`/`Option<Enum>::iter()` chains now support `find_map` with a
  named `Option<Struct>`/`Option<Enum>` result (incl. String fields/payloads),
  with adapters before it (`filter`, `map`, `filter_map`, `take`, `skip`, `rev`,
  `copied`, `cloned`, `step_by`, `take_while`, `skip_while`), `if`/`match`/block
  closure bodies, `Some(Q{...})`/`Some(E::...)`/`Some(p.clone())`/`Some(mkq(...))`/
  `Some(qv)`/`Some(qv.clone())`, `Option` variable branches, `None` root, type
  changes P→Q via `map`/`filter_map` as well as inline consumption via lets,
  `if let Some` (statement/tail), `.unwrap()`, `.map_or()` and `Option<Q>`
  function tails. Examples: f1 `100`/`5377`/`100`/`11857` (n=0/5/-7/25), f2
  `21`/`205`/`-49`/`785`, f3 `122`/`518`/`145`/`1756`, f4 `167`/`202`/`146`/`262`,
  f5 `349`/`1920`/`276`/`5153`. Implementation: new helper
  `opt_named_find_map_target_id` (72) determines the `Option<Named>` closure
  target via `opt_named_infer_stage_type("filter_map", ...)`;
  `opt_iter_named_term_typename` (150 -> 153, +3) accepts `find_map` with 1
  closure as terminal and returns the target type after the adapters. New helper
  `opt_iter_named_find_map_block` (357) binds the item parameter, prepares block
  bodies, materializes the closure via `opt_named_option_materialize`
  (if/block/match/Some literals/variable branches/None), allocates result
  tag/slots (initially None) and runs the closure guarded at `tag_slot == 1`
  (lazy, only when the item survives all adapters). `opt_iter_named_term_temp`
  (1,107 -> 1,164, +57) evaluates the `find_map` terminal after the adapters.
  `opt_named_var_kind_name` (26) + `opt_named_map_body_matches` (231 -> 240, +9)
  recognize named value variables/clones in `Some(...)` (e.g. `Some(qv)`,
  `Some(qv.clone())`); `check_tail_fntail` (519 -> 579, +60) allows named terminal
  chains directly as an `Option<Named>` function tail. Regression
  `option_iter_named_find_map_rustc_parity` = `100 21 122 167 349 5377 205 518
  202 1920 100 -49 145 146 276 11857 785 1756 262 5153` (for each
  `n=0/5/-7/25`; f1 P with `if`/block/`map`/`filter_map`/`take`/`skip`/`rev`/
  `copied`/`step_by`/`take_while`/`skip_while`, `Some(Q)`/`p.clone()`/`mkq`/
  `Some(qv)`, None root, P→Q and Q→P; f2 enum E→Q/P→E/E→E with `match` and
  `filter`; f3 String-field struct S→SQ, `cloned`, `Option<SQ>` variable branches,
  enum String payload ES; f4 counter/laziness in `filter`/`find_map`/`take(0)`/
  `skip(1)`; f5 enum String payload root, `map` adapter, inline `if let`,
  `unwrap`, `map_or`, tail `if let`, `Option<Q>` return `tail_find`). Limits:
  `find_map` with pure String result on named chains, `Vec` element `find_map`
  with named result, named results of `map_or`/`map_or_else` (struct/enum),
  deeper pattern nesting, option fields and `&mut` receivers remain outside. 1249
  tests, release fixpoint `c2 == c3` 27,630,553 B (c1 27,631,237; **89.3 s**;
  native 2,835 ms, guest1 37,823 ms, guest2 48,267 ms), selfhost `whole`
  27,625,580 B, guest **227/1092/1,436 MiB** (peak 1,436 MiB, reserve 612 MiB),
  browser big ok (Chrome 159, gz 4.09 MB, compiler 26.4 MB), J5 454 / 8,379 ms /
  1,436 MiB, J1 1316 tests / 24 suites, dashboard 1260 tests (1249/11), audit
  240/240 (650 skipped), dist 27,631,237 B (SHA `f1c65a87…`), gate `--extended`
  ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() terminals consumed inline with map_or/map_or_else (v3.010):**
  named option chains from `find`/`next`/`last`/`min`/`max` (including adapters
  and `.copied()`/`.cloned()`) now accept `map_or(eager_default, |p| ...)` and
  `map_or_else(|| lazy_default, |p| ...)` directly with scalar
  (`i32`/`i64`/`f32`/`f64`/`bool`) or `String` results, block bodies,
  captures/counters, `Option<Struct>`/`Option<Enum>` payloads incl. `match`,
  `None` roots as well as `if` condition, function tail/return, `format!`
  argument, String comparison/assignment and `Option<Enum>` String payloads.
  Examples: f1 `2020`/`165210`/`2020`/`601010` (n=0/5/-7/25), f2
  `-340`/`1610`/`-1180`/`7410`, f3 `1380`/`1880`/`1460`/`3010`, f4
  `12190`/`13540`/`11280`/`16340`, f5 `24`/`24`/`34`/`34`. Implementation:
  `opt_named_iter_term_consume` (103 -> 163, +60) materializes the named chain
  via `opt_iter_named_term_env` and forwards `map_or`/`map_or_else` as a
  synthetic `MethodCall` on the named option temp variable to the existing
  `option_custom_map_or_make` path (scalar results, eager default for `map_or`,
  lazy default/closure for `map_or_else`, block bodies, captures). For String
  results `opt_str_map_or_src_ok` (33 -> 36, +3) also recognizes named chains,
  `opt_str_map_or_slots` (962 -> 998, +36) materializes the chain via
  `opt_iter_named_term_env` and calls the same custom option path,
  `str_assign_uses_slots` (109 -> 134, +25) recognizes `Chain`
  `map_or`/`map_or_else` for String assignments. Regression
  `option_iter_named_term_map_or_rustc_parity` = `2020 -340 1380 12190 24 165210
  1610 1880 13540 24 2020 -1180 1460 11280 34 601010 7410 3010 16340 34` (for
  each `n=0/5/-7/25`; f1 P scalar i32/i64/bool/f64, eager/lazy, `if` condition,
  `max`/`min` copied, `filter`/`find`, tail; f2 enum `find`/`map`/`filter`+`match`
  in `map_or`/`map_or_else`; f3 String-field struct `map_or`/`map_or_else`,
  `format!` argument, String comparison, counter, String tail; f4
  counter/laziness in `filter`/`find`/`map_or`/`map_or_else`/`next`; f5 enum
  String payload in `find`+`cloned`+`map_or`/`map_or_else` with `match`). Limits:
  named results of `map_or`/`map_or_else` (struct/enum) as well as named
  `find_map`, deeper pattern nesting, option fields and `&mut` receivers remain
  outside. 1248 tests, release fixpoint `c2 == c3` 27,591,874 B (c1 27,592,558;
  **84.6 s**; native 2,757 ms, guest1 41,151 ms, guest2 40,260 ms), selfhost
  `whole` 27,586,901 B, guest **227/1091/1,435 MiB** (peak 1,435 MiB, reserve
  613 MiB), browser big ok (Chrome 159, gz 4.09 MB, compiler 26.3 MB), J5 454 /
  8,194 ms / 1,435 MiB, J1 1315 tests / 24 suites, dashboard 1259 tests
  (1248/11), audit 240/240 (649 skipped), dist 27,592,558 B (SHA `54930fef…`),
  gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() terminals as tail-value if-let expressions (v3.009):**
  `if let Some(p) = o.iter().find(..) { ... } else { ... }` now works directly
  as a function tail (without `return`/assignment), including `else if let
  Some(q) = ...` chains, block bodies with local statements, String-field
  structs with `.cloned()`, enum payloads with `match`, `None` roots/wildcard
  bindings and counters/laziness. Examples: f1 `-7`/`13`/`-7`/`53`
  (n=0/5/-7/25), f2 `65`/`17`/`51`/`37`, f3 `1919`/`1979`/`1919`/`9079`, f4
  `-189`/`1081`/`-189`/`3081`. `Parser::parse_if_let` (2,196 -> 2,519, +323)
  translates in the `other` branch for tail-value branches (`do_translate`) the
  `if let Some(...) = <named chain>` into `Stmt::Tail { Expr::Block { body:
  [Stmt::Let tmp = <chain>, Stmt::Tail(Expr::MatchE tmp ...)] } }` via the
  existing `mk_match_arm`/`mk_match_e`/`opt_expr` helpers. The chain is
  therefore materialized as a normal named option let and consumed by the
  existing `MatchE` path; typecheck logic is unchanged. Regression
  `option_iter_named_term_tail_iflet_rustc_parity` = `-7 65 1919 -189 13 17 1979
  1081 -7 51 1919 -189 53 37 9079 3081` (for each `n=0/5/-7/25`; f1 tail `if
  let Some` with `else if let` chain on None root; f2 `filter`+`next(copied)`
  and `map`+`find`; f3 String-field struct `cloned`, enum `find` copied with
  `match`, None path with wildcard binding; f4 counter/laziness in
  `filter`/`find` and tail branch). Limits: named `map_or`/`map_or_else`, named
  `find_map`, deeper pattern nesting, option fields and `&mut` receivers remain
  outside. 1247 tests, release fixpoint `c2 == c3` 27,580,632 B (c1 27,581,316;
  **76.4 s**; native 2,787 ms, guest1 36,270 ms, guest2 36,911 ms), selfhost
  `whole` 27,575,659 B, guest **227/1090/1,434 MiB** (peak 1,434 MiB, reserve
  614 MiB), browser big ok (Chrome 159, gz 4.09 MB, compiler 26.3 MB), J5 454 /
  7,784 ms / 1,434 MiB, J1 1314 tests / 24 suites, dashboard 1258 tests
  (1247/11), audit 240/240 (648 skipped), dist 27,581,316 B (SHA `42216319…`),
  gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() terminals consumed inline (if-let, unwrap/expect/unwrap_or[_else], bool predicates) (v3.008):**
  named option chains from `find`/`next`/`last`/`min`/`max` (including adapters
  and `.copied()`/`.cloned()`) now work directly in `if let Some(p) = ...`
  (statements, `return` branches, assignments), in `let p =
  ...unwrap()/expect(...)/unwrap_or(...)/unwrap_or_else(...)` (annotated and
  unannotated, incl. String/enum payloads, `.unwrap().x`) and in
  `is_some`/`is_none`/`is_some_and`/`is_none_or` (also on `None`/`min`/`max`
  chains) with correct laziness/counter semantics. Examples: f1
  `1078`/`1450`/`679`/`2690` (n=0/5/-7/25), f2 `283`/`383`/`283`/`383`, f3
  `1272`/`2843`/`-226`/`10554`, f4 `90`/`166`/`83`/`186`. New helper
  `opt_iter_named_term_env` (110) materializes named option chains via
  `opt_iter_named_term_temp` into fresh contiguous `__opt_<T>` slots and defines
  a synthetic env variable. `opt_chain_term_prep` (259, +15) uses this for
  `unwrap`/`expect`/`unwrap_or`/`unwrap_or_default`/`unwrap_or_else` chains;
  `opt_unwrap_else_struct_vals`/`_enum_vals` (each 220, +3) isolate outer pending
  statements from closure-body preparation. New helper
  `opt_named_iter_term_consume` (103) handles `is_some`/`is_none` and
  `is_some_and`/`is_none_or` via `opt_pred_slots` on named chains and is hooked
  into `opt_ad_terminal_chain` (225, +4) so `infer_chain` stays unchanged.
  `check_let_unnannotated` (4,094, +81) recognizes chain
  `unwrap`/`expect`/`unwrap_or[_default|_else]` on named chains and synthesizes a
  typed let; `check_stmt_iflet_optlit` (641, +270) translates `if let Some(p) =
  <named chain>` into a synthetic named option let plus match. Regression
  `option_iter_named_term_inline_rustc_parity` = `1078 283 1272 90 1450 383 2843
  166 679 283 -226 83 2690 383 10554 186` (for each `n=0/5/-7/25`; f1 `if let
  Some` with `return`/assignment, copied `next`, `unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_else`, direct `.unwrap().x`, lazy counter; f2
  `is_some`/`is_none`/`is_some_and`/`is_none_or` also on None/`min`; f3
  String-field struct `cloned` `unwrap`/`unwrap_or_else`, enum `find` copied
  `if let`, map+find `unwrap_or`/lazy; f4 counter/laziness in `if let`/filter/
  find/`is_some_and`/`is_none_or`/`unwrap_or_else`). Limits: pure tail-value `if
  let` expressions (`if let Some(p) = <named chain> { expr } else { expr }`
  directly as function tail without `return`/assignment) remain outside; named
  `map_or`/`map_or_else`, named `find_map`, deeper pattern nesting, option fields
  and `&mut` receivers remain outside. 1246 tests, release fixpoint `c2 == c3`
  27,576,095 B (c1 27,576,779; **81.4 s**; native 2,785 ms, guest1 41,018 ms,
  guest2 37,267 ms), selfhost `whole` 27,571,122 B, guest **226/1090/1,434 MiB**
  (peak 1,434 MiB, reserve 614 MiB), browser big ok (Chrome 159, gz 4.08 MB,
  compiler 26.3 MB), J5 454 / 7,943 ms / 1,434 MiB, J1 1313 tests / 24 suites,
  dashboard 1257 tests (1246/11), audit 240/240 (647 skipped), dist 27,576,779 B
  (SHA `46879345…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() terminals and adapters without scalar conversion (v3.007):**
  `find`, `next`, `last`, `min`, `max` and adapters before them (`filter`, `map`,
  `filter_map`, `take`, `skip`, `rev`, `copied`, `cloned`, `step_by`,
  `take_while`, `skip_while`) now work on `Option<Struct>`/`Option<Enum>` roots
  without scalar conversion and return `Option<Named>`, annotated and
  unannotated; also `.copied()`/`.cloned()` wrappers after the terminal, `find`
  with enum `match`, `Option<Q>` variables in `filter_map`, P→Q/P→E/P→S
  mappings, laziness/counters, None root and `take(0)`/`skip` ordering are
  covered. Examples: f1 `2887`/`26541`/`-7256`/`92101`/`501851`
  (n=0/5/-7/25/150), f2 `248`/`1183`/`129`/`4323`/`23948`, f3
  `512`/`945`/`270`/`2252`/`10384`, f4 `111296`/`111331`/`111296`/`111371`/`111620`.
  New helper `opt_iter_named_term_typename` (150) recognizes `find`/`next`/
  `last`/`min`/`max` chains on `Option<Struct>`/`Option<Enum>` including
  adapters, `.copied()`/`.cloned()` wrappers and the parser collapse form
  `.first()`/`.last()`; `opt_iter_named_term_temp` (1,107) materializes
  tag/payload temp slots, evaluates `take`/`skip`/`step_by` arguments eagerly
  (`step_by(0)` traps), copies the root payload guarded at tag==1, runs the
  stages with `opt_iter_named_map_guard` and the existing named blocks
  `opt_iter_named_map_block`/`opt_iter_named_filter_map_block` (target type via
  `opt_named_stage_target_id`/`opt_named_target_meta`) and wraps the `find`
  terminal closure lazily under tag==1. Hook in `check_let_opt` (3,923, +39)
  copies tag/payload into annotated named option lets, `check_let_unnannotated`
  (4,013, +55) recognizes the chain types and synthesizes named option lets.
  Regression `option_iter_named_term_rustc_parity` = `2887 248 512 111296 26541
  1183 945 111331 -7256 129 270 111296 92101 4323 2252 111371 501851 23948 10384
  111620` (for each `n=0/5/-7/25/150`; f1 P→Q `map`/block/call,
  `filter`/`find`/`filter_map` `Option<Q>` variables, `min`/`max` copied, `find`
  copied; f2 enum `find`/`filter`+`find`+`map` match/P→E `map`/`filter_map`/
  `Option<E>` variables, None root; f3 String-field struct
  `find`/`filter`/`next`/`last`/`map`/`filter_map`/`take_while`/`skip_while`/
  `rev`/`step_by`/`cloned`, `take(0)`; f4 counter/laziness `filter`+`find`, None,
  `map`+`take(0)` both orders, `map`+`skip`/`skip`+`map`, `filter_map` branch
  counter, `take_while`/`skip_while`). Limits: direct inline consumption of the
  chain (`o.iter().find(..).unwrap().x` or `if let Some(p) = o.iter().find(..)`)
  remains outside (bind to a named option local first); `min`/`max` on named
  elements require `Ord` derives in the rustc oracle (no trait check in the
  subset); named `filter_map` closure targets must be named types; named
  `find_map` results, `inner`/deeper pattern nesting, option fields and `&mut`
  receivers remain outside. 1245 tests, release fixpoint `c2 == c3` 27,533,364 B
  (c1 27,534,048; **72.7 s**; native 2,839 ms, guest1 35,279 ms, guest2
  34,310 ms), selfhost `whole` 27,528,391 B, guest **226/1089/1,432 MiB** (peak
  1,432 MiB, reserve 616 MiB), browser big ok (Chrome 159, gz 4.08 MB, compiler
  26.3 MB), J5 454 / 7,351 ms / 1,432 MiB, J1 1312 tests / 24 suites, dashboard
  1256 tests (1245/11), audit 240/240 (646 skipped), dist 27,534,048 B (SHA
  `f53f9945…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with bindings in inner nested match patterns in map/filter_map (v3.006):**
  inner bindings in nested enum patterns now work in `map`/`filter_map` match
  bodies: `Out::W(In::Y(x))`, `Out::W(In::S { v, w })`, `(..)`/`{ .. }`
  (payload ignored), guards on inner bindings (`Out::W(In::Y(x)) if *x > 2`),
  combination with `@` binding (`n0 @ Out::W(In::Y(x))`), `filter_map` with
  `Some`/`None`/`Option<Out>` variables, `filter`+`map`, `take(0)` and
  counter/laziness. Examples: f1 `127`/`151`/`171`/`191`/`95` (n=0/3/5/7/-2), f2
  `32`/`61`/`77`/`93`/`0`, f3 `96`/`126`/`142`/`158`/`96`. Parser
  `parse_match_alt` (108, +12) now accepts `parse_binds()` after the inner
  variant name in the nested branch, so `Outer::W(In::Y(x))`,
  `Outer::W(In::S { v, w })` and `(..)`/`{ .. }` (empty binding, payload
  ignored) are parsed; the typecheck logic prepared in v3.005 binds inner
  payloads via `str_match_binds_define(base + inner_off, pei, iivv,
  &arm.binds, ...)` and unbinds them after guard/arm. `Parser::parse_match_alt`
  is the only changed frame (96 -> 108); FnCx hot frames unchanged.
  Regression `option_iter_named_vec_collect_inner_bind_rustc_parity` = `127 32
  96 151 61 126 171 77 142 191 93 158 95 0 96` (for each `n=0/3/5/7/-2`; f1
  `map` inner `In::Y(x)`/`In::S{v,w}`/`(..)`/`{..}`, `@` binding + guard on
  inner binding, `filter_map` with inner bindings/guards; f2 `filter_map`
  `Option<Out>` variables `q`/`z` in inner arms, `filter`+`map` with inner
  binding; f3 counter/laziness with inner bindings). Limits: inner bindings are
  supported in named `map`/`filter_map` match bodies; nesting deeper than one
  inner enum level remains outside; target type detection as before; wildcard
  `_` binds nothing; `filter_map` closure bodies with `match` on the element
  (`Option<Named>`) remain outside; option fields and `&mut` receivers remain
  outside. 1244 tests, release fixpoint `c2 == c3` 27,460,056 B (c1 27,460,740;
  **99.1 s**; native 3,589 ms, guest1 47,959 ms, guest2 47,093 ms), selfhost
  `whole` 27,455,083 B, guest **226/1086/1,428 MiB** (peak 1,428 MiB, reserve
  620 MiB), browser big ok (Chrome 159, gz 4.07 MB, compiler 26.2 MB), J5 454 /
  9,241 ms / 1,428 MiB, J1 1311 tests / 24 suites, dashboard 1255 tests
  (1244/11), audit 240/240 (645 skipped), dist 27,460,740 B (SHA `e4d85779…`),
  gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with inner nested match patterns (with guards/@-bindings) in map/filter_map (v3.005):**
  nested enum patterns like `Outer::W(In::X)` now work in `map`/`filter_map`
  match bodies, also with guards on other arms, `@` bindings on inner variants,
  `filter_map` with `Some`/`None`/`Option<Out>` variables, `filter`+`map`,
  `rev`, `take(0)` and counter/laziness. Examples: f1
  `61`/`81`/`81`/`81`/`41` (n=0/3/5/7/-2), f2 `104`/`190`/`194`/`198`/`100`, f3
  `124`/`120`/`120`/`120`/`112`. `opt_match_named_value_slots` (1,220, +31) and
  `opt_named_match_temp` (1,255, -68) now accept nested enum patterns; per inner
  arm `enum_inner_pei_ivv` (exactly one enum payload, inner variant),
  `pbase[vidx]` for the inner tag slot and `str_match_binds_define(base +
  inner_off, pei, ivv, ...)` for inner bindings are used; the tag if chain
  additionally checks `FieldGet(base + inner_off) == inner_tag` (AND with the
  outer tag), `@` bindings still copy the whole outer enum and can be used in
  guards/arms. The syntactic matchers `opt_named_marm_value_matches_map`/`_opt`
  (each 40 unchanged) and therefore unannotated named lets accept inner
  patterns via the `@` binding alias or directly. Regression
  `option_iter_named_vec_collect_inner_match_rustc_parity` = `61 104 124 81 190
  120 81 194 120 81 198 120 41 100 112` (for each `n=0/3/5/7/-2`; f1 `map` inner
  `Out::W(In::X/Y/Z)`, `@` bindings, `filter_map` inner+guards, None root; f2
  `filter_map` inner with `Option<Out>` variables `q`/`z`, `filter`+`map`,
  `map`+`filter`, `rev`, `take(0)`; f3 counter/laziness in
  `filter`+`map`/`filter_map`/`take(0)`/None). Limits: nested patterns with
  inner bindings inside the pattern remain outside (the parser currently allows
  `Outer::W(Inner::V)` without inner bindings; inner unit variants tested);
  every `map`/`filter_map` stage must produce a syntactically recognizable named
  struct/enum target type; the final stage type must match the collect target
  type; wildcard `_` binds nothing; `filter_map` closure bodies with `match` on
  the element (`Option<Named>`) remain outside; option fields and `&mut`
  receivers remain outside. 1243 tests, release fixpoint `c2 == c3` 27,458,914 B
  (c1 27,459,598; **91.7 s**; native 3,639 ms, guest1 44,056 ms, guest2
  43,742 ms), selfhost `whole` 27,453,941 B, guest **226/1086/1,428 MiB** (peak
  1,428 MiB, reserve 620 MiB), browser big ok (Chrome 159, gz 4.07 MB, compiler
  26.2 MB), J5 454 / 9,322 ms / 1,428 MiB, J1 1310 tests / 24 suites, dashboard
  1254 tests (1243/11), audit 240/240 (644 skipped), dist 27,459,598 B (SHA
  `9cf9aa18…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with multi-stage P→Q→R element-type mapping via map/filter_map (v3.004):**
  multi-stage chains with different named types P→Q→R (also Q→R→Q→R, `filter`
  between `map`s, `filter_map` stages, `Option<Q>` variables, String fields,
  annotated and unannotated) now work as `Vec<R>`. Examples: f1
  `3420`/`6950`/`683`/`17950` (n=0/5/-7/25), f2 `84`/`1674`/`85`/`6078`, f3
  `331`/`548`/`331`/`948`. New helper `opt_named_stage_target_id` (70)
  determines the output type per `map`/`filter_map` stage via
  `opt_named_infer_stage_type` and `named_id`. `opt_iter_named_collect_push`
  (1,068, +38) carries `cur_named` through the stages, uses the per-stage target
  ID for `opt_iter_named_map_block`/`opt_iter_named_filter_map_block` and
  switches `cur_base`/`cur_slots` plus `cur_kind`/`cur_ty`/`cur_hint` via
  `opt_named_target_meta` to the stage target type; finally it verifies that the
  final `cur_named` matches the annotated/derived collect target type
  (otherwise German message `collect-zieltyp 'R' passt nicht zu 'Q'`).
  `opt_iter_named_collect_typename` (157 unchanged) already tracked types
  through stages since v3.003. Regression
  `option_iter_named_vec_collect_multi_type_map_rustc_parity` = `3420 84 331
  6950 1674 548 683 85 331 17950 6078 948` (for each `n=0/5/-7/25`; f1
  P→Q→R `map` chains, `mkq` call, `filter`, `filter_map`, `Option<Q>` variable,
  Q→R→Q→R three `map`s; f2 P→S→U String fields with `clone`; f3 counter/laziness
  `filter`+`map`+`map`, `filter_map` branch, `take(0)`, None roots). Limits:
  every `map`/`filter_map` stage must produce a syntactically recognizable named
  struct/enum target type; the final stage type must match the collect target
  type (`collect-zieltyp 'R' passt nicht zu 'Q'` otherwise); `inner` patterns
  in named `map`/`filter_map` match bodies remain outside; wildcard `_` binds
  nothing; `filter_map` closure bodies with `match` on the element
  (`Option<Named>`) remain outside; option fields and `&mut` receivers remain
  outside. 1242 tests, release fixpoint `c2 == c3` 27,458,433 B (c1 27,459,117;
  **94.9 s**; native 3,627 ms, guest1 46,234 ms, guest2 44,706 ms), selfhost
  `whole` 27,453,460 B, guest **226/1086/1,428 MiB** (peak 1,428 MiB, reserve
  620 MiB), browser big ok (Chrome 159, gz 4.07 MB, compiler 26.2 MB), J5 454 /
  9,261 ms / 1,428 MiB, J1 1309 tests / 24 suites, dashboard 1253 tests
  (1242/11), audit 240/240 (643 skipped), dist 27,459,117 B (SHA `207c756a…`),
  gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with P→Q element-type mapping via map/filter_map (v3.003):**
  P→Q mapping now works as `Vec<Q>` for struct→struct, struct→enum,
  enum→struct and enum→enum (`map` literal/block/call, `filter` before/after
  `map`, `filter_map` Some/None/if, `Option<Q>` variables `q`/`z` in
  `filter_map`, `map`+`map` Q→Q, String fields, annotated and unannotated).
  Examples: f1 `22832`/`77801`/`-24197`/`262481` (n=0/5/-7/25), f2
  `129`/`571`/`-52`/`2191`, f3 `391`/`2920`/`-845`/`11161`, f4
  `222`/`2988`/`222`/`10988`. `opt_iter_named_collect_push` (1,030, +5) now
  accepts a target type differing from the option root when the chain contains
  `map`/`filter_map` stages; after each `map`/`filter_map` stage
  `cur_base`/`cur_slots` and `cur_kind`/`cur_ty`/`cur_hint` are switched to
  target type Q via the new helper `opt_named_target_meta` (22), so following
  `filter`/`map`/`filter_map` closures see Q fields and enum hints and the
  final `VecPushComp` uses target slots/offsets. `opt_iter_named_collect_typename`
  (157, +8) carries the current named type through stages for unannotated lets
  (instead of a fixed root suffix); new helper `opt_named_infer_stage_type` (48)
  derives the `map`/`filter_map` output type (current type first for
  identity/clone/var, otherwise scan over struct/enum names with
  `opt_named_map_body_matches`/`opt_named_option_expr_matches`: literals, calls,
  blocks, match arms, option variables/clone aliases). Regression
  `option_iter_named_vec_collect_type_map_rustc_parity` = `22832 129 391 222
  77801 571 2920 2988 -24197 -52 -845 222 262481 2191 11161 10988` (for each
  `n=0/5/-7/25`; f1 P→Q `map` annotated/unannotated/block/call/`filter`+`map`/
  `map`+`filter`/`filter_map`/`Option<Q>` variables/`map`+`map`; f2 P→E `map`/
  `mke`/`filter_map`/`filter`+`map`/`Option<E>` variables; f3 P→S String field
  `map`/`filter`/`filter_map`/`Option<S>` clone/`map`+`map`; f4 counter/laziness
  `filter`+`map`, `filter_map` if/else, `map` `take(0)`, None root,
  `Option<Q>` branch). Limits: all `map`/`filter_map` stages of one collect
  chain produce target type Q (multi-step P→Q→R with differing intermediate/
  final types outside); P→Q mapping only between named struct/enum elements;
  `inner` patterns in named `map`/`filter_map` match bodies remain outside;
  wildcard `_` binds nothing; `filter_map` closure bodies with `match` on the
  element (`Option<Named>`) remain outside; option fields and `&mut` receivers
  remain outside. 1241 tests, release fixpoint `c2 == c3` 27,449,920 B (c1
  27,450,604; **75.1 s**; native 2,769 ms, guest1 34,551 ms, guest2 37,535 ms),
  selfhost `whole` 27,444,947 B, guest **225/1085/1,427 MiB** (peak 1,427 MiB,
  reserve 621 MiB), browser big ok (Chrome 159, gz 4.07 MB, compiler 26.2 MB),
  J5 454 / 9,653 ms / 1,427 MiB, J1 1308 tests / 24 suites, dashboard 1252 tests
  (1241/11), audit 240/240 (642 skipped), dist 27,450,604 B (SHA `2695bade…`),
  gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with Option-variable branches and clone aliases in filter_map (v3.002):**
  `Option<Named>` variables now work in `if` branches (also nested/block/match
  arm), as direct closure body (`o.iter().filter_map(|p| q)`) and as clone
  aliases (`q.clone()`, `z.clone()`), for `Option<Struct>` and `Option<Enum>`
  including String fields and unannotated lets. Examples: f1
  `750`/`4050`/`-765`/`14850` (n=0/5/-7/25), f2
  `84`/`315`/`-210`/`1215`, f3 `192`/`1240`/`-627`/`5260`, f4
  `130`/`262`/`130`/`462`. New helper `opt_named_var_name` (59) recognizes
  direct option variables and `.clone()`/`.to_owned()` method-call/chain
  aliases on `Option<Named>`. `opt_named_option_materialize` (400, +70) accepts
  `Option<Struct>`/`Option<Enum>` variables, checks the `__opt_<name>` enum
  suffix against the target ID, allocates tag/payload temp slots and copies tag
  slot and payload slots (base+1..) into fresh slots.
  `opt_named_option_expr_matches` (287, +21) recognizes option variables/clone
  aliases for synthetic type selection. Laziness/counters stay correct via the
  existing map guard and pending collection (None root, `take(0)`, filtered
  elements); `Option<scalar>` and `Option<String>` paths remain unchanged.
  Regression `option_iter_named_vec_filter_map_option_var_rustc_parity` = `750
  84 192 130 4050 315 1240 262 -765 -210 -627 130 14850 1215 5260 462` (for
  each `n=0/5/-7/25`; f1 Struct option variables `q`/`z` in
  Some/None/reversed/nested branches + direct `q` + unannotated; f2 Enum option
  `q`/`z` with match-scalar condition + direct `q` variable; f3 Struct with
  String field and `q.clone()`/`z.clone()` aliases directly/branched/unannotated;
  f4 counter/laziness in `filter`+`filter_map`, `z` branches, direct `q` with
  `take(0)` and None root). Limits: option-variable branches only for
  `Option<Struct>`/`Option<Enum>` with an element type matching the option root
  (foreign named types like `Option<Q>` in an `Option<P>` chain outside); clone
  aliases only direct `.clone()`/`.to_owned()` wrappers; `inner` patterns in
  named `map`/`filter_map` match bodies remain outside; wildcard `_` binds
  nothing; `map`/`filter_map` only with the same element type (mapping `P` → `Q`
  outside); option fields and `&mut` receivers remain outside. 1240 tests,
  release fixpoint `c2 == c3` 27,442,648 B (c1 27,443,332; **71.3 s**; native
  2,736 ms, guest1 33,631 ms, guest2 34,593 ms), selfhost `whole` 27,437,675 B,
  guest **225/1085/1,427 MiB** (peak 1,427 MiB, reserve 621 MiB), browser big ok
  (Chrome 159, gz 4.07 MB, compiler 26.2 MB), J5 454 / 7,192 ms / 1,427 MiB, J1
  1307 tests / 24 suites, dashboard 1251 tests (1240/11), audit 240/240 (641
  skipped), dist 27,443,332 B (SHA `400a593f…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with guards and @-bindings in match bodies of map and filter_map (v3.001):**
  `o.iter().map(|e| match e { E::B(x) if *x > 2 => .., E::B(x) => .., _ => .. })`
  and `filter_map(|e| match e { E::C { v } if *v > 2 => Some(..), _ => None })`
  now work including `n @ E::C { v } if .. => *n` arms, guard fallthrough in
  order, guard side effects via `&mut` counters/`bump`, `take(0)` lookahead and
  None laziness. Examples: f1 `785`/`735`/`769`/`803`/`751` (n=0/3/5/7/-2), f2
  `1353`/`1406`/`1440`/`1479`/`1353`, f3 `0`/`324`/`430`/`536`/`0`, f4
  `312`/`309`/`325`/`181`/`312`. `opt_match_named_value_slots` (1,189, +514)
  and `opt_named_match_temp` (1,323, +511) now accept match arms with guards
  and `@`-bindings and build guard fallthrough into the tag if chain: per arm
  `@`-bindings copy all enum slots into temp slots and are bound via
  `env_define_elem_param` (enum hint for comparisons/deref), guards are inferred
  as bool after `str_match_binds_define`; `gpre` carries binding/guard pending
  statements and runs only in the matching tag branch; a failing guard falls
  through via an inner if with `else = outer_else` to the next arms (incl.
  wildcard) instead of trapping, an unguarded arm with a hit ends the chain, a
  guard on the last/wildcard arm traps on false like rustc. For `map` arm values
  go through `named_value_slots` into shared result slots, for `filter_map`
  through `opt_named_option_materialize` (Some/None/If/Block).
  `opt_named_marm_value_matches_map` and `opt_named_marm_value_matches_opt`
  (each 40, -54; shared helper `opt_marm_value_owned` 55) accept
  guards/`@`-bindings (and check arm values with the `@` binding name as alias)
  for unannotated named lets. Regression
  `option_iter_named_vec_collect_guard_at_bind_rustc_parity` = `785 1353 0 312
  735 1406 324 309 769 1440 430 325 803 1479 536 181 751 1353 0 312` (for each
  `n=0/3/5/7/-2`; f1 map guards B/C + `@` bindings + wildcard default; f2
  filter_map guards multi-step/Some/None + `@` bindings + `E::A`; f3 chains
  `filter`+map-guard, map-guard+`filter`, `filter_map`+map-guard, `rev`,
  `take(0)`; f4 guard order/side effects via `bump`, None root, `take(0)`
  lookahead). Limits: guards only as bool expressions over pattern/`@` bindings
  (side effects run only in the matching tag branch; a failing last/wildcard
  guard traps); `inner` patterns in named `map`/`filter_map` match bodies remain
  outside; wildcard `_` still binds nothing; `map`/`filter_map` only with the
  same element type as the option root (mapping `P` → `Q` outside);
  `filter_map` option variable branches outside; option fields and `&mut`
  receivers remain outside. 1239 tests, release fixpoint `c2 == c3` 27,432,807 B
  (c1 27,433,491; **71.2 s**; native 2,804 ms, guest1 32,793 ms, guest2
  35,316 ms), selfhost `whole` 27,427,834 B, guest **225/1085/1,427 MiB** (peak
  1,427 MiB, reserve 621 MiB), browser big ok (Chrome 159, gz 4.07 MB, compiler
  26.2 MB), J5 454 / 7,849 ms / 1,427 MiB, J1 1306 tests / 24 suites, dashboard
  1250 tests (1239/11), audit 240/240 (640 skipped), dist 27,433,491 B (SHA
  `f1f76eed…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Enum>::iter() with match bodies in map and filter_map (v3.000):**
  annotated and unannotated `o.iter().map(|e| match e { E::A => E::B(..), E::B(x) => E::B(*x + 1), E::C { v } => E::C { v: *v * 2 }, _ => .. })`
  as `Vec<E>` including block arms with local `let`s and wildcard now work;
  likewise `filter_map(|e| match e { E::A => None, E::B(x) => if .. { Some(E::B(..)) } else { None }, E::C { v } => Some(E::C { v: .. }), _ => Some(..) })`
  as `Vec<E>` with Some/None/If/Block/counters/wildcard as well as chains
  `filter`+`map`-match, `map`-match+`filter`, `filter_map`-match+`map`,
  `filter_map`-match+`filter`, `rev`, `take(0)` and `cloned`. Examples: f1
  `1909`/`2184`/`1524`/`3284` (n=0/5/-7/25), f2
  `1366`/`1936`/`820`/`3916`, f3 `443`/`1073`/`-253`/`3593`, f4
  `1220`/`1272`/`1206`/`1432`. `named_value_slots` (1,457, +15) forwards
  `Expr::MatchE` to the new helper `opt_match_named_value_slots` (675); it
  checks arms/wildcard (guards/`at_bind`/`inner` rejected), defines arm
  bindings via `str_match_binds_define`, runs arm pre-statements via
  `check_stmt`, evaluates each arm value via `named_value_slots` against the
  target ID and writes it into shared result temp slots (struct/enum literals,
  calls, var/clone, block tails); arms are emitted in reverse as a tag if chain
  (wildcard as else, last arm without else) and `fieldgets_of_slots` is
  returned. For `filter_map`, `opt_named_option_materialize` (330, +13) is
  extended with `MatchE` → new helper `opt_named_match_temp` (812): per arm
  `opt_named_option_materialize` (Some/None/If/Block/Wildcard) with shared
  result tag/payload slots, arms in reverse as tag if chain, init zero and
  counter/laziness-faithful execution only in the taken arm under the existing
  `opt_iter_named_map_guard` guard. Validations `opt_named_option_expr_matches`
  (266, +120) and `opt_named_map_body_matches` (231, +120) accept `MatchE` via
  the new helpers `opt_named_marm_value_matches_opt` (94) and
  `opt_named_marm_value_matches_map` (94), so unannotated lets also take the
  named path. Regression `option_iter_named_vec_collect_match_rustc_parity` =
  `1909 1366 443 1220 2184 1936 1073 1272 1524 820 -253 1206 3284 3916 3593
  1432` (for each `n=0/5/-7/25`; f1 map-match annotated/unannotated A/B/C
  literals, None root, wildcard, block arm; f2 filter_map-match
  annotated/unannotated Some/None/If, None root, wildcard, block arm; f3 chains
  `filter`+map-match, map-match+`filter`, filter_map-match+`map`,
  filter_map-match+`filter`, `rev`, `take(0)`, `cloned`; f4 counter/laziness in
  map-/filter_map-match arms, `take(0)` lookahead, None root). Limits: `match`
  bodies in named `map`/`filter_map` only without guards, without `at_bind` and
  without nested `inner` patterns; wildcard bindings are not bound;
  `map`/`filter_map` still only with the same element type as the option root
  (mapping `P` → `Q` and `Option<Struct>`/`Option<Enum>` roots with other
  target types outside); `filter_map` option variable branches
  (`if c { opt_var } else { None }`) outside; unannotated named collects with
  `match` are recognized via the MatchE branches of the syntactic matchers
  (otherwise scalar/String path); option fields and `&mut` receivers remain
  outside. 1238 tests, release fixpoint `c2 == c3` 27,390,661 B (c1
  27,391,345; **76.2 s**; native 2,808 ms, guest1 35,078 ms, guest2 38,028 ms),
  selfhost `whole` 27,385,688 B, guest **225/1083/1,424 MiB** (peak 1,424 MiB,
  reserve 624 MiB), browser big ok (Chrome 159, gz 4.06 MB, compiler 26.1 MB),
  J5 454 / 7,192 ms / 1,424 MiB, J1 1305 tests / 24 suites, dashboard 1249
  tests (1238/11), audit 240/240 (639 skipped), dist 27,391,345 B (SHA
  `83e95df7…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Struct>/Option<Enum>::iter() with filter_map (v2.999):**
  annotated and unannotated `Vec<P>`/`Vec<E>` collects with
  `filter_map(|p| if .. { Some(P { .. }) } else { None })` (also reversed
  branches, nested ifs, block closures with `let`, struct/enum literals,
  calls/variables/identity, match-scalar conditions on the element) now work
  including chains `filter`+`filter_map`, `filter_map`+`map`,
  `filter_map`+`filter`, `take(0)` lookahead and counter/None laziness.
  Examples: f1 `40000`/`1540066`/`0`/`7540266` (n=0/5/-7/25), f2
  `0`/`1325`/`0`/`6250`, f3 `145`/`320`/`-4`/`1020`, f4 `96`/`186`/`96`/`386`.
  `opt_iter_named_collect_push` (1,025, +47) now accepts the `filter_map`
  stage; new helper `opt_iter_named_filter_map_block` (248) binds the closure
  parameter to the current item, evaluates the closure body (including block
  bodies via `opt_closure_body_prep`) through the new materializer
  `opt_named_option_materialize` (317) as `Option<Named>` (temp tag + payload
  slots) and sets `tag_slot = ftag` as well as the new current item
  (`cur_base`/`cur_slots`) for following stages/`VecPushComp`.
  `opt_named_option_materialize` supports
  `Some(<Struct-/Enum-Literal|Call|Var/clone|Block-Tail>)`, `None`, blocks with
  pre-statements and `if cond { .. } else { .. }` via `opt_named_if_temp` (469;
  both branches via `opt_named_option_materialize`, result tag/payload slots via
  `tx_ifelse_void`, pending order like `opt_if_temp`). Lazy guard via
  `opt_iter_named_map_guard` (127) prevents closure execution on previously
  filtered/empty/`take(0)` elements. `opt_iter_named_collect_typename` (149, +2)
  accepts `filter_map` in unannotated lets only with the new syntactic helper
  `opt_named_option_expr_matches` (146) (block tail, if branches, `OptLit` Some
  with `opt_named_map_body_matches` payload, None; otherwise scalar path).
  Regression `option_iter_named_vec_collect_filter_map_rustc_parity` = `40000 0
  145 96 1540066 1325 320 186 0 0 -4 96 7540266 6250 1020 386` (for each
  `n=0/5/-7/25`; f1 struct filter_map Some/None/reversed/None root/unannotated;
  f2 `filter`+`filter_map`, `filter_map`+`map`, `filter_map`+`filter`, empty
  Some path, nested ifs in block; f3 enum filter_map with match-scalar condition
  and `E::B`/`E::C`/`E::A` literals, None root; f4 counter/laziness in both if
  branches, `take(0)` lookahead, None root). Limits: `filter_map` in Vec<Named>
  collects only with `if cond { Some(<named>) } else { None }` bodies
  (arbitrarily nested/blocks) or direct `Some`/`None`; `filter_map` closure
  bodies with `match` on the element (`Option<Named>` result) or option
  variable branches (`if c { opt_var } else { None }`) are rejected; Vec-Named
  `map` with enum `match` return bodies remains outside (`tag 'MatchE'`);
  `map`/`filter_map` only with the same element type as the option root;
  mapping to a different element type (`P` → `Q`) and
  `Option<Struct>`/`Option<Enum>` roots with other target types outside;
  unannotated named collects with `filter_map` are recognized only via
  `opt_named_option_expr_matches` (otherwise scalar/String path); option fields
  and `&mut` receivers remain outside. 1237 tests, release fixpoint `c2 == c3`
  27,279,928 B (c1 27,280,612; **77.9 s**; native 2,798 ms, guest1 37,937 ms,
  guest2 36,880 ms), selfhost `whole` 27,274,955 B, guest **224/1079/1,420 MiB**
  (peak 1,420 MiB, reserve 628 MiB), browser big ok (Chrome 159, gz 4.04 MB,
  compiler 26.0 MB), J5 454 / 7,795 ms / 1,420 MiB, J1 1304 tests / 24 suites,
  dashboard 1248 tests (1237/11), audit 240/240 (638 skipped), dist 27,280,612 B
  (SHA `b3885905…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Struct>/Option<Enum>::iter() with map (v2.998):**
  annotated and unannotated `let v: Vec<P> = o.iter().map(|p| P { .. }).collect();`
  as well as chains like `filter(..).map(..)`, `map(..).filter(..)`,
  `map(..).take(0)`, `take(1).map(..)`, `rev().map(..)`, double `map` and block
  maps with local `let`s now work for `Vec<Struct>`/`Vec<Enum>` (struct
  literals, `mk(p.x)` calls, enum literals with match-scalar argument,
  `mke(..)` calls, `*p`/`*e` identity, struct/tuple variant literals) including
  counter/laziness behavior. Examples: f1 `588425`/`1093625`/`-118855`/`3114425`
  (n=0/5/-7/25), f2 `1892`/`5712`/`-2588`/`19712`, f3 `62`/`620`/`-428`/`2540`,
  f4 `62`/`152`/`62`/`352`. `opt_iter_named_collect_push` (978, +56) now
  accepts the `map` stage (previously `Ok(false)`): new helper
  `opt_iter_named_map_block` (270) binds the closure parameter to the current
  item, evaluates the closure body (including block bodies via
  `opt_closure_body_prep`) through `named_value_slots` against the target
  element ID (struct/enum literals, calls with matching return type,
  variables/identity/`clone`, block tails; pending statements collected) and
  copies the values into new temp slots used as the new current item
  (`cur_base`/`cur_slots`) for following
  `filter`/`take_while`/`skip_while`/`take`/`skip`/`rev`/`cloned` stages and the
  final `VecPushComp`. New helper `opt_iter_named_map_guard` (127) builds the
  lazy guard (`tag==1` and no later `take(0)`) like `filter`, so map closures do
  not run on filtered-out/empty/`take(0)` elements.
  `opt_iter_named_collect_typename` (147, +58) accepts `map` in unannotated lets
  only if the new helper `opt_named_map_body_matches` (111) syntactically
  recognizes an equally named struct/enum literal, call, var/clone or
  block-tail return type (otherwise the scalar path stays in charge).
  Regression `option_iter_named_vec_collect_map_rustc_parity` = `588425 1892 62
  62 1093625 5712 620 152 -118855 -2588 -428 62 3114425 19712 2540 352` (for
  each `n=0/5/-7/25`; f1 struct map literal/unannotated/`mk` call/None/identity;
  f2 `filter`+`map`, `map`+`filter`, block map, `take(0)`, `take(1)`+map, double
  `map`, `rev`; f3 enum map `E::B`/`E::C`/`mke`/`E::A`/identity/`filter`+`map`;
  f4 counter/laziness incl. `take(0)` and None). Limits: `map` in Vec<Named>
  collects only with the same element type as the option root (struct/enum
  literals, calls with matching return type, variables/identity/`clone`, block
  tails); enum `match` return bodies in `map` are rejected
  (`enum-literal oder enum-variable als vec-element nötig (tag 'MatchE')`);
  `filter_map` for `Vec<Struct>`/`Vec<Enum>` collects remains outside; mapping
  to a different element type (`P` → `Q`) and `Option<Struct>`/`Option<Enum>`
  roots with other target types remain outside; unannotated named collects with
  `map` are recognized only via `opt_named_map_body_matches` (otherwise scalar
  path); option fields and `&mut` receivers remain outside. 1236 tests, release
  fixpoint `c2 == c3` 27,198,908 B (c1 27,199,592; **67.0 s**; native 2,703 ms,
  guest1 31,849 ms, guest2 32,153 ms), selfhost `whole` 27,193,935 B, guest
  **224/1077/1,416 MiB** (peak 1,416 MiB, reserve 632 MiB), browser big ok
  (Chrome 159, gz 4.03 MB, compiler 25.9 MB), J5 454 / 7,336 ms / 1,416 MiB, J1
  1303 tests / 24 suites, dashboard 1247 tests (1236/11), audit 240/240 (637
  skipped), dist 27,199,592 B (SHA `4a9b247d…`), gate `--extended` ALL GREEN.
- **Option<Enum>::iter() scalar filter_map/find_map with match arms returning Option<scalar> (v2.997):**
  direct `match` bodies with `Some(..)`/`None` arms, `if` arm values, wildcard
  arm, block arms with counters and None laziness now work in
  `Option<Enum>::iter().filter_map(..)` (sum/count/collect/next/find/any/all)
  and `find_map(..)` for `Option<scalar>` results
  (`i32`/`i64`/`f32`/`f64`/`bool`), also with `filter`/`rev`/`cloned`/`take(0)`;
  `and_then`-match and `map`-match bodies keep/now work. Examples: f1
  `710000`/`4210910`/`-4190014`/`18212950` (n=0/5/-7/25), f2
  `300`/`133805`/`-170006`/`635825`, f3
  `-117749`/`-98644`/`-122082`/`-66224`, f4
  `-14554`/`-9304`/`-21568`/`11536`. `opt_materialize_scalar` (439, +13)
  forwards `Expr::MatchE` to the new helper `opt_match_scalar_temp` (828); it
  resolves the enum base via `scrutinee_enum_loc`, evaluates each variant arm
  (bindings via `str_match_binds_define`, arm pre-statements via `check_stmt`,
  arm value via `opt_materialize_scalar` with type propagation) and the
  optional wildcard arm, stores `(pre, tag, val, ty)` in `OptScMatchArm` and
  builds a tag if chain in reverse. `opt_sc_arm_none_lit` (37) recognizes
  simple `None` literals, ignores their I32 placeholder type and replaces them
  with `zero_texpr(final_ty)` in the result branch, so `None`-first arms
  type-check with `Some(i64/f64/bool/...)`; type conflicts report
  `match-zweige haben verschiedene typen`. Regression
  `option_iter_named_scalar_filter_map_match_rustc_parity` = `710000 300
  -117749 -14554 4210910 133805 -98644 -9304 -4190014 -170006 -122082 -21568
  18212950 635825 -66224 11536` (for each `n=0/5/-7/25`; f1 `E` A/B/C with
  `Some`/`None`/`if`/collect/None; f2 `i64`/`bool`/`f64` types with `None`
  first arm; f3 wildcard, `find_map`, `map`-match, `and_then`-match,
  `filter`+`filter_map`, `rev`, `take(0)`, `cloned`; f4 block arm counter,
  `find_map` counter, None laziness). Limits: match arms in scalar
  `filter_map`/`find_map` only without guards/`at_bind`/nested `inner` variants
  and without options with `String`/struct payload (String arms use v2.996);
  mixed arm types are rejected (`Option::Some: payload-typ ... passt nicht zu
  ...` or `match-zweige haben verschiedene typen`); struct scrutinee with an
  enum variant arm reports `match: variante braucht enum-variable als
  scrutinee`; `Option<scalar>` locals with `.filter_map` remain outside (method
  not found); `Option<Struct>`/`Option<String>` roots remain unchanged; option
  fields and `&mut` receivers remain outside. 1235 tests, release fixpoint
  `c2 == c3` 27,171,418 B (c1 27,172,102; **72.3 s**; native 2,830 ms, guest1
  33,214 ms, guest2 36,007 ms), selfhost `whole` 27,166,445 B, guest
  **224/1075/1,415 MiB** (peak 1,415 MiB, reserve 633 MiB), browser big ok
  (Chrome 159, gz 4.03 MB, compiler 25.9 MB), J5 454 / 7,407 ms / 1,415 MiB, J1
  1302 tests / 24 suites, dashboard 1246 tests (1235/11), audit 240/240 (636
  skipped), dist 27,172,102 B (SHA `240a2208…`), gate `--extended` ALL GREEN.
- **Option<Enum>::iter() String collects via filter_map with match arms (annotated and unannotated) (v2.996):**
  annotated and unannotated `let v = o.iter().filter_map(|e| match e { .. }).collect();`
  as `Vec<String>` now work for `Option<Enum>` with unit/payload/struct
  variants (including String fields in `format!`), `Some(..)`/`None` arms,
  `if` arm values, block arms with local `let`s and counters, wildcard arm,
  None laziness and combinations with `filter`/`cloned`/`rev`/`take(0)` as
  well as following String `filter`/`map`. Examples: f1
  `601188`/`901902`/`100352`/`903289` (n=0/5/-7/25), f2
  `402975`/`908110`/`405027`/`913456`, f3
  `5820297`/`6923635`/`5832250`/`6935886`, f4
  `401197`/`401237`/`401818`/`401852`. `str_opt_body_is_str_option` (440,
  +120) now accepts `Expr::MatchE` as an Option<String> expression when all
  arms/wildcards without guard yield Option<String>; new helper
  `str_opt_marm_is_str_option` (133) checks each `MArm` `val` or block tail
  recursively via `str_opt_body_is_str_option` (guards, `at_bind` and nested
  `inner` variants are rejected). `str_opt_arg_parts` (347, +57) forwards
  `MatchE` to the new helper `str_opt_match_parts` (302): it resolves the enum
  base via `scrutinee_enum_loc`, allocates `rtag`/`rpp`/`rpl` temp slots and
  builds the arms in reverse into a tag if chain (wildcard first as else
  branch, last arm without else). Per arm `str_match_binds_define` defines the
  pattern bindings (scalar/String/struct payload/struct variant fields) in the
  env, `str_opt_arm_assign` (421) runs arm pre-statements via `check_stmt` and
  evaluates the arm value via `str_opt_value_parts` to `(tag, ptr, len)`
  (including `Some(..)`/`None`/Option `if` branches/block values/counters),
  then `env_unbind`. Regression
  `option_iter_named_string_filter_map_match_collect_rustc_parity` = `601188
  402975 5820297 401197 901902 908110 6923635 401237 100352 405027 5832250
  401818 903289 913456 6935886 401852` (for each `n=0/5/-7/25`; f1 `E` A/B/C
  each Some + None, annotated/unannotated `filter_map`-`match` with
  `Some`/`None` and `if` arm values; f2 `F` with String fields in
  tuple/struct variants and `P` struct payload; f3 block arm with local `let`,
  `cloned`, `rev`, `take(0)`, `filter`+`filter_map`, wildcard arm,
  `filter_map`+`filter`+`map`; f4 block arm counter, None laziness). Limits:
  match arms in String `filter_map` only without guards, without `at_bind` and
  without nested `inner` variants; arm values must yield `Option<String>`
  (`String` instead of `Some(..)` or mixed `Option<i32>` arms are rejected); a
  direct `Option<scalar>` `match` body in `filter_map` remains outside; struct
  scrutinee with an enum variant arm reports `filter_map: variante braucht
  enum-variable als scrutinee`; `Option<Struct>` String `filter_map` with `if`
  body and `Option<String>` roots remain unchanged; option fields and `&mut`
  receivers remain outside. 1234 tests, release fixpoint `c2 == c3`
  27,120,412 B (c1 27,121,096; **73.2 s**; native 2,715 ms, guest1 32,855 ms,
  guest2 37,311 ms), selfhost `whole` 27,115,439 B, guest **224/1073/1,413 MiB**
  (peak 1,413 MiB, reserve 635 MiB), browser big ok (Chrome 159, gz 4.02 MB,
  compiler 25.9 MB), J5 454 / 7,544 ms / 1,413 MiB, J1 1301 tests / 24 suites,
  dashboard 1245 tests (1234/11), audit 240/240 (635 skipped), dist 27,121,096 B
  (SHA `d944957f…`), gate `--extended` ALL GREEN.
- **Option<Enum>::iter() String collects with match arms in map (annotated and unannotated) (v2.995):**
  annotated and unannotated `let v = o.iter().map(|e| match e { .. }).collect();`
  as `Vec<String>` now work for `Option<Enum>` with unit/payload/struct
  variants (including String fields in `format!`), None sources and
  combinations with `take(0)`/`rev`/`cloned` (also `E` with
  `#[derive(Clone)]`). Examples: f1
  `901674`/`901754`/`902896`/`902988` (n=0/5/-7/25), f2
  `907790`/`908110`/`913202`/`913456`, f3
  `601172`/`601232`/`602121`/`602151`, f4
  `300589`/`300619`/`301066`/`301078`. `str_opt_body_is_str` (292, +120) now
  accepts `Expr::MatchE` as a String expression when all arms/wildcards without
  guard yield a String value; new helper `str_opt_marm_is_str` (133) checks
  each `MArm` `val` or block tail recursively via `str_opt_body_is_str`. Thus
  `opt_iter_str_stage_ok` accepts `map` closures with `match` arms (e.g.
  `|e| match e { E::A => format!("a"), E::B(x) => format!("b{}", x), E::C { v } => format!("c{}", v) }`)
  in `opt_iter_str_collect_info` for named `Option<Enum>` roots, and
  `opt_str_iter_chain_parts`/`opt_iter_closure_str_eval` evaluate the match
  body via `str_slots` (arm bindings, struct payload fields, struct variant
  fields, block arms with local `let`s and `format!`). Regression
  `option_iter_named_string_match_collect_rustc_parity` = `901674 907790 601172
  300589 901754 908110 601232 300619 902896 913202 602121 301066 902988 913456
  602151 301078` (for each `n=0/5/-7/25`; f1 `E` A/B/C each Some + None,
  annotated/unannotated `map`-`match`; f2 `F` with String fields in
  tuple/struct variants and `P` struct payload, `cloned`; f3 block arm with
  local `let`, `take(0)`, `rev`; f4 block arm counter, None laziness). Limits:
  match arms in String `map` only without guards (`str_opt_marm_is_str` returns
  false); `filter_map` with a direct `match` body and `Option<scalar>` result
  remains outside; `Option<Struct>` String map chains without `match` keep
  v2.993; `Vec<Struct>`/`Vec<Enum>` String special cases and option
  fields/`&mut` receivers remain outside. 1233 tests, release fixpoint
  `c2 == c3` 27,066,737 B (c1 27,067,421; **77.1 s**; native 2,732 ms, guest1
  35,296 ms, guest2 38,755 ms), selfhost `whole` 27,061,764 B, guest
  **223/1072/1,410 MiB** (peak 1,410 MiB, reserve 638 MiB), browser big ok
  (Chrome 159, gz 4.02 MB, compiler 25.8 MB), J5 454 / 7,499 ms / 1,410 MiB, J1
  1300 tests / 24 suites, dashboard 1244 tests (1233/11), audit 240/240 (634
  skipped), dist 27,067,421 B (SHA `31488a28…`), gate `--extended` ALL GREEN.
- **Vec<Struct>/Vec<Enum> collects from Option<Struct>/Option<Enum>::iter() (annotated and unannotated) (v2.994):**
  annotated and unannotated `let v: Vec<P> = o.iter().cloned().collect();` /
  `let v = o.iter().filter(..).cloned().collect();` now work for struct and
  enum elements with `filter`/`take`/`skip`/`rev`/`copied`/`cloned`/
  `take_while`/`skip_while`/`step_by`, Some/None/order, `v.len()`/`v[i]`/
  index fields and None laziness. Examples: f1
  `100330`/`105830`/`92630`/`127830` (n=0/5/-7/25), f2
  `3500540`/`3205445`/`3492980`/`3225245`, f3
  `2044`/`2289`/`1701`/`3269`, f4 `7`/`5207`/`7`/`25207`. New helper
  `opt_iter_named_collect_push` (922) builds a `Vec<Struct>`/`Vec<Enum>` with
  0/1 element for `Option<Struct>`/`Option<Enum>::iter()...collect()` chains:
  root detected via `opt_iter_peel_chain` + `opt_iter_root_item` (`root.kind`
  struct/enum must match the Vec element ID), stages
  `filter`/`take`/`skip`/`rev`/`copied`/`cloned`/`step_by`/`take_while`/
  `skip_while` supported (`map`/`filter_map` return `Ok(false)`), payload slots
  copied into temp slots, closure stages run via `opt_iter_closure_eval` on the
  multi item (same take-lookahead laziness as scalar), then
  `vec_construction_stride` + `VecPushComp` under tag guard. `check_let_vec`
  (7,742, +12) calls the helper in the `VecNamed` branch for
  `Chain{method:"collect"}`; new helper `opt_iter_named_collect_typename` (89)
  infers the element ID for unannotated lets from the `__opt_` root name (only
  if all stages preserve named items), and `check_let_unnannotated` (3,958,
  +19) calls `check_let_vec` with this type. Regression
  `option_iter_named_vec_collect_rustc_parity` = `100330 3500540 2044 7 105830
  3205445 2289 5207 92630 3492980 1701 7 127830 3225245 3269 25207` (for each
  `n=0/5/-7/25`; f1 annotated/unannotated `cloned`/`copied` + None; f2
  `filter`/`take(0)`/`skip(1)`/`rev`/`take+skip`/`step_by(1,2)`/`take_while`/
  `skip_while`; f3 `Option<E>` `cloned`/`filter`/`skip_while`/`rev` + enum
  `match` over element; f4 block closure filter counter, `take(0)` lookahead
  laziness, None filter laziness). Limits: only `Vec<Struct>`/`Vec<Enum>`
  collects directly from `Option<Struct>`/`Option<Enum>::iter()` with the
  listed type-preserving stages; `map`/`filter_map` with struct/enum literals,
  `Vec<Vec<T>>`/String/custom special cases, element type mismatch (e.g.
  `Vec<Q>`) and further adapters remain outside; guest peak rises due to the
  new helper (922 slots) from 1,407 to 1,410 MiB (reserve 641 → 638 MiB);
  option fields and `&mut` receivers remain outside. 1232 tests, release
  fixpoint `c2 == c3` 27,056,184 B (c1 27,056,868; **69.6 s**; native 2,719 ms,
  guest1 33,250 ms, guest2 33,346 ms), selfhost `whole` 27,051,211 B, guest
  **223/1071/1,410 MiB** (peak 1,410 MiB, reserve 638 MiB), browser big ok
  (Chrome 159, gz 4.01 MB, compiler 25.8 MB), J5 454 / 7,484 ms / 1,410 MiB, J1
  1299 tests / 24 suites, dashboard 1243 tests (1232/11), audit 240/240 (633
  skipped), dist 27,056,868 B (SHA `ac35a146…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() String collects via map/filter_map (Vec<String>, annotated and unannotated) (v2.993):**
  annotated and unannotated `let v = o.iter().map(|p| format!(..)).collect();`
  as `Vec<String>` now work on `Option<Struct>` (including String fields in
  `format!`), with `filter`/`filter_map` (Some/None if), `take`/`skip`/`rev`,
  String `filter`/`map` after conversion, block closure counters and None
  laziness, and on `Option<Enum>` with constant `format!` in
  `map`/`filter_map`. `Option<String>` roots remain unchanged. Examples: f1
  `300579`/`802314`/`301056`/`802813` (n=0/5/-7/25), f2
  `9851222`/`10353682`/`9874572`/`10377037`, f3
  `801156`/`801186`/`801633`/`801645`, f4 `300687`/`801757`/`301149`/`802984`.
  `opt_iter_str_collect_info` (79, +35) now accepts named
  `Option<Struct>`/`Option<Enum>` roots in addition to `Option<String>` when at
  least one `map`/`filter_map` stage produces a String (all stages validated
  via `opt_iter_str_stage_ok`; `false` without a String conversion).
  `opt_str_iter_chain_parts` (1,862, +105) generalizes: root detected via
  `opt_iter_root_item` (`root_str`/`root_single`/`root_named`), named roots
  copy payload slots into temp slots (as in v2.991) and build a multi item for
  closure bindings (`cur_base`/`cur_ty`/`cur_hint`/`cur_is_str`/`cur_named`/
  `cur_slots`/`cur_kind` via `opt_iter_cur_item`); `filter`/`take_while`/
  `skip_while` run on the current item, `map`/`filter_map` call
  `opt_iter_closure_str_eval`/`opt_iter_closure_optstr_eval` with the correct
  item and then switch to the Str item (`cur_p`/`cur_l`), end guard checks
  `cur_is_str`. Regression `option_iter_named_string_collect_rustc_parity` =
  `300579 9851222 801156 300687 802314 10353682 801186 801757 301056 9874572
  801633 301149 802813 10377037 801645 802984` (for each `n=0/5/-7/25`; f1
  annotated/unannotated `map`/`filter` to scalar, None and None+filter
  collects; f2 String field `format!`, `filter_map` Some/None, `filter` on
  `name.len`, `take(0)`/`skip(1)`/`rev`/`take+skip`, String
  `map`+`filter`+`map`, `Option<String>` root; f3 `Option<E>`
  `map`/`filter`/`filter_map` constant `format!`, Some/None; f4 block closure
  counter, `filter_map` with `if`+counter, None laziness). Limits: named String
  collects only with at least one String-producing `map`/`filter_map` stage;
  `Option<Struct>::iter().map(|p| p.x).collect()` as `Vec<String>` is rejected;
  enum `match` bodies with `format!` in String collects and
  `Vec<Struct>`/`Vec<Enum>` collects remain outside; String field methods such
  as `clone`/`to_uppercase` on `p.name` keep their existing limitation; option
  fields and `&mut` receivers remain outside. 1231 tests, release fixpoint
  `c2 == c3` 27,007,255 B (c1 27,007,939; **72.8 s**; native 2,767 ms, guest1
  35,754 ms, guest2 33,974 ms), selfhost `whole` 27,002,282 B, guest
  **223/1069/1,407 MiB** (peak 1,407 MiB, reserve 641 MiB), browser big ok
  (Chrome 159, gz 4.00 MB, compiler 25.8 MB), J5 454 / 7,809 ms / 1,407 MiB, J1
  1298 tests / 24 suites, dashboard 1242 tests (1231/11), audit 240/240 (632
  skipped), dist 27,007,939 B (SHA `c1461369…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() terminals on scalar-mapped chains and direct position/find_map on named roots (v2.992):**
  `next()`/`last()`/`min()`/`max()`/`find()`/`position()`/`rposition()`/
  `find_map()`/`min_by()`/`max_by()`/`min_by_key()`/`max_by_key()` now work
  after `map`/`filter` chains to scalar values on
  `Option<Struct>`/`Option<Enum>` sources; directly on the named root,
  `position`/`rposition`/`find_map` work (e.g.
  `o.iter().filter(|p| p.x > 2).position(|p| p.x > 2)`,
  `o.iter().find_map(|p| if p.x > 2 { Some(p.x * 10) } else { None })`).
  Examples: f1 `501328393`/`-2140583343`/`-1598749391`/`-215328399`
  (n=0/5/-7/25), f2 `793457989`/`1798091010`/`-156542011`/`1523133754`, f3
  `-449975`/`-444420`/`-457752`/`-422200`, f4 `97973`/`609997`/`-602027`/
  `2630037`. `opt_iter_chain_option_temp` (2,614, unchanged) now accepts named
  roots for all terminals instead of only `collect`. `cur_named` is checked
  after the tail branches and is only let through for
  `position`/`rposition`/`find_map` (scalar results directly on the multi
  item), while `next`/`last`/`min`/`max`/`find`/`collect` with `cur_named=true`
  still return `Ok(false)` (`Vec<Struct>`/`Vec<Enum>` collect and struct/enum
  item returns remain outside). The
  `min_by`/`max_by`/`min_by_key`/`max_by_key` branches reject `cur_named` early
  but work after `map` to scalar items. `find_map` with a direct enum `match`
  body remains outside; `find_map` after `map` with `match` works. Regression
  `option_iter_named_terminals_rustc_parity` = `501328393 793457989 -449975
  97973 -2140583343 1798091010 -444420 609997 -1598749391 -156542011 -457752
  -602027 -215328399 1523133754 -422200 2630037` (for each `n=0/5/-7/25`; f1
  `next`/`last`/`min`/`max`/`rev`/`filter`/`take`/`skip`/None/Enum `max`; f2
  `find`/`position`/`rposition`/direct `position`/`find_map`/direct `find_map`/
  None/Enum `position`/Enum `map`+`find_map`; f3
  `min_by`/`max_by`/`min_by_key`/`max_by_key`/None; f4 block closure counter,
  `find_map` with `if`+counter, None laziness, `collect`). Limits: named roots
  yield only scalar terminal results; `next`/`last`/`min`/`max`/`find` without
  scalar conversion, `Vec<Struct>`/`Vec<Enum>` collect, `min_by`/`max_by`
  without `map` and a direct enum `match` body in `find_map` remain outside;
  `Option<String>` String collects keep their previous path; option fields and
  `&mut` receivers remain outside. 1230 tests, release fixpoint `c2 == c3`
  27,001,828 B (c1 27,002,512; **66.7 s**; native 2,699 ms, guest1 31,389 ms,
  guest2 32,368 ms), selfhost `whole` 26,996,855 B, guest **223/1068/1,406 MiB**
  (peak 1,406 MiB, reserve 642 MiB), browser big ok (Chrome 159, gz 4.00 MB,
  compiler 25.8 MB), J5 454 / 7,929 ms / 1,406 MiB, J1 1297 tests / 24 suites,
  dashboard 1241 tests (1230/11), audit 240/240 (631 skipped), dist 27,002,512 B
  (SHA `360ed569…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::iter() collect with scalar results in annotated and unannotated lets (v2.991):**
  `let v: Vec<i32> = o.iter().map(|p| p.x).collect();` and unannotated
  `let v = o.iter().filter(|p| p.x > 2).map(|p| p.x * 3).collect();` now work
  on `Option<Struct>`/`Option<Enum>` sources, including `filter_map`,
  `take(0)`/`skip(1)`, `rev`, `cloned`, block closures, `i64` results and
  `Option<Enum>::iter()` with `match` arms. Examples: f1
  `2990`/`13040`/`-11080`/`53240` (n=0/5/-7/25), f2
  `10000000`/`60001690`/`-60000105`/`260004250`, f3
  `4070`/`24070`/`-23930`/`104070`, f4 `2207`/`8257`/`-6263`/`32457`.
  `opt_iter_chain_option_temp` (2,614, +69) now accepts non-single root items
  (`root_named`, struct/enum payload) for `collect`. Payload slots are copied
  into temp slots (`cur_slots`/`cur_kind`); `opt_iter_cur_item` (31, +3) takes
  `named`/`slots`/`kind` and builds a multi item for `opt_iter_bind_param`
  (closure parameters see the struct/enum via `env_define_multi`).
  `filter`/`take`/`skip`/`rev`/`copied`/`cloned`/`take_while`/`skip_while`/
  `step_by` run on the multi item; `map` and `filter_map` bind the parameter
  correctly and then switch to the scalar single item (`cur_named=false`). If
  the chain ends without a scalar conversion, the helper returns `Ok(false)`
  (`Vec<Struct>`/`Vec<Enum>` collect remains outside); `cur_named` is checked
  after the stages. `Option<String>` roots with String results keep using
  `opt_iter_str_collect_info`/`opt_str_iter_chain_parts`. Regression
  `option_iter_named_collect_rustc_parity` = `2990 10000000 4070 2207 13040
  60001690 24070 8257 -11080 -60000105 -23930 -6263 53240 260004250 104070
  32457` (for each `n=0/5/-7/25`; f1 annotated/unannotated `map` + None
  laziness; f2 `filter`/`map`/`filter_map`/`take(0)`/`skip(1)`/`take+skip`/
  `rev`/None+filter; f3 `Option<E>` `map` with `match` arms A/B/C, None and
  `i64`; f4 block closures/counter, `cloned`, None laziness). Limits: only
  scalar collect results (`i32`/`i64`/`f32`/`f64`/`bool`) via the stages
  supported by `opt_iter_chain_option_temp`; collect of `Vec<Struct>`/
  `Vec<Enum>` (`let v: Vec<P> = o.iter().filter(..).collect();`) remains
  rejected; `Option<Struct>::iter().map(|p| format!(..)).collect()` as
  `Vec<String>` remains outside; `next`/`last`/`find`/`position`/`min`/`max`
  on named roots remain outside; `Option<String>` String collects keep their
  previous path; option fields and `&mut` receivers remain outside. 1229
  tests, release fixpoint `c2 == c3` 27,001,777 B (c1 27,002,461; **66.7 s**;
  native 2,677 ms, guest1 31,291 ms, guest2 32,481 ms), selfhost `whole`
  26,996,804 B, guest **223/1068/1,406 MiB** (peak 1,406 MiB, reserve
  642 MiB), browser big ok (Chrome 159, gz 4.00 MB, compiler 25.8 MB), J5 454
  / 7,984 ms / 1,406 MiB, J1 1296 tests / 24 suites, dashboard 1240 tests
  (1229/11), audit 240/240 (630 skipped), dist 27,002,461 B (SHA
  `8e51ce47…`), gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::insert with eager temp evaluation and statement/let forms (v2.990):**
  `let a = o.insert(P { x: n + 5 });`, `let a: P = o.insert(q);`,
  `o.insert(P { .. });` and `let a = *o.insert(E::B(n + 5));` now work on
  mutable `Option<Struct>`/`Option<Enum>` variables (Some/None, literal/variable,
  payload/struct/unit variants). Examples: f1 `2096039`/`7151544`/`-937264`
  (n=0/5/-3), f2 `109875162`/`109930662`/`109841862`, f3
  `2557`/`8107`/`-773`, f4 `42109`/`97609`/`8809`. New helper
  `option_custom_insert_mut` (175) evaluates the payload values eagerly via
  `option_custom_payload_vals`, copies them into temp slots (so argument
  expressions over the old value are safe), sets tag=1 and writes the payload
  slots from the temps into the option. `opt_struct_get_or_insert_vals` (105,
  +8) and `opt_enum_get_or_insert_vals` (105, +8) now additionally accept
  `insert` and call the new helper, enabling annotated/unannotated lets;
  `check_stmt1_expr` (2,841, +15) handles the statement form `o.insert(..);`
  for custom options, and `check_let_unnannotated` (3,939, +2) recognizes
  `insert` in the `um_ok` list and synthesizes the annotated let. A `mut`
  variable is required (otherwise error); the return is a payload copy (subset
  value semantics, `*o.insert(..)` identity), replacing the old payload without
  drop semantics. Regression `option_custom_insert_rustc_parity` = `2096039
  109875162 2557 42109 7151544 109930662 8107 97609 -937264 109841862 -773
  8809` (for each `n=0/5/-3`; f1 `Option<P>` `insert` literal/variable/None
  with return fields and option update; f2 `Option<P>` statement forms incl.
  None/Some/variable; f3 `Option<E>` `insert` payload/struct/unit variant with
  `*o.insert(..)` and option match; f4 `Option<E>` from None, variable,
  statement). Limits: only `Option<Struct>`/`Option<Enum>` with `insert`; `mut`
  variable required; return as payload copy (no borrow; `*o.insert(..)`
  identity), old payload without drop semantics; `Option<String>`/scalar
  options keep their previous paths; option fields and `&mut` receivers remain
  outside. 1228 tests, release fixpoint `c2 == c3` 26,999,496 B (c1
  27,000,180; **75.5 s**; native 2,762 ms, guest1 34,456 ms, guest2 37,933 ms),
  selfhost `whole` 26,994,523 B, guest **223/1068/1,406 MiB** (peak 1,406 MiB,
  reserve 642 MiB), browser big ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB),
  J5 454 / 7,504 ms / 1,406 MiB, J1 1295 tests / 24 suites, dashboard 1239
  tests (1228/11), audit 240/240 (629 skipped), dist 27,000,180 B (SHA
  `bb0c9309…`), gate `--extended` ALL GREEN.
- **Unannotated collect() for Option::iter chains (inferred Vec<scalar> and Vec<String>) (v2.989):**
  `let v = o.iter()...collect();` now works without a `Vec` annotation for
  scalar element types (`i32`/`i64`/`f32`/`f64`/`bool`) and `Vec<String>`,
  including `Option<String>` roots with `map`/`filter_map` to scalar or String
  and `filter`/`rev`/`copied`/`cloned`/`take`/`skip`. Examples: f1
  `1117559`/`5143799` (n=5/25), f2 `5832642`/`5845753`, f3 `320`/`422`, f4
  `1407384`/`3409666`; all zero/None cases are `0`. `check_let_unnannotated`
  (3,937, +46) detects `collect` chains before generic inference. For
  `opt_iter_str_collect_info(e0)` it directly calls
  `check_let_vec(name, mutable, Ty::Str, "", ...)` for `Vec<String>`.
  Otherwise, for `opt_iter_chain_is_collect(e0)`, it probes the result type via
  `opt_iter_chain_option_temp` while snapshotting and fully restoring pending,
  env, `next_slot` and `locals` (no duplicate temp slots/side effects); if
  `hit_uc && (scalar_opt_ty(vt_uc) || vt_uc == Ty::Str)`, it calls
  `check_let_vec(name, mutable, vt_uc, "", ...)` with the inferred element
  type. Annotated collects and `check_let_vec` remain unchanged. Regression
  `option_iter_unannotated_collect_rustc_parity` = `0 0 0 0 1117559 5832642 320
  1407384 0 0 0 0 5143799 5845753 422 3409666` (for each `n=0/5/-3/25`; f1
  unannotated `Vec<i32>` with `map`/`filter`/`filter_map`/`rev`/`take`/`skip`;
  f2 unannotated `Vec<String>` with `cloned`/`map` `format!`/`filter_map`
  `format!`/`filter`+`map` `to_uppercase`/`rev`/`take`/`skip`; f3 unannotated
  `Vec<i32>`/`Vec<bool>` from `Option<String>` with `map` `len`/`bool` +
  `filter_map` scalar; f4 unannotated `Vec<i32>`/`Vec<String>` with
  `copied`/`cloned`/`rev`/`take(0)`/`map` `format!`). Limits: unannotated
  collects only for the `Option::iter` chains recognized by
  `opt_iter_chain_is_collect`/`opt_iter_str_collect_info` (scalar/String
  payloads and existing adapters); `Vec<Named>`/struct/enum elements, other
  collection targets (e.g. `HashSet`) and unrecognized adapters remain outside;
  the `p.x.abs()`/call/custom-option limits from v2.986–v2.988 remain
  unchanged. 1227 tests, release fixpoint `c2 == c3` 26,982,574 B (c1
  26,983,258; **71.8 s**; native 2,691 ms, guest1 34,235 ms, guest2 34,587 ms),
  selfhost `whole` 26,977,601 B, guest **222/1068/1,405 MiB** (peak 1,405 MiB,
  reserve 643 MiB), browser big ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB),
  J5 454 / 7,367 ms / 1,405 MiB, J1 1294 tests / 24 suites, dashboard 1238
  tests (1227/11), audit 240/240 (628 skipped), dist 26,983,258 B (SHA
  `73200244…`), gate `--extended` ALL GREEN.
- **Scalar struct field method calls and chains (abs/max/min/clamp/pow/sqrt/toggle) (v2.988):**
  `infer_fieldmethodcall` (1,985, +94) creates a temporary single-slot alias
  `\u{1}scf<slot>x<envlen>` for non-custom scalar struct fields
  (`fcn.is_empty() && scalar_opt_ty(ft_sf)`), pointing directly at `base + foff`
  and inheriting the struct mutability (`is_var_mutable(var)`). The synthetic
  `MethodCall { var: alias, method, args }` is inferred with `expected` and the
  alias is removed via `env_unbind`. This makes `p.x.abs()`, `p.x.max(..)`,
  `p.x.min(..)`, `p.x.clamp(..)`, `p.x.pow(..)`, `p.ok.toggle()` (mutating
  through the shared slot), `p.v.sqrt()` (f64 field), chains like
  `p.x.abs().max(2)` and `self.x.abs() + self.x.max(2)` in `impl` methods work
  — directly in expressions and in `Some` arguments of
  `Option<Struct>::and_then` if/block scalar bodies (previously `methode 'abs'
  auf 'p.x': feld ist kein Vec`). Examples: f1
  `2000`/`420404`/`982109`/`1872516`, f2 `2`/`1204`/`1009`/`1416`, f3
  `201`/`4844`/`10051`/`19256`, f4 `2`/`10`/`0`/`34`. Regression
  `option_custom_and_then_scalar_field_methods_rustc_parity` = `2000 2 201 2
  420404 1204 4844 10 982109 1009 10051 0 1872516 1416 19256 34` (for each
  `n=0/4/-9/16`; f1 `Option<P>` if/block `Some` with
  `abs`/`max`/`min`/`clamp`/`pow`; f2 bool field `toggle` +
  `p.x.abs().max(2)` + f64 field `sqrt`; f3 direct field methods, `self.x`
  method in `impl P::eval`, `clamp`; f4 custom-option `<P>` fallback
  unchanged). Limits: only scalar (`i32`/`i64`/`f32`/`f64`/`bool`) non-custom
  struct fields; enum/custom fields (`!fcn.is_empty()`), Vec fields and String
  field methods stay on their existing paths; the `saturating_sub` special case
  before the alias remains unchanged; method selection matches the existing
  scalar variable dispatch logic (`infer_methodcall`), unknown methods still
  report an error; option fields and `&mut` receivers remain outside. 1226
  tests, release fixpoint `c2 == c3` 26,975,243 B (c1 26,975,927; **68.4 s**;
  native 2,717 ms, guest1 32,275 ms, guest2 33,115 ms), selfhost `whole`
  26,970,270 B, guest **222/1068/1,405 MiB** (peak 1,405 MiB, reserve 643 MiB),
  browser big ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB), J5 454 / 7,513 ms
  / 1,405 MiB, J1 1293 tests / 24 suites, dashboard 1237 tests (1226/11),
  audit 240/240 (627 skipped), dist 26,975,927 B (SHA `17b2aaec…`), gate
  `--extended` ALL GREEN.
- **Option<Enum>::and_then free scalar function calls and nested calls in Some arguments of unannotated lets and direct chains (v2.987):**
  `Some(id(v))`, `Some(add(v, 3))`, `Some(mix(v, 2, -1))`, nested calls
  `Some(id(id(v)))`, calls in guards (`E::B(v) if is_pos(v) => ...`), in if/block
  arm values (`Some(absf(v))`, `Some(add(v, c))`), return types
  `bool`/`i64`/`f64` (`Some(is_even(v))`, `Some(big(v) as i32)`,
  `Some(half_f(v) as i32)`) and `Some(id(v) + 1)` now work in
  `Option<Enum>::and_then` `MatchE` arms in unannotated lets and direct chains.
  Examples: f1 `1001`/`9025`/`-13041`/`51151`, f2
  `1011`/`21`/`3070`/`25000000`, f3 `-102`/`1198`/`-702`/`7498`, f4
  `53`/`105`/`-38`/`378`. New helper `opt_call_scalar_ok` (83) checks call
  targets via `fn_idx_get`/`fn_idx_qualified` and accepts only functions with
  exactly one normal scalar return value (async/struct/enum/Vec/String/Option/
  Result/tuple returns excluded; normal return count subtracts the
  `fn_mut_slots_at` extra slots from `SigEntry.rets`). `opt_cond_scalar_value_ok`
  and `opt_scalar_receiver_ok` call the helper for `Expr::Call`; probe
  `Some(id(v).abs())` compiles. Custom-option results (`Some(E::B(..))`,
  `Option<P>` with `Some(mkp(p.x+1))` in f4) stay in the existing custom path;
  the v2.986 method calls (135/32/58) remain unchanged. Regression
  `option_custom_and_then_match_scalar_free_calls_rustc_parity` = `1001 1011
  -102 53 9025 21 1198 105 -13041 3070 -702 -38 51151 25000000 7498 378` (for
  each `n=0/4/-7/25`; f1 `id`/`add`/`mix`/`id(id(v))`/`id(v)+1`; f2 guards with
  `is_pos`/`is_even`/`absf`/`add`, `half_f as i32`, `big as i32`, bool option
  `is_even`; f3 `filter` with `is_pos(v.abs()-1)` and `and_then` with
  `absf`/`id`/`add`, None laziness; f4 annotated custom-option fallbacks).
  Limits: only free functions with exactly one scalar normal return value;
  functions with struct/enum/Option/Result/Vec/String/tuple/async or 0/multiple
  normal returns remain outside; builtins without an fn table entry are not
  recognized; `Some(mkp(v))` as custom-option result from a MatchE arm remains
  outside; the `p.x.abs()`/`v.to_string().len()` limits from v2.986 remain
  unchanged; option fields and `&mut` receivers remain outside. 1225 tests,
  release fixpoint `c2 == c3` 26,969,651 B (c1 26,970,335; **76.6 s**; native
  2,721 ms, guest1 34,893 ms, guest2 38,606 ms), selfhost `whole` 26,964,678 B,
  guest **222/1068/1,405 MiB** (peak 1,405 MiB, reserve 643 MiB), browser big
  ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB), J5 454 / 7,034 ms / 1,405 MiB,
  J1 1292 tests / 24 suites, dashboard 1236 tests (1225/11), audit 240/240
  (626 skipped), dist 26,970,335 B (SHA `fd2b379f…`), gate `--extended` ALL
  GREEN.
- **Option<Enum>::and_then match scalar method calls and chains in Some arguments of unannotated lets and direct chains (v2.986):**
  `Some(v.abs())`, `Some(v.max(..))`, `Some(v.min(..))`, `Some(v.clamp(..))`,
  `Some(v.pow(2))`, `Some(v.count_ones() as i32)` and chains like
  `Some(v.max(-2).min(8))`, `Some(v.wrapping_mul(2).saturating_add(1))`,
  `Some(v.checked_add(2).unwrap_or(0))` now work in `Option<Enum>::and_then`
  `MatchE` arms in unannotated lets and direct chains, including nested if/block
  arm values and guards. Examples: f1 `0`/`505`/`698`/`2508`, f2
  `1016`/`10054`/`49953`/`50234`, f3 `-1023`/`10147`/`2167`/`50347`, f4
  `53`/`118`/`-38`/`378`. `opt_cond_scalar_value_ok` (135, +19) now accepts
  `MethodCall` on scalar single/String variables, `FieldMethodCall` on
  scalar/String struct fields via the new helper `opt_scalar_field_ok` (32),
  and `Chain` receivers via the new helper `opt_scalar_receiver_ok` (58)
  (literals, scalar/String variables/fields, `MethodCall` on scalar/String
  variables, `FieldMethodCall` on scalar/String fields, recursive chains). The
  extended gate also applies to if/block scalar bodies gated by
  `opt_cond_scalar_body_ok` (manually verified: `Option<P>` with
  `Some(n.abs())`/`Some(n.max(3))` compiles). Custom-option results
  `Some(P{..})`/`Some(E::B(..))` stay in the existing custom path; f4 with
  annotated `Option<P>`/`Option<E>` confirms this. Regression
  `option_custom_and_then_match_scalar_methods_rustc_parity` = `0 1016 -1023 53
  505 10054 10147 118 698 49953 2167 -38 2508 50234 50347 378` (for each
  `n=0/5/-7/25`; f1 `abs`/`max`/`min`/`clamp` and `max.min` chain; f2 guards/
  if-neg/block with `pow` + counter and chains `checked_add.unwrap_or`/
  `wrapping_mul.saturating_add`/`count_ones`; f3 `filter` with method predicate
  and `and_then` `Some(v.abs())`/None laziness; f4 annotated custom-option
  fallbacks unchanged). Limits: method calls only on scalar/String
  variables/fields and chains thereof; `p.x.abs()` (`FieldMethodCall` on a
  struct field) still hits the existing field-method limitation (`methode 'abs'
  auf 'p.x': feld ist kein Vec`), `v.to_string().len()` fails on the unsupported
  chain method (`verkettete methode 'len' nicht unterstützt`), free function
  calls `Some(id(v))` hit the call limitation; custom-option results and
  annotated forms remain unchanged; option fields and `&mut` receivers remain
  outside. 1224 tests, release fixpoint `c2 == c3` 26,961,339 B (c1 26,962,023;
  **62.0 s**; native 2,637 ms, guest1 28,701 ms, guest2 30,404 ms), selfhost
  `whole` 26,956,366 B, guest **222/1067/1,405 MiB** (peak 1,405 MiB, reserve
  643 MiB), browser big ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB), J5 454
  / 7,300 ms / 1,405 MiB, J1 1291 tests / 24 suites, dashboard 1235 tests
  (1224/11), audit 240/240 (625 skipped), dist 26,962,023 B (SHA `9005ea1a…`),
  gate `--extended` ALL GREEN.
- **Option<Enum>::and_then match arm bodies and nested arm values in unannotated lets and direct chains (v2.985):**
  Non-empty block arms with statements and local variables, nested `if` arm
  values (including branch statements and `None`-first for `i64`), nested
  blocks, guards + if arm values, `filter().and_then(match)` chains and
  `None`-source laziness now work in unannotated `let a = ...` and direct
  `unwrap_or` chains on `Option<Enum>`. Examples: f1
  `-48304`/`1121496`/`5181496` (n=0/5/25), f2 `29930`/`132520`/`542520`, f3
  `8980`/`-792`/`51001`, f4 `-100010`/`1199131`/`5199551`. New helper
  `opt_match_value_scalar_ty` (560) recursively classifies arm values (`OptLit
  Some(scalar)`/`None` with `opt_cond_scalar_value_ok` gate, `If` with `else`
  including branch statements via `check_stmt` in branch env and recursive
  tails/type inference, `Block` with tail, `Option<scalar>` variable) and
  returns the result via `bool`/out parameters (selfhost-safe).
  `opt_match_cond_scalar_ty` (549, -24) now runs arm body statements before arm
  value classification in the arm bind env, calls the new helper and unifies
  the scalar result type across all arms/wildcards; classification discards
  pending/env per arm (type checking only, dummy slots), actual emission stays
  in `option_match_assign`/`option_if_assign`. Custom-option results
  (`Some(E::B(..))`) keep using `opt_and_then_cond_make` (47); annotated forms
  and guards (v2.984) remain unchanged. Regression
  `option_custom_and_then_match_arm_bodies_rustc_parity` = `-48304 29930 8980
  -100010 1121496 132520 -792 1199131 5181496 542520 51001 5199551` (for each
  `n=0/5/25`; f1 unannotated lets/if arm values/None source; f2 block arms with
  counters/local variables and guards; f3 guards/filter/block arms; f4 nested
  if statements, None-first `i64`, nested block, None laziness). Limits:
  scalar unannotated/direct path only for `Option<Enum>` sources and scalar
  option results (`i32`/`i64`/`f32`/`f64`/`bool`); arm values as
  `Some(scalar)`/`None`, `If` with `else`, `Block` with tail or
  `Option<scalar>` variable; the `Some` argument remains syntactically limited
  by `opt_cond_scalar_value_ok` (literals, variables, scalar struct fields,
  binary/unary/cast), so method calls in the `Some` argument and custom-option
  results (`Some(E::B(..))`) stay in the existing custom path
  (`opt_and_then_cond_make` 47); annotated forms and `Option<E>` results remain
  unchanged; option fields and `&mut` receivers remain outside. 1223 tests,
  release fixpoint `c2 == c3` 26,951,285 B (c1 26,951,969; **64.5 s**; native
  2,667 ms, guest1 30,864 ms, guest2 30,750 ms), selfhost `whole` 26,946,312 B,
  guest **222/1067/1,404 MiB** (peak 1,404 MiB, reserve 644 MiB), browser big
  ok (Chrome 159, gz 4.00 MB, compiler 25.7 MB), J5 454 / 7,350 ms / 1,404 MiB,
  J1 1290 tests / 24 suites, dashboard 1234 tests (1223/11), audit 240/240
  (624 skipped), dist 26,951,969 B (SHA `9a144f7c…`), gate `--extended` ALL
  GREEN.
- **Option<Enum>::and_then match guards with fallthrough in annotated, unannotated and direct chains (v2.984):**
  `option_match_assign` (800, +199) now evaluates `arm.guard` after
  pattern bind assignments and before arm body/arm value. Guard pre-statements
  run inside the tag-match then branch; an inner `If(guard)` runs the arm
  body/value when true and falls back to `acc` (next arm/wildcard) when false;
  the outer tag comparison also falls back to `acc` on mismatch. Guards are no
  longer silently ignored: annotated `let a: Option<i32> = o.and_then(|e|
  match e { E::B(v) if v > 2 => Some(v), _ => None });` previously returned
  `Some(1)` for n=1 and now returns `None`/`-1` like rustc. Non-bool guards are
  rejected with `match-guard muss bool liefern`; guards on `_` arms with
  `match-guard auf '_'-arm nicht unterstuetzt`. `opt_match_cond_scalar_ty`
  (573, +98) now typechecks guard expressions in the arm bind environment with
  expected `bool` (instead of rejecting them), so unannotated lets and direct
  `unwrap_or`/`is_none` chains with guards work too. Examples: f1
  `-1001`/`105005`, f2 `71997`/`150997`, f3 `1019`/`50130`. Regression
  `option_custom_and_then_match_guards_rustc_parity` = `-1001 105005 71997
  150997 1019 50130` (f1 multiple guards with fallthrough, wildcard None and
  annotated `Option<i32>` let; f2 C struct-field guards, B fallback without
  guard and None source with wildcard Some; f3 guard-false fallback,
  unannotated guard chain and `is_none` chain). Additionally manually verified:
  annotated guard `n=1 -> -1`, `n=5 -> 5` (rustc-identical), non-bool guard
  rejected. Limits: guards are supported for variant arms in
  `Option<Enum>::and_then` `MatchE` bodies (annotated, unannotated and direct
  chains); guards on `_` arms are rejected. Non-empty arm bodies and nested
  `if`/block expressions as arm values remain outside the unannotated/direct
  path; custom-option results (`Option<E>`) use the existing path; option
  fields and `&mut` receivers remain outside. 1222 tests, release fixpoint
  `c2 == c3` 26,906,918 B (c1 26,907,602; **62.8 s**; native 2,652 ms, guest1
  30,108 ms, guest2 29,674 ms), selfhost `whole` 26,901,945 B, guest
  **222/1066/1,403 MiB** (peak 1,403 MiB, reserve 645 MiB), browser big ok
  (Chrome 159, gz 3.99 MB, compiler 25.7 MB), J5 454 / 7,141 ms / 1,403 MiB,
  J1 1289 tests / 24 suites, dashboard 1233 tests (1222/11), audit 240/240
  (623 skipped), dist 26,907,602 B (SHA `9aea97a0…`), gate `--extended` ALL
  GREEN.
- **Option<Enum>::and_then match scalar arms in unannotated lets and direct chains (v2.983):**
  `o.and_then(|e| match e { E::A => Some(0), E::B(v) => Some(v + 1), E::C { v } => Some(v * 2) }).unwrap_or(-1)`
  plus unannotated lets (`let a = o.and_then(...)`, with wildcard `_ => None`/
  `_ => Some(9)`) and `filter().and_then(...)` chains now work on
  `Option<Enum>`. New helper `opt_match_cond_scalar_ty` (475) checks that the
  match scrutinee is the closure parameter, binds arm pattern variables to the
  enum payload types (scalar/String/custom via `named_slot_tys`/
  `define_payload_bind` in dummy slots), infers the `Some` argument type with
  the `opt_cond_scalar_value_ok` classification and checks consistency across
  all arms and wildcards (returns via out parameter/`bool` instead of
  `Result<Option<Ty>,TError>` because of the selfhost subset limit).
  `option_custom_closure_make` (1,620, +35) calls the helper for `MatchE` bodies
  with the parameter bound, unbinds the parameter, allocates `Option<scalar>`
  result slots and calls `opt_and_then_cond_body` with target slots.
  Custom-option results (`Some(E::B(..))`) keep using `opt_and_then_cond_make`
  (47); existing annotated `Option<scalar>` `MatchE` lets and the if/block
  scalar path (`opt_cond_scalar_body_ok` 277 / `opt_cond_scalar_value_ok` 116)
  remain unchanged. Examples: f1 `106496`/`1121496`, f2 `307`/`1807`, f3
  `-1016`/`15257`. Regression
  `option_custom_and_then_match_scalar_rustc_parity` = `106496 1121496 307 1807
  -1016 15257` (f1 direct `unwrap_or` chains with all variants incl. struct
  field `v` and None source; f2 unannotated lets with wildcard `_ => None`/
  `_ => Some(9)`, `is_some`/`if let`; f3 `filter` with match predicate +
  `and_then` match scalar, wildcard and None source). Limits: `match` arm values
  must be direct `Some(scalar_expr)`/`None` literals; guards, non-empty arm
  bodies and nested `if`/block expressions as arm values fall back (not
  supported in the unannotated/direct path); sources are `Option<Enum>`
  (scrutinee = closure parameter), bound scalar enum payloads/String/custom
  fields are typed; custom-option results (`Option<E>`) use the existing custom
  path (annotated forms unchanged); option fields and `&mut` receivers remain
  outside. 1221 tests, release fixpoint `c2 == c3` 26,897,397 B (c1 26,898,079;
  **113.4 s**; native 3,253 ms, guest1 59,648 ms, guest2 50,202 ms), selfhost
  `whole` 26,892,422 B, guest **222/1065/1,402 MiB** (peak 1,402 MiB, reserve
  646 MiB), browser big ok (Chrome 159, gz 3.99 MB, compiler 25.7 MB), J5 454
  / 8,573 ms / 1,402 MiB, J1 1288 tests / 24 suites, dashboard 1232 tests
  (1221/11), audit 240/240 (622 skipped), dist 26,898,079 B (SHA `afdb4c45…`),
  gate `--extended` ALL GREEN.
- **Option<Struct>/Option<Enum>::and_then conditional if/block scalar bodies in unannotated lets and direct chains (v2.982):**
  `let a = o.and_then(|p| if p.x > 0 { Some(p.x) } else { None });`,
  `o.and_then(|p| { let q = p.x + p.y; Some(q * 2) }).unwrap_or(-1)` and
  `.unwrap_or_else(|| { .. })` now work on `Option<Struct>`/`Option<Enum>`
  without a type annotation and in direct terminal chains.
  `option_custom_closure_make` (1,585, +101) classifies the body via
  `opt_cond_scalar_body_ok` (277) and `opt_cond_scalar_value_ok` (116) (OptLit
  Some/None, if/block tails, literals, variables, scalar struct fields,
  binary/unary/cast; block-local variables inside arithmetic/comparison
  allowed) and materializes it with `opt_materialize_scalar` into temp slots.
  Pre-statements run in the then branch of the source option; side effects run
  only for `Some`, and `None` sets the result to `None`. If the scalar
  classification does not apply (e.g. `Some(P { .. })` or `Some(q)` with a
  custom variable), the existing custom path `opt_and_then_cond_make` (47)
  stays active; existing `Option<P>` results and annotated `Option<i32>` lets
  remain unchanged. Examples: f1 `989298`/`1169405`, f2 `199974`/`300309`, f3
  `60571`/`210641`. Regression
  `option_custom_and_then_scalar_conditional_rustc_parity` = `989298 1169405
  199974 300309 60571 210641` (f1 Option<P> `and_then` if block with
  counter/Some/None and `unwrap_or`; f2 unannotated lets, `is_some`/`is_none`,
  `if let`, `filter().and_then` chain; f3 None laziness, block with
  custom-option-result fallback and scalar block body). Limits: scalar path
  only for `Option<Struct>`/`Option<Enum>` sources with an if/block body and
  explicit else or block tail `Some(scalar)`/`None`; scalar result types
  `i32`/`i64`/`f32`/`f64`/`bool`; classification covers literals, variables,
  scalar struct fields, binary/unary/cast and block-local variables in
  arithmetic/comparison (method calls in the Some argument and `MatchE` bodies
  remain outside the unannotated/direct path; annotated `Option<scalar>` lets
  with `MatchE` work as before). Custom-option results (`Option<P>`) use the
  existing fallback; `Option<Struct>` fields and `&mut` receivers remain
  outside. `Duration::saturating_div` remains rejected (not present in Rust
  1.100). 1220 tests, release fixpoint `c2 == c3` 26,862,032 B (c1 26,862,714;
  **87.6 s**; native 2,751 ms, guest1 40,122 ms, guest2 44,339 ms), selfhost
  `whole` 26,857,057 B, guest **220/1064/1,401 MiB** (peak 1,401 MiB, reserve
  647 MiB), browser big ok (Chrome 159, gz 3.99 MB, compiler 25.6 MB), J5 454
  / 10,611 ms / 1,401 MiB, J1 1287 tests / 24 suites, dashboard 1231 tests
  (1220/11), audit 240/240 (621 skipped), dist 26,862,714 B (SHA `a408af47…`),
  gate `--extended` ALL GREEN.
- **D4: Duration subsec_* i32 results and SystemTime checked_add/checked_sub duration_since chains (v2.981):**
  `duration_method_expr` (141, +2) casts `subsec_millis`, `subsec_micros` and
  `subsec_nanos` to `Ty::I32` (Rust returns `u32`, mapped to `i32` in the
  subset; previously `i64`). Direct i32 expressions such as
  `d.subsec_millis() + d.subsec_micros() / 1000` and `let m: i32 =
  d.subsec_millis();` now work; `let x: i64 = d.subsec_millis();` is correctly
  rejected. Existing `as i32` casts remain identities. `t.checked_add(..).unwrap().duration_since(UNIX_EPOCH).unwrap()`,
  `.expect(..)`, `.unwrap_or(t)`, `.unwrap_or_default()`, `.unwrap_or_else(..)`
  and `.duration_since(..).is_ok()/is_err()` now work with
  `checked_add`/`checked_sub` chains. `infer_chain` (14,709, +5) recognizes
  `unwrap`/`expect` on a `duration_since` chain as `is_dsu` (previously
  MethodCall receivers only); `duration_since_unwrap_call` (119, -136) accepts
  MethodCall or Chain receivers and delegates to the new helper
  `duration_since_unwrap_call_ex` (215), which checks the receiver expression
  directly (`inst_expr_like` on the full receiver chain; SystemTime chain traps
  on underflow, Instant chain stays saturating) and computes the difference.
  `duration_since_chain_defaults` (570) was already chain-capable for
  `unwrap_or*`. Examples: f2 `1311157`, f3 `7909`. Regression
  `duration_subsec_types_and_systemtime_checked_chains_rustc_parity` =
  `1021282740 1021282740 1311157 1311157 7909 7909 true` (f1
  subsec_millis/micros/nanos with i32 casts/arithmetic; f2 SystemTime
  checked_add/checked_sub chains with unwrap/expect/unwrap_or + duration_since
  unwrap/expect; f3 is_ok/is_err, underflow unwrap_or and checked chain; boom
  underflow traps). Additionally manually verified: direct i32 arithmetic
  without casts (`a + b / 1000 + c / 1000000`) compiles, `let x: i64 =
  d.subsec_millis()` fails with an i32/i64 type error. Limits: `subsec_*`
  return i32 (there is no distinct `u32` type in the subset; direct i32
  arithmetic is the mapping); SystemTime chains cover `checked_add`/`checked_sub`
  with Option `unwrap`/`expect`/`unwrap_or*` and `duration_since` Result
  `unwrap`/`expect`/`is_ok`/`is_err`; direct `.is_some()`/`.is_none()` chains on
  `checked_add`/`checked_sub` remain outside (`let a = ...; a.is_some()`
  works). `Duration::saturating_div` is not supported because Rust 1.100 has no
  such method (rejecting it is rustc parity, not a subset gap). 1219 tests,
  release fixpoint `c2 == c3` 26,834,169 B (c1 26,834,851; **102.3 s**; native
  3,067 ms, guest1 46,945 ms, guest2 51,902 ms), selfhost `whole` 26,829,194 B,
  guest **219/1063/1,400 MiB** (peak 1,400 MiB, reserve 648 MiB), browser big ok
  (Chrome 159, gz 3.99 MB, compiler 25.6 MB), J5 454 / 8,611 ms / 1,400 MiB,
  J1 1286 tests / 24 suites, dashboard 1230 tests (1219/11), audit 240/240
  (620 skipped), dist 26,834,851 B (SHA `63ad5c88…`), gate `--extended` ALL
  GREEN.
- **Option<Struct>/Option<Enum>::map_or/map_or_else block closures and unannotated scalar lets (v2.980):**
  `option_custom_map_or_make` (406, +54) now executes closure block bodies via
  `opt_closure_tail_block` (pre-statements into `pending`, tail expression, env
  restore/unbind via `opt_closure_env_done`). This makes
  `o.map_or_else(|| { c += 10; -1 }, |p| { c += 1; p.x })`,
  `o.map_or({ c += 10; -1 }, |p| { c += 1; p.x })` and `map_or_else` with local
  variables, `if` and `match` payload blocks work on
  `Option<Struct>`/`Option<Enum>`. Examples: f1 `1183702` (n=0) / `102703702`
  (n=5), f2 `10998037`/`31098237`, f3 `26755`/`228855`. New helper
  `map_or_result_is_str` (178) inspects default/closure results via
  `str_opt_body_is_str` (including block tail and parameter). `is_str_operand`
  now classifies `map_or`/`map_or_else` on custom options as String only when
  the result is actually String; unannotated scalar lets like
  `let a = o.map_or_else(|| { .. }, |p| { .. });` therefore take the scalar
  path instead of wrongly entering the String path (`'p.x' ist kein
  string-feld`). Existing annotated String map_or paths (v2.865) remain
  unchanged. `map_or` evaluates the default eagerly before the tag check (also
  on `Some`); `map_or_else` runs the default closure lazily only on `None` and
  the mapping closure only on `Some`; block-body side effects are preserved.
  Limits: `map_or`/`map_or_else` on custom options still return scalar results
  only (`i32`/`i64`/`f32`/`f64`/`bool`); String results remain with the
  existing annotated String paths (unannotated String map_or lets are not
  newly supported). Block-body closures are supported for both closures
  (default and mapping) as well as the default expression of `map_or`;
  `Option<String>`/scalar options keep their previous paths; `Option<Struct>`
  fields and `&mut` receivers remain outside. With `map_or_else`, default and
  mapping closures must capture separate counters under rustc (borrow rule;
  the parity regression uses separate counters). Regression
  `option_custom_map_or_block_closures_rustc_parity` = `1183702 102703702
  10998037 31098237 26755 228855`. 1218 tests, release fixpoint `c2 == c3`
  26,829,479 B (c1 26,830,161; **92.7 s**; native 3,078 ms, guest1 47,616 ms,
  guest2 41,731 ms), selfhost `whole` 26,824,504 B, guest
  **219/1063/1,400 MiB** (peak 1,400 MiB, reserve 648 MiB), browser big ok
  (Chrome 159, gz 3.99 MB, compiler 25.6 MB), J5 454 / 8,761 ms / 1,400 MiB,
  J1 1285 tests / 24 suites, dashboard 1229 tests (1218/11), audit 240/240
  (619 skipped), dist 26,830,161 B (SHA `d6d1352f…`), gate `--extended` ALL
  GREEN.
- **Option<Struct>/Option<Enum>::replace and get_or_insert/get_or_insert_with (v2.979):**
  `replace`, `get_or_insert` and `get_or_insert_with` now work on mutable
  `Option<Struct>`/`Option<Enum>` variables. `let old = o.replace(arg);` copies
  the old option into temp slots, sets the option to `Some(arg)` (tag 1 plus
  new payload) and returns the old option; works annotated and unannotated as
  well as a statement `o.replace(arg);` with discarded return. Arguments can be
  struct/enum literals, variables or expressions (`composite_values`/
  `enum_return_values`). Examples: f1 `109871033` (n=0) / `109876533` (n=5), f3
  `5001031`/`5006081`. `o.get_or_insert(arg)` evaluates the argument eagerly
  before the tag check and inserts it only on `None`;
  `o.get_or_insert_with(|| arg)` runs the parameterless closure lazily only on
  `None` (pre-statements in the then block), inserts the payload and returns
  the payload copy of the option. Works annotated/unannotated (`let a = ...`,
  `let a: P = ...`, `let a = ...` with `#[derive(Clone, Copy)]` struct/enum),
  as a statement and with `get_or_insert_with` on `Some` (closure not
  executed). f2 `229745480`/`779795980`. A `mut` variable is required. New
  helpers `option_custom_payload_vals` (31), `option_custom_replace_make`
  (146), `option_custom_get_or_insert_mut` (319),
  `opt_struct_get_or_insert_vals` (97), `opt_enum_get_or_insert_vals` (97);
  hooks in `try_let_option` (588, +37) and `check_let_opt` (3,884, +54) for
  `replace` lets, `check_stmt1_expr` (2,826, +39) for the statement form,
  `check_let_unnannotated` (3,891, +4) for unannotated
  `get_or_insert`/`get_or_insert_with` lets and `check_let_tyname` (2,065, +18)
  for the payload return. Limits: only `Option<Struct>`/`Option<Enum>` with
  `replace`, `get_or_insert`, `get_or_insert_with`; `mut` variable required.
  `get_or_insert` evaluates the argument eagerly (also on `Some`),
  `get_or_insert_with` is lazy and expects a closure without parameters. The
  return of `get_or_insert`/`get_or_insert_with` is a payload copy (subset
  value semantics, no borrow; `*o.get_or_insert(..)` is identity). `replace`
  copies the old payload (no drop semantics); `Option<String>`/scalar options
  keep their previous paths; `Option<Struct>` adapters like `inspect`/`filter`/
  `map`/`and_then`/`or_else` remain unchanged. `Option<Struct>` fields and
  `&mut` receivers as targets of `replace`/`get_or_insert` remain outside.
  Regression `option_custom_replace_get_or_insert_rustc_parity` = `109871033
  109876533 229745480 779795980 5001031 5006081`. 1217 tests, release fixpoint
  `c2 == c3` 26,816,230 B (c1 26,816,912; **102.2 s**; native 3,027 ms, guest1
  49,428 ms, guest2 49,433 ms), selfhost `whole` 26,811,255 B, guest
  **219/1063/1,399 MiB** (peak 1,399 MiB, reserve 649 MiB), browser big ok
  (Chrome 159, gz 3.98 MB, compiler 25.6 MB), J5 454 / 11,727 ms / 1,399 MiB,
  J1 1284 tests / 24 suites, dashboard 1228 tests (1217/11), audit 240/240
  (618 skipped), dist 26,816,912 B (SHA `e1e89561…`), gate `--extended` ALL
  GREEN.
- **Unannotated Option<Struct>/Option<Enum> unwrap lets and field chains (v2.978):**
  `let p = o.unwrap();`, `let p = o.expect("..");`, `let p = o.unwrap_or(x);`,
  `let p = o.unwrap_or_default();` and `let p = o.unwrap_or_else(|| ..);` on
  `Option<Struct>`/`Option<Enum>` now work without a type annotation.
  `check_let_unnannotated` (3,887, +70) recognizes such MethodCall inits, gets
  the option suffix via `opt_custom_opt_suffix`, checks whether it is a known
  struct or enum and synthesizes an annotated `Stmt::Let` (`ty_name:
  Some(suffix)`), which runs through `check_let_tyname` using the existing
  `opt_struct_unwrap_vals` (323) / `opt_enum_unwrap_vals` (358). Parser temp
  lets for field access on chains (`o.unwrap_or_default().x`, `c.unwrap().y`)
  work too, as do `#[derive(Default)]` structs and `#[default]` enums with
  payload matches. Examples: f1 `59`/`79`, f2 `61`/`66`, f3 `1`/`506`. New
  detection branch in `check_let_unnannotated` before `try_let_tuple_local`:
  `MethodCall { var, method, args }` with `unwrap`/`unwrap_or_default` (0 args)
  or `expect`/`unwrap_or`/`unwrap_or_else` (1 arg), non-empty
  `opt_custom_opt_suffix(var)` and a known struct/enum name creates
  `Stmt::Let { ty_name: Some(tn_u), init: e0.clone(), .. }` and calls
  `check_stmt1`. Limits: only `Option<Struct>`/`Option<Enum>` with the methods
  `unwrap`, `expect(msg)`, `unwrap_or(..)`, `unwrap_or_default()`,
  `unwrap_or_else(|| ..)`; `Option<String>`/scalar option lets keep their
  previous path. `unwrap_or_default` on structs yields zero/default slots (the
  subset allows this without a derive; the rustc parity regression uses
  `#[derive(Clone, Copy, Default)]` and `#[default]` enum).
  `Option<Struct>::replace`/`get_or_insert` remain open. Regression
  `option_custom_unwrap_unannotated_rustc_parity` = `59 79 61 66 1 506`. 1216
  tests, release fixpoint `c2 == c3` 26,744,534 B (c1 26,745,216; **98.8 s**;
  native 2,905 ms, guest1 46,671 ms, guest2 48,926 ms), selfhost `whole`
  26,739,559 B, guest **219/1061/1,396 MiB** (peak 1,396 MiB, reserve 652 MiB),
  browser big ok (Chrome 159, gz 3.98 MB, compiler 25.5 MB), J5 454 / 9,086 ms
  / 1,396 MiB, J1 1283 tests / 24 suites, dashboard 1227 tests (1216/11), audit
  240/240 (617 skipped), dist 26,745,216 B (SHA `636590f9…`), gate `--extended`
  ALL GREEN.
- **Option<Struct>/Option<Enum>::inspect and block-body filter closures (v2.977):**
  `o.inspect(|p| { ... })` now works for `Option<Struct>` and `Option<Enum>` both
  on simple variables and in chains (`o.filter(..).inspect(..)`, `o.iter()...`).
  The parser desugars `inspect` to `filter` with `inspect_wrap_true` (body
  statements preserved, tail becomes `true`); the custom branch of
  `option_filter_make` now executes closure block bodies via
  `opt_closure_tail_block` (pre-statements into `pending`, tail bool, env
  restore/unbind via `opt_closure_env_done`). Side effects run only for `Some`;
  `None` stays unchanged; `filter(|p| { c += 10; p.x > 2 })` with block body
  works too. Examples: f1 `10004` (n=0) / `160509` (n=5), f2 `5015`/`5025`, f3
  `1099898`/`11100698`. `Parser::parse_primary_ident` (3,425, +96) adds the same
  inspect->filter desugar as the chain path (`parse_unary_and_cast` 1,565
  unchanged); `FnCx::option_filter_make` (703, +26) uses
  `opt_closure_tail_block` + `opt_closure_env_done` in the custom payload
  branch and checks that the tail is `bool`. Limits: `inspect` is a parser
  desugar to `filter`; the closure synthesizes `true`, its original result is
  ignored (rustc-conformant for `inspect`, which expects `()`). Block-body
  filter is supported in the custom payload branch (`Option<Struct>/Option<Enum>`);
  scalar/String option filters with block bodies remain outside (previous
  expression filters still work). `inspect`/`filter` with closures moving the
  payload and `inspect` on `Option<&T>`/nested option adapters remain outside;
  captures are mutable local scalars as with existing option adapters.
  Regression `option_custom_inspect_rustc_parity` = `10004 160509 5015 5025
  1099898 11100698`. 1215 tests, release fixpoint `c2 == c3` 26,740,848 B
  (c1 26,741,530; **102.0 s**; native 3,054 ms, guest1 51,355 ms,
  guest2 47,255 ms), selfhost `whole` 26,735,873 B, guest
  **219/1061/1,396 MiB** (peak 1,396 MiB, reserve 652 MiB), browser big ok
  (Chrome 159, gz 3.98 MB, compiler 25.5 MB), J5 454 / 8,731 ms / 1,396 MiB,
  J1 1282 tests / 24 suites, dashboard 1226 tests (1215/11), audit 240/240
  (616 skipped), dist 26,741,530 B (SHA `ef6c124e…`), gate `--extended` ALL
  GREEN.
- **D4: Duration::from_mins/from_hours and Instant checked_add/checked_sub Option chains (v2.976):**
  `Duration::from_mins(n)` (60 s) and `Duration::from_hours(n)` (3600 s) are
  supported; scaling uses the ns representation with overflow saturation to
  `Duration::MAX` like `from_secs`. Examples: `Duration::from_mins(2).as_secs()==120`,
  `Duration::from_hours(1).as_secs()==3600`, `from_mins(3).as_millis()==180000`,
  `from_hours(2)-from_mins(30)==5400s`, `from_mins(1).mul_f64(2.5)==150s`.
  `Duration::from_days` remains outside (still unstable in rustc 1.100).
  `t.checked_add(d)`/`t.checked_sub(d)` on an `Instant` variable yield
  `Option<Instant>`; marker propagation (`\u{1}instopt:`) ensures that
  `let u = a.unwrap(); let d = u.duration_since(t);`,
  `if let Some(u) = a { let d = u.duration_since(t); }`, `match` arms and
  chains like `t.checked_add(d).unwrap().duration_since(t)` and
  `t.checked_add(d).unwrap_or(t).duration_since(t)` use Instant semantics
  (Duration) rather than SystemTime Result semantics without a type
  annotation. New helper `is_inst_opt_var` (25) for the `\u{1}instopt:<var>`
  marker, new helper `inst_opt_expr_like` (74) for Option<Instant> expressions
  (marker, `checked_add`/`checked_sub` on Instant receivers, chain forms);
  `inst_expr_like` (135, +61) additionally recognizes `unwrap`/`expect`/
  `unwrap_or`/`unwrap_or_else`/`unwrap_or_default` on Option<Instant>;
  `check_let_opt` (3,830, +59) sets the marker for
  `let a = t.checked_add/checked_sub(..)`; `iflet_opt_take_pop` (511, +34) and
  `check_stmt1_match` (1,587, +35) mark bound i64 payloads as Instant;
  `clear_markers` (277, +8), `marker_entries` (473, +17) and
  `marker_key_matches` (114, +6) maintain the new marker. `duration_call`
  (467, +4) adds `from_mins`/`from_hours`. Limits: `Duration::from_days` is
  unstable in rustc 1.100 and remains rejected; `from_mins`/`from_hours` use
  the existing overflow saturation (rustc panics on overflow).
  `Instant::checked_add/checked_sub` are supported on `Instant` variables
  (including results assigned from `Instant::now()` and `+`/`-` expressions);
  `Instant::now().checked_add(..)` directly as a chain receiver remains
  outside. Marker propagation covers `let`, `unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_else`/`unwrap_or_default`, chains and `if let Some`/`match`
  bindings; `map`/`and_then` closures with Instant parameter and
  `Option<SystemTime>` markers remain outside. The `Instant` representation in
  the subset is ns time since fixed point 0 (frozen clock); differences are
  exact as before for the tested chains. Regression
  `duration_constructors_and_instant_checked_chains_rustc_parity` = `1023 1023
  2943 2943 31 31`. 1214 tests, release fixpoint `c2 == c3` 26,735,288 B
  (c1 26,735,970; **110.1 s**; native 3,236 ms, guest1 51,260 ms,
  guest2 55,362 ms), selfhost `whole` 26,730,313 B, guest
  **219/1060/1,396 MiB** (peak 1,396 MiB, reserve 652 MiB), browser big ok
  (Chrome 159, gz 3.98 MB, compiler 25.5 MB), J5 454 / 11,487 ms / 1,396 MiB,
  J1 1281 tests / 24 suites, dashboard 1225 tests (1214/11), audit 240/240
  (615 skipped), dist 26,735,970 B (SHA `feb3c0d3…`), gate `--extended` ALL
  GREEN.
- **C10: Option<String>::iter() map/filter_map String results (v2.975):**
  `o.iter()[adapter].map(|s| String)` and `filter_map(|s| Option<String>)` now
  work on local `Option<String>` variables with the known String-preserving
  adapters (`rev`, `copied`, `cloned`, `filter`, `take`, `skip`, `take_while`,
  `skip_while`, `step_by`). Scalar conversion is no longer required:
  `o.iter().map(|s| format!("{}!", s))`, `filter_map(|s| if .. {
  Some(format!(..)) } else { None })`, `trim().to_uppercase()`, `s.clone()`
  etc. yield String items; `collect` produces an annotated `Vec<String>`, the
  terminals `next`, `last`, `find`, `min`, `max`, `position`, `rposition`
  return `Option<String>` or `Option<usize>` (as Option<i32>, Some(0) on
  match) and work with the usual Option methods (`unwrap`, `unwrap_or_default`,
  `is_some_and`, `filter`, `map(|s| scalar)`, `if let`, etc.). Examples: f1
  `65535`, f2 `1023`, f3 `511`. New helper `opt_iter_str_stage_ok` (89)
  validates String-preserving stages incl. `map`/`filter_map` (closure with 1
  parameter; body recognition via `str_opt_body_is_str` /
  `str_opt_body_is_str_option`). New helpers `opt_iter_closure_str_eval` (244)
  and `opt_iter_closure_optstr_eval` (274) bind the String parameter and yield
  pre-statements plus `(ptr, len)` or `(tag, ptr, len)`.
  `opt_str_iter_chain_parts` (1,757, +657) executes `map` stages (write String
  pair into `cur_p`/`cur_l`, guard `Tag==1 && no later take(0) blocking`) and
  `filter_map` stages (Some writes the pair, None sets `Tag=0`); String
  stages/terminals and `collect` (`Vec<String>`) remain unchanged. All three
  validators use the new stage check: `opt_iter_str_chain_info` 52 (-16),
  `opt_iter_str_collect_info` 44 (-16), `opt_iter_str_position_temp` 186 (-16)
  (`opt_iter_str_position_temp` therefore also accepts `map`/`filter_map` with
  String result before `position`/`rposition`). `opt_iter_chain_option_temp`
  (2,545, +7) classifies String roots via `opt_iter_str_stage_ok`: purely
  String-preserving chains go to the String path, chains with a
  scalar-converting stage as in v2.974 to the scalar path. Limits: root local
  `Option<String>` variable; `map` body must be recognized by
  `str_opt_body_is_str` (String literal, String operand, format!,
  clone/trim/to_uppercase-like String methods, String variables/fields in the
  expression), `filter_map` body must be `Some(String)`/`None`/Option<String>
  expression; String-preserving adapters only as before (`rev`, `copied`,
  `cloned`, `filter`, `take`, `skip`, `take_while`, `skip_while`, `step_by`);
  `map`/`filter_map` to scalars go through the v2.974 scalar path; `collect`
  only annotated `Vec<String>`; `match` on String-result option chains remains
  outside; `and_then` and other closure result forms remain outside; lazy
  semantics: `map`/`filter_map` closures run only when `Tag==1` and not when a
  later `take(0)` blocks, `filter_map` with `None` sets `Tag=0`; `step_by(0)`
  traps even for `None`, `unwrap()` on no match traps `unreachable`. Regression
  `option_iter_string_map_filter_map_string_rustc_parity` = `65535 65535 1023
  1023 511 511`. 1213 tests, release fixpoint `c2 == c3` 26,719,469 B
  (c1 26,720,151; **118.0 s**; native 3,570 ms, guest1 56,537 ms,
  guest2 57,585 ms), selfhost `whole` 26,714,494 B, guest
  **219/1060/1,395 MiB** (peak 1,395 MiB, reserve 653 MiB), browser big ok
  (Chrome 159, gz 3.98 MB, compiler 25.5 MB), J5 454 / 9,514 ms / 1,395 MiB,
  J1 1280 tests / 24 suites, dashboard 1224 tests (1213/11), audit 240/240
  (614 skipped), dist 26,720,151 B (SHA `2c38bfa4…`), gate `--extended` ALL
  GREEN.
- **C10: Option<String>::iter() map/filter_map scalar chains (v2.974):**
  `o.iter()[adapter].map(|s| scalar)` and `filter_map(|s| Option<scalar>)`
  now work on local `Option<String>` variables with the known String-preserving
  adapters before/after (`rev`, `copied`, `cloned`, `filter`, `take`, `skip`,
  `take_while`, `skip_while`, `step_by`). `collect` produces an annotated
  `Vec<i32/i64/f32/f64/bool>` (also after `filter_map` and in
  `map->filter_map`/`filter_map->map` chains); the scalar terminals `next`,
  `last`, `min`, `max`, `find`, `position`, `rposition` and `find_map` return
  `Option<scalar>` (Option<i32> for position/rposition, Some(0) on match) and
  work with the usual Option methods/predicates. Examples: f1 `131071`, f2
  `32767`, f3 `511`. `opt_iter_chain_option_temp` (2,538, +39) accepts String
  roots when at least one `map`/`filter_map` stage is present (otherwise the
  String path continues). New helper `opt_iter_cur_item` (28) builds the
  current item either as String pair (`single: false`, `Ty::Str`, 2 slots,
  `CompositeId::Str`) or scalar. Initialization loads tag/ptr/len from the
  `Option<String>` root into two contiguous slots; String-preserving stages
  before bind the String parameter; `map`/`filter_map` set `cur_str=false` and
  yield scalar values (with existing scalar gating/blocked_after logic); the
  existing scalar stages and terminals apply afterwards. If `cur_str` is still
  true at the end (no scalar conversion), `Ok(false)` is returned and the
  String path handles it. Limits: root local `Option<String>` variable;
  `map`/`filter_map` must yield scalar (String result of `map`/`filter_map`
  remains outside); `collect` only annotated `Vec<scalar>` (not unannotated,
  not `Vec<String>` via map); scalar terminals only after a scalar-converting
  stage; `position`/`rposition` with String root without map only via the
  existing String helper (filter combinations for rposition are a subset
  extension, rustc requires ExactSizeIterator); `Vec<String>` collect/
  `position`/`rposition` without map as in v2.973; `match` expressions on
  scalar options work, `match` on String-result option chains remains outside.
  Lazy semantics as before: `map`/`filter_map` closures do not run for None,
  after filter false or when a later `take(0)` blocks; `unwrap()` on no match
  traps `unreachable`, `step_by(0)` traps even for `None`. Regression
  `option_iter_string_scalar_collect_rustc_parity` = `131071 131071 32767
  32767 511 511`. 1212 tests, release fixpoint `c2 == c3` 26,670,921 B
  (c1 26,671,603; **118.7 s**; native 3,221 ms, guest1 57,231 ms,
  guest2 57,858 ms), selfhost `whole` 26,665,946 B, guest
  **218/1057/1,392 MiB** (peak 1,392 MiB, reserve 656 MiB), browser big ok
  (Chrome 159, gz 3.97 MB, compiler 25.4 MB), J5 454 / 9,646 ms / 1,392
  MiB, J1 1279 tests / 24 suites, dashboard 1223 tests (1212/11), audit
  240/240 (613 skipped), dist 26,671,603 B (SHA `823a0441…`), gate
  `--extended` ALL GREEN.
- **C10: Option<String>::iter() collect (Vec<String>) and position/rposition (v2.973):**
  `collect` on an `Option<String>` root with String-preserving adapters (`rev`,
  `copied`, `cloned`, `filter`, `take`, `skip`, `take_while`, `skip_while`,
  `step_by`) now produces an annotated `Vec<String>` (0 or 1 element). In
  addition, `position`/`rposition` with a predicate closure over the same root
  and adapters return `Option<usize>` (represented as subset Option<i32>,
  Some(0) on match, else None). Both work with `is_some`/`is_none`/
  `is_some_and`/`is_none_or`/`unwrap_or`/`if let`/`match` expressions; the
  `Vec<String>` supports `len`/`is_empty`/index/`as_str` comparisons. Examples:
  f1 `4095`, f2 `178189`, f3 `991`. New helper `opt_iter_str_collect_info`
  (60) recognizes the collect case; `check_let_vec` (7,730, +195) builds the
  Vec with capacity 1 and pushes via `VecPushStr` only when `Tag==1`. New
  helper `opt_iter_str_position_temp` (202) evaluates `position`/`rposition`
  as Option<i32> (tag + zero payload). `opt_str_iter_chain_parts` (1,100, +3)
  accepts the terminals `position`/`rposition` (closure with String
  parameter, tag=0 on false) and `collect` (item pass-through).
  `opt_iter_chain_option_temp` (2,499, +5) routes String roots with
  `position`/`rposition` to the new helper. `infer_matchcall_scalar_opt`
  (140) adds `opt_iter_chain_is_next` as an extra condition so
  `match o.iter().position/rposition(..)` works too. Limits: root local
  `Option<String>` variable; adapters as in v2.972; `collect` only for
  annotated `Vec<String>` (not `Vec<i32>` after `map(|s| scalar)`, not
  unannotated); `position`/`rposition` only String-preserving chains without
  `map`/`filter_map`; rustc requires ExactSizeIterator for `rposition` (filter
  combinations are a subset extension, the parity regression uses rustc-valid
  chains); `match` on String-result option chains (`find`/`next`/`min`)
  remains outside; scalar `count`/`sum`/`any`/`all`/`fold` and
  `map(|s| scalar)` aggregates already work. `unwrap()` on no match traps
  `unreachable`, `step_by(0)` traps even for `None`. Regression
  `option_iter_string_collect_position_rustc_parity` = `4095 4095 178189
  178189 991 991`. 1211 tests, release fixpoint `c2 == c3` 26,665,049 B
  (c1 26,665,731; **115.1 s**; native 3,499 ms, guest1 53,091 ms,
  guest2 58,161 ms), selfhost `whole` 26,660,074 B, guest
  **218/1057/1,392 MiB** (peak 1,392 MiB, reserve 656 MiB), browser big ok
  (Chrome 159, gz 3.97 MB, compiler 25.4 MB), J5 454 / 9,981 ms / 1,392
  MiB, J1 1278 tests / 24 suites, dashboard 1222 tests (1211/11), audit
  240/240 (612 skipped), dist 26,665,731 B (SHA `924320e3…`), gate
  `--extended` ALL GREEN.
- **C10: Option<String>::iter() with next/last/find/min/max after adapters (v2.972):**
  `o.iter()[adapter].next()/last()/find(..)/min()/max()` now works for local
  `Option<String>` variables with the String-preserving adapters `rev`,
  `copied`, `cloned`, `filter`, `take`, `skip`, `take_while`, `skip_while` and
  `step_by`. Results are `Option<String>` and work directly with `is_some`/
  `is_none`/`is_some_and`/`is_none_or`/`unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_default`/`unwrap_or_else`/`map`/`filter`/`and_then`/`or_else`/
  `if let Some(..)` and `Some(String)`/`None` comparisons. Examples: f1
  `8191`, f2 `32767`, f3 `4031`, f4 `511`, f5 `31`. New helper
  `opt_iter_str_chain_info` (68) recognizes the chain (terminals
  `next`/`last`/`find`/`min`/`max`, root local `Option<String>` variable,
  String-preserving adapters only); new helper `opt_str_iter_chain_parts`
  (1,097) evaluates it to a `(tag, ptr, len)` triple. `str_opt_chain_src`
  (411) recognizes the chains in addition to the parser-collapsed
  `o.first()`/`o.last()` forms; `opt_str_chain_parts` (6,307, +49) dispatches
  to the new helper. All existing `Option<String>` consumers thus work
  automatically. Lazy semantics match scalar `Option::iter`: `filter`/
  `take_while`/`skip_while` closures run only when `Tag==1` and not when a
  later `take(0)` blocks; `take(0)` and `skip(1)` set `Tag=0`; `step_by`
  arguments are evaluated eagerly in chain order and `step_by(0)` traps (even
  for `None`); the `find` closure runs only when `Tag==1`. Limits: root only
  local `Option<String>` variable; adapters only `rev`/`copied`/`cloned`/
  `filter`/`take`/`skip`/`take_while`/`skip_while`/`step_by`; terminals only
  `next`/`last`/`find`/`min`/`max` (String-preserving). `map`/`filter_map` in
  String-result chains, `position`/`rposition`/`find_map` with String root
  and `collect` after String root remain outside (scalar `count`/`sum`/`any`/
  `all`/`fold` and `map(|s| scalar)` aggregates already work). `copied` is an
  identity on String in the subset but invalid rustc because String is not
  `Copy` (the parity regression avoids it). `o.iter().next()`/`last()` without
  adapters collapse in the parser to `o.first()`/`o.last()`, which is
  semantically identical for the 0/1 iterator. `unwrap` on a filtered/None
  result traps `unreachable`, `step_by(0)` traps even for `None`. Regression
  `option_iter_string_chains_rustc_parity` = `8191 8191 32767 32767 4031 4031
  511 511 31 31`. 1210 tests, release fixpoint `c2 == c3` 26,641,746 B
  (c1 26,642,428; **118.7 s**; native 3,372 ms, guest1 57,867 ms,
  guest2 57,182 ms), selfhost `whole` 26,636,771 B, guest
  **218/1056/1,391 MiB** (peak 1,391 MiB, reserve 657 MiB), browser big ok
  (Chrome 159, gz 3.96 MB, compiler 25.4 MB), J5 454 / 10,029 ms / 1,391
  MiB, J1 1277 tests / 24 suites, dashboard 1221 tests (1210/11), audit
  240/240 (611 skipped), dist 26,642,428 B (SHA `49fbe5c4…`), gate
  `--extended` ALL GREEN.
- **D2: scalar keys for HashMap/BTreeMap/HashSet/BTreeSet (v2.971):**
  `HashMap<K,V>`, `BTreeMap<K,V>`, `HashSet<K>` and `BTreeSet<K>` now accept
  `i32`/`u32`/`usize`/`isize`, `i64`/`u64` and `bool` keys; `String`/`str` is
  unchanged. Supported are `insert`, `contains`/`contains_key`, `remove`,
  `len`, `is_empty`, `get`/`get_mut` (map), `entry` with
  `or_insert`/`or_insert_with`/`or_default`/`and_modify`, iteration via `iter`,
  `keys`, `values`, `for` loops over `(k,v)`/`keys()`/`values()`,
  `iter().next()/last()`, `keys().next()/last()`, `values().next()/last()`,
  `first()`/`last()` on sets, `clone`/`==`/`!=`, and map fields in structs.
  Examples: sets f1 `63`, f2 `32905398`, f3 `521070`, f4 `10113`, f5 `63`;
  maps f1 `2045`, f2 `4683`, f3 `127`, f4 `511`, f5 `111`, f6 `31`, f7 at
  n=5 `1007`. Parser: `parse_hm_tail` (135, +25) and `parse_hs_tail` (110,
  +49) accept the new key types and assign synthetic names with a tag
  (`__hm_k32_i32`, `__hm_k64_String`, `__hm_kb_bool`, `__bt_k32_i32`,
  `__hs_i32`, `__bs_bool`; String keys keep `__hm_<V>`/`__bt_<V>`/`__hs`/
  `__bs`). `expand_hm_entries` (460, +28) decodes the tag and builds the
  `__k` field with `Ty::I32`/`Ty::I64`/`Ty::Bool`/`Ty::Str`. Typecheck:
  `HmLayout` carries `kstr`/`kty` (`hm_layout` 73, +3). New helpers
  `hm_key_tv` (117), `hm_key_elems` (26) and `is_hm_first_scalar_expr` (32)
  encapsulate key type checking, String pair vs. scalar value and entry
  elements. `hm_find_key_tv` (304, +21) compares scalar keys via `LoadAt` +
  `BinOp::Eq`, String keys still via `str_eq`. `hm_sort_stmts` (571, +69)
  sorts BTree keys scalar (`>`), bool (`true > false`) or String
  (`str_cmp`). Generalized: `hm_entry_sid` (50, +12), `is_hs_kind` (38,
  +12), `is_bt_kind` (36, +6), `hm_iflet_mut_vec` (1174, -6),
  `iflet_opt_kv_next` (404, +7), `iflet_opt_map_first` (619, +24),
  `hm_get_opt_temp_ex` (207, +2), `hm_mut_opt_temp` (672, +3),
  `hm_mut_str_opt_parts` (773, +3), `hm_iter_parts` (173, +16),
  `check_for_hm` (937, +13), `entry_default` (174, +2), `entry_or_insert`
  (452, +2), `entry_commit` (504, +3), `infer_methodcall` (12953, -2),
  `infer_chain` (14704, +2) and `opt_method_temp` (2195, +137:
  `first`/`last` for scalar sets as Option<scalar>, BTree sorted first;
  detector wired into `infer_matchcall_scalar_opt` 140). Further small
  deltas via layout/name paths: `entry_bind_target` 109 (+2),
  `entry_str_chain` 120 (+4), `infer_map_map_sum` 344 (+2),
  `infer_map_values_sum` 142 (+2), `str_opt_chain_src` 411 (+4),
  `opt_str_chain_parts` 6258 (+2). Limits: keys only `String`/`str`,
  `i32`/`u32`/`usize`/`isize` (as i32), `i64`/`u64` (as i64) and `bool`;
  `f32`/`f64`/structs/enums as keys rejected. BTree scalar ordering is
  signed (u32/u64 above the sign boundary not unsigned); hash containers
  remain Vec-backed (O(n) scan/shift). `get`/`remove`/`contains_key`/
  `contains` take the key by value in the subset (rustc requires `&k`; the
  parity regression uses rustc-valid `&k` forms). `get_mut` on map fields
  remains limited; `entry` only scalar/String values as before. Regressions
  `set_scalar_keys_rustc_parity` = `63 63 32905398 32905398 521070 521070
  10113 10113 63 63` and `map_scalar_keys_rustc_parity` = `2045 2045 4683
  4683 127 127 511 511 111 111 31 31 1023 1007`. 1209 tests, release fixpoint
  `c2 == c3` 26,589,329 B (c1 26,590,011; **97.6 s**; native 2,982 ms,
  guest1 46,490 ms, guest2 47,806 ms), selfhost `whole` 26,584,354 B, guest
  **218/1053/1,388 MiB** (peak 1,388 MiB, reserve 660 MiB), browser big ok
  (Chrome 159, gz 3.96 MB, compiler 25.4 MB), J5 454 / 9,423 ms / 1,388
  MiB, J1 1276 tests / 24 suites, dashboard 1220 tests (1209/11), audit
  240/240 (610 skipped), dist 26,590,011 B (SHA `84ee84bf…`), gate
  `--extended` ALL GREEN.
- **D1: extra integer methods (v2.970):**
  New i32/i64 methods: `count_zeros`, `leading_ones`, `trailing_ones` (bit
  loops like count_ones/leading_zeros/trailing_zeros, result i32), `ilog2`/
  `ilog10` (loops with trap on <=0, result i32), `isqrt` (binary search via
  `mid <= x / mid`, trap on negative, result rt), `next_power_of_two`
  (unsigned bit-pattern semantics via u32/u64 casts: 0/1 -> 1, highest bit
  exact, overflow/negative bit patterns beyond 0x8000.. -> trap) and
  `checked_next_power_of_two` (Option<rt>: overflow condition
  `(x < 0 && x != MIN)` -> None, else Some(next power); incl. 0x80000000/
  0x8000000000000000), `midpoint` (exact rustc formula: mixed signs
  `(a+b)/2` truncating, same signs shift/XOR formula without overflow;
  i32/i64 extremes -> 0), `abs_diff` (i32/i64 `|a-b|` in two's complement
  bit pattern incl. MIN/MAX -> -1 as i32/i64). `Duration::abs_diff` remains
  for marked Duration variables (dispatch guard `is_dur_var`). Examples: f1
  `261737`, f2 `61449`, f3 `16448`, f4 `20971527`, f5 `524268`, f6 `4125`
  (n=5: `124491 59278 14856 20963648 521844 2077`). New helper
  `int_method_extra` (1,250) with `int_next_power_slot` (200), called from
  `infer_methodcall_single` (4,698, +21); the method names are also in the
  `numm` list in `infer_chain` (14,702, +16) for literal/expression
  receivers. `checked_next_power_of_two` is wired into `opt_method_temp`
  (2,058, +74), `is_int_checked_expr` (47, +2), `try_let_checked_opt` (216,
  +52) and the if-let/let detectors in `check_stmt` (1,186, +2) and
  `check_let_opt` (3,771, +2). Limits: `next_power_of_two`/
  `checked_next_power_of_two` follow unsigned bit-pattern semantics of
  u32/u64 (carried as i32/i64 in the subset; negative bit patterns other
  than MIN count as overflow); `ilog2`/`ilog10` and `isqrt` trap on invalid
  receivers (<=0 resp. <0); `abs_diff` uses signed comparison in the bit
  pattern (i32/i64 values incl. MIN/MAX; u32/u64 values above 0x8000.. not
  distinguished as unsigned); `midpoint` is exact rustc-1.100-identical
  (truncates for mixed signs, same signs overflow-free); receivers must be
  i32/i64 (or u32/u64); `u128`/`i128` and array byte methods remain
  outside. Hot frames: `opt_method_temp` **2,058 (+74)**,
  `try_let_checked_opt` **216 (+52)**, `infer_methodcall_single` **4,698
  (+21)**, `infer_chain` **14,702 (+16)**, `infer_methodcall` **12,955
  (+2)**, `check_stmt` **1,186 (+2)**, `check_let_opt` **3,771 (+2)**,
  `is_int_checked_expr` **47 (+2)**, new helpers `int_method_extra` 1,250
  and `int_next_power_slot` 200; unchanged: `infer_call` 9,919,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_let_unnannotated`
  3,817, `emit_position_scan` 1,477, `opt_iter_chain_option_temp` 2,494,
  `opt_iter_eval_stages` 1,566, `opt_iter_adapters_eval` 602,
  `opt_iter_peel_chain` 220, `opt_iter_chain_is_next` 54,
  `try_let_scalar_opt_temp` 256, `check_let_vec` 7,535,
  `opt_iter_filter_map_eval` 96, `opt_materialize_scalar` 426. Regression
  `int_extra_methods_rustc_parity` = `261737 124491 61449 59278 16448 14856
  20971527 20963648 524268 521844 4125 2077`. 1207 tests, release fixpoint
  `c2 == c3` 26,561,787 B (c1 26,562,469; **99.9 s**; native 2,931 ms,
  guest1 47,447 ms, guest2 49,263 ms), selfhost `whole` 26,556,812 B, guest
  **217/1052/1,386 MiB** (peak 1,386 MiB, reserve 662 MiB), browser big ok
  (Chrome 159, gz 3.95 MB, compiler 25.3 MB), J5 454 / 9,606 ms / 1,386
  MiB, J1 1274 tests / 24 suites, dashboard 1218 tests (1207/11), audit
  240/240 (608 skipped), dist 26,562,469 B (SHA `18e3e713…`), gate
  `--extended` ALL GREEN.
- **C10: Option::iter take_while/skip_while/step_by/rposition after adapters (v2.969):**
  `o.iter()[adapter].take_while(|x| ..)` keeps the item only if the predicate
  returns true; on false the item is dropped (None), the predicate runs only
  for a present item and not when a later `take(0)` stage blocks.
  `skip_while(|x| ..)` drops the item if the predicate is true and keeps it on
  false; likewise no call for None or later `take(0)` blocking. `step_by(k)`
  is identity for the 0/1 iterator (k>=1); the argument is evaluated eagerly
  in chain order and `step_by(0)` traps like rustc (`assertion failed: step !=
  0`, at construction even for None). `rposition(|x| ..)` yields `Option<usize>`
  like `position` for the 0/1 iterator (Some(0) if an item is present and the
  predicate returns true, else None). All four combine with
  `map`/`filter`/`filter_map`/`rev`/`copied`/`cloned`/`take`/`skip` and all
  option/aggregate terminals (next/last/min/max/find/position/rposition/
  find_map/collect/sum/count/any/all/fold). Examples: f1 `33586`, f2
  `6610805`, f3 `111104151`, f4 `16840`, f5 `2271`, f6 `4095`.
  `opt_iter_peel_chain` (220, +8) allows `take_while`/`skip_while`/`step_by`
  as stages and `rposition` as terminal. `opt_iter_adapters_eval` (602, +54)
  includes `step_by` in eager argument evaluation and emits a trap for
  step==0 (`Unreachable` in an If), leaving `rposition` to the option path.
  `opt_iter_eval_stages` (1,566, +384) handles `take_while`/`skip_while` as
  bool predicate stages with `blocked_after` OR over later take slots: closure
  pre runs only under `!blocked`, the rest result only on matching predicate
  (take_while true, skip_while false), else default (`0`/false/fold acc);
  `step_by` is identity. `opt_iter_chain_option_temp` (2,494, +365) analog
  with tag gating: guard = `Tag==1 && !blocked_after`, take_while sets `Tag=0`
  on `!pred`, skip_while sets `Tag=0` on `pred`, step_by is identity; the
  `find`/`position` branch also covers `rposition` (result tag 1/0 + zero
  payload, Option<usize>). `opt_iter_chain_is_next` (54, +2),
  `opt_method_temp` (1,984, +2), `check_stmt` (1,184, +2) and
  `try_let_scalar_opt_temp` (256, +2) detect `rposition`; `check_let_opt`
  (3,769) and `check_let_unnannotated` (3,817) unchanged. Limits: as before
  receiver local option variable with scalar payload (i32/i64/f32/f64/bool);
  `take_while`/`skip_while` only with 1-parameter closure and bool return;
  `step_by` with exactly one i32/usize argument, trap on 0; `rposition` yields
  Option<i32> (subset representation of Option<usize>); rustc requires
  ExactSizeIterator for `rposition` (Filter/FilterMap/SkipWhile/TakeWhile
  rejected); the option path supports these chains uniformly as an extension,
  the parity regression uses rustc-valid combinations (map/copied/rev/take/
  skip); String-/named-payload chains and `collect` limited to annotated
  Vec<scalar> remain as in v2.968. Hot frames: `opt_iter_eval_stages` **1,566
  (+384)**, `opt_iter_chain_option_temp` **2,494 (+365)**,
  `opt_iter_adapters_eval` **602 (+54)**, `opt_iter_peel_chain` **220 (+8)**,
  `opt_iter_chain_is_next` **54 (+2)**, `opt_method_temp` **1,984 (+2)**,
  `check_stmt` **1,184 (+2)**, `try_let_scalar_opt_temp` **256 (+2)**;
  unchanged: `infer_chain` 14,686, `infer_call` 9,919, `infer_methodcall`
  12,953, `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_let_opt`
  3,769, `check_let_unnannotated` 3,817, `emit_position_scan` 1,477,
  `opt_iter_filter_map_eval` 96, `opt_materialize_scalar` 426,
  `check_let_vec` 7,535, `opt_iter_closure_eval` 215,
  `opt_iter_closure2_eval` 228, `check_for_option_iter` 236, `check_for_iter`
  5,059. Regression `option_iter_take_skip_while_step_rposition_rustc_parity` =
  `33586 33586 6610805 6610805 111104151 111104151 16840 16840 2271 2271 4095
  4095`. 1206 tests, release fixpoint `c2 == c3` 26,478,880 B (c1 26,479,562;
  **68.5 s**; native 2,596 ms, guest1 32,283 ms, guest2 33,318 ms), selfhost
  `whole` 26,473,905 B, guest **216/1047/1,381 MiB** (peak 1,381 MiB, reserve
  667 MiB), browser big ok (Chrome 159, gz 3.93 MB, compiler 25.3 MB), J5 454
  / 9,048 ms / 1,381 MiB, J1 1273 tests / 24 suites, dashboard 1217 tests
  (1206/11), audit 240/240 (607 skipped), dist 26,479,562 B (SHA
  `44d17ec3…`), gate `--extended` ALL GREEN.
- **C10: Option::iter filter_map after adapters (v2.968):**
  `filter_map` is now usable as a stage in option iterator chains:
  `o.iter()[adapter].filter_map(|x| ..)` with `Some(v)`/`None`/if branches/
  block bodies (scalar payloads i32/i64/f32/f64/bool). For the 0/1 iterator
  the closure runs exactly once when an element is present (`Some(v)`
  replaces the item by `v` and allows a type change, `None` filters it out);
  for None, filter-false, `take(0)` or `skip(1)` it is not called and
  downstream closures/terminals are skipped. Combinable with `next`/`last`/
  `min`/`max`/`find`/`position`/`find_map`/`collect` (annotated
  `Vec<scalar>`) as well as `sum`/`count`/`any`/`all`/`fold` and further
  `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip` stages. Examples: f1
  `545`, f2 `16863`, f3 `1727`, f4 `3227`, f5 `63`, f6 `127`.
  `opt_iter_peel_chain` (212, +2) allows `filter_map` as stage; new helper
  `opt_iter_filter_map_eval` (96) binds the 1-parameter closure parameter
  at the item slot and evaluates the body via
  `opt_materialize_scalar(&body_ast, None, ...)` in an isolated pending
  window (`take_pending_from`), expects `Option<scalar>` and returns
  `OptIterFM { pre, tag, val, ty }`. `opt_iter_chain_option_temp` (2,129,
  +307) and `opt_iter_eval_stages` (1,182, +354) treat `filter_map` as a
  stage with type change (`Some` sets a new item temp slot, `None` sets
  tag=0 and skips the rest); blocked_after OR over later take slots gates
  the closure in both paths, eager take/skip arguments and inner map/filter
  closures keep their order. Limits: `filter_map` result scalar
  (i32/i64/f32/f64/bool); closure exactly 1 parameter; pure `None` closure
  without a Some branch defaults to `Option<i32>`; receiver local option
  variable with scalar payload; String-/named-payload chains remain
  outside; `collect` limited to annotated `Vec<scalar>`; blocked_after
  gating for `take(0)` applies to the new `filter_map` stage in
  `opt_iter_eval_stages` (existing `map`/`filter` stages keep prior
  behavior, in `opt_iter_chain_option_temp` blocked_after applies to all
  closure stages). Hot frames: `opt_iter_chain_option_temp` **2,129
  (+307)**, `opt_iter_eval_stages` **1,182 (+354)**, new helper
  `opt_iter_filter_map_eval` 96, `opt_iter_peel_chain` **212 (+2)**;
  unchanged: `infer_chain` 14,686, `infer_call` 9,919, `infer_methodcall`
  12,953, `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `opt_method_temp`
  1,982, `check_let_opt` 3,769, `check_stmt` 1,182,
  `check_let_unnannotated` 3,817, `emit_position_scan` 1,477,
  `opt_iter_adapters_eval` 548, `opt_iter_chain_is_next` 52,
  `try_let_scalar_opt_temp` 254, `opt_materialize_scalar` 426,
  `check_let_vec` 7,535, `opt_iter_closure_eval` 215,
  `opt_iter_closure2_eval` 228, `check_for_option_iter` 236,
  `check_for_iter` 5,059. Regression `option_iter_filter_map_rustc_parity`
  = `545 545 16863 16863 1727 1727 3227 3227 63 63 127 127`. 1205 tests,
  release fixpoint `c2 == c3` 26,449,107 B (c1 26,449,789; **96.1 s**;
  native 3,428 ms, guest1 46,285 ms, guest2 45,943 ms), selfhost `whole`
  26,444,132 B, guest **216/1045/1,379 MiB** (peak 1,379 MiB, reserve
  669 MiB), browser big ok (Chrome 159, gz 3.92 MB, compiler 25.2 MB), J5
  454 / 8,738 ms / 1,379 MiB, J1 1272 tests / 24 suites, dashboard 1216
  tests (1205/11), audit 240/240 (606 skipped), dist 26,449,789 B (SHA
  `30b774a2…`), gate `--extended` ALL GREEN.
- **C10: Option::iter find_map after adapters (v2.967):**
  `o.iter()[adapter].find_map(|x| ..)` yields `Option<Y>` for scalar results
  (i32/i64/f32/f64/bool); the closure returns `Some(v)`/`None`, conditional
  if branches or block bodies with statements/captures, and runs exactly
  once when an element is present after the adapters (no call and no side
  effects for None, filter-false, `take(0)` or `skip(1)`). `Some(v)` yields
  Some(v), `None` yields None; usable with option terminals (`unwrap_or`,
  `is_some`, `is_none`, `if let Some`), annotated/unannotated option locals
  and `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip` adapters.
  Examples: f1 `10991`, f2 `7125111`, f3 `111127`, f4 `511`.
  `opt_iter_peel_chain` (210, +2) accepts `find_map`;
  `opt_iter_adapters_eval` (548, +2) leaves it to the option path;
  `opt_iter_chain_option_temp` (1,822, +224) requires exactly 1 closure
  argument, binds the parameter via `opt_iter_bind_param` at the item slot
  and evaluates the body via `opt_materialize_scalar(&body_ast, None, ...)`
  in an isolated pending window (`take_pending_from`);
  `opt_materialize_scalar` (426, unchanged) covers `Some(expr)`, `None`,
  if/block bodies, option locals and `opt_method_temp` chains. The result
  type must be scalar (otherwise German message); result tag/payload slots
  start at 0 and are set in an `If(Tag == 1)` from bpre + `rtag = btag` +
  `rval = bval`. `opt_iter_chain_is_next` (52, +2) detects find_map;
  `opt_method_temp` (1,982, +2) accepts it with 1 argument in the chain
  branch; `check_stmt` (1,182, +2), `check_let_opt` (3,769, +2),
  `check_let_unnannotated` (3,817, +2) and `try_let_scalar_opt_temp`
  (254, +2) accept it. Limits: `find_map` result scalar; closure exactly 1
  parameter; pure `None` closure without a Some branch defaults to
  `Option<i32>` (typed None-only cases outside; tests use Some
  branch/condition); `filter_map` not supported; receiver local option
  variable with scalar payload and adapter chains
  `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip`; String-/named-payload
  find-map chains outside; `collect` remains limited to annotated
  `Vec<scalar>`. Hot frames: `opt_iter_chain_option_temp` **1,822 (+224)**,
  `check_stmt` **1,182 (+2)**, `check_let_opt` **3,769 (+2)**,
  `check_let_unnannotated` **3,817 (+2)**, `opt_method_temp` **1,982
  (+2)**, `try_let_scalar_opt_temp` **254 (+2)**, `opt_iter_peel_chain`
  **210 (+2)**, `opt_iter_adapters_eval` **548 (+2)**,
  `opt_iter_chain_is_next` **52 (+2)**, `opt_materialize_scalar` 426
  unchanged; unchanged: `infer_chain` 14,686, `infer_call` 9,919,
  `infer_methodcall` 12,953, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `emit_position_scan` 1,477, `check_let_vec` 7,535, `opt_iter_eval_stages`
  828, `opt_iter_closure_eval` 215, `opt_iter_closure2_eval` 228,
  `check_for_option_iter` 236, `check_for_iter` 5,059. Regression
  `option_iter_find_map_rustc_parity` = `10991 10991 7125111 7125111
  111127 111127 511 511`. 1204 tests, release fixpoint `c2 == c3`
  26,416,574 B (c1 26,417,256; **102.8 s**; native 3,424 ms, guest1
  50,211 ms, guest2 48,915 ms), selfhost `whole` 26,411,599 B, guest
  **216/1043/1,377 MiB** (peak 1,377 MiB, reserve 671 MiB), browser big ok
  (Chrome 159, gz 3.92 MB, compiler 25.2 MB), J5 454 / 9,073 ms / 1,377
  MiB, J1 1271 tests / 24 suites, dashboard 1215 tests (1204/11), audit
  240/240 (605 skipped), dist 26,417,256 B (SHA `c14b4833…`), gate
  `--extended` ALL GREEN.
- **C10: Option::iter comparator min/max after adapters (v2.966):**
  `o.iter()[adapter].min_by(|a, b| ..)` and `.max_by(..)` accept a
  2-parameter comparator closure returning Ordering; for the 0/1 iterator
  the comparator is never called (as in rustc) while the body is still
  type-checked. `o.iter()[adapter].min_by_key(|x| ..)` and `.max_by_key(..)`
  accept a 1-parameter key closure with Ord key (i32/i64/bool; floats are
  rejected with a German message) and run exactly once when an element is
  present after the adapters (no call for None, filter-false, `take(0)` or
  `skip(1)`); side effects/counters match rustc. The result is `Option<Item>`
  like `min`/`max` (Some/None, option terminals, annotated/unannotated
  locals, `if let Some`). Examples: f1 `987`, f2 `987`, f3 `151610`, f4 `63`,
  f5 `11111511`.
  `opt_iter_peel_chain` (208, +8) accepts the four terminals;
  `opt_iter_adapters_eval` (546, +8) leaves them to the option path;
  `opt_iter_chain_option_temp` (1,598, +375) requires exactly 1 closure
  argument and type-checks `min_by`/`max_by` with 2 parameters bound to the
  item slot (Ordering = I32 expected; generated statements are discarded
  because the comparator never executes) or evaluates `min_by_key`/`max_by_key`
  via `opt_iter_closure_eval` gated by `Tag == 1` into a key temp slot (key
  type i32/i64/bool). `opt_iter_chain_is_next` (50, +8) detects the four
  terminals; `opt_method_temp` (1,980, +14) accepts them with 1 argument in
  the chain branch; `check_let_opt` (3,767, +8), `check_let_unnannotated`
  (3,815, +8) and `try_let_scalar_opt_temp` (252, +8) accept them; `check_stmt`
  stays 1,180 unchanged (candidate check combined). Limits: comparator
  closures are only type-checked, not executed (0/1 iterator semantics;
  `min_by`/`max_by` side effects therefore 0 calls like rustc); key closure
  only for i32/i64/bool (floats not Ord); no `.cmp` on bool (subset method
  binding); Option::iter yields values instead of references (tests use
  `map`/`copied` for rustc-conforming closure forms); receiver local option
  variable with scalar payload and adapter chains
  `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip`; `find_map`/`rposition`/
  String- or named-payload find chains remain outside; `collect` remains
  limited to annotated `Vec<scalar>`. Hot frames:
  `opt_iter_chain_option_temp` **1,598 (+375)**, `opt_method_temp` **1,980
  (+14)**, `opt_iter_peel_chain` **208 (+8)**, `opt_iter_adapters_eval` **546
  (+8)**, `opt_iter_chain_is_next` **50 (+8)**, `check_let_opt` **3,767
  (+8)**, `check_let_unnannotated` **3,815 (+8)**, `try_let_scalar_opt_temp`
  **252 (+8)**; unchanged: `infer_chain` 14,686, `infer_call` 9,919,
  `infer_methodcall` 12,953, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `emit_position_scan` 1,477, `check_let_vec` 7,535, `check_stmt` 1,180,
  `opt_iter_eval_stages` 828, `opt_iter_closure_eval` 215,
  `opt_iter_closure2_eval` 228, `check_for_option_iter` 236, `check_for_iter`
  5,059. Regression `option_iter_comparator_minmax_rustc_parity` = `987 987
  987 987 151610 151610 63 63 11111511 11111511`. 1203 tests, release
  fixpoint `c2 == c3` 26,403,813 B (c1 26,404,495; **97.0 s**; native
  3,149 ms, guest1 47,622 ms, guest2 46,006 ms), selfhost `whole` 26,398,838
  B, guest **215/1043/1,376 MiB** (peak 1,376 MiB, reserve 672 MiB), browser
  big ok (Chrome 159, gz 3.92 MB, compiler 25.2 MB), J5 454 / 8,673 ms /
  1,376 MiB, J1 1270 tests / 24 suites, dashboard 1214 tests (1203/11),
  audit 240/240 (604 skipped), dist 26,404,495 B (SHA `96e55f31…`), gate
  `--extended` ALL GREEN.
- **C10: Option::iter position/find after adapters (v2.965):**
  `o.iter()[adapter].position(|x| ..)` yields `Option<usize>` (Some(0) if
  an element is present after the adapters and the predicate returns true,
  else None); `o.iter()[adapter].find(|x| ..)` yields `Option<Item>` (element
  value if present and predicate true, else None) for scalar payloads
  (i32/i64/f32/f64/bool) after `map`/`filter`/`rev`/`copied`/`cloned`/
  `take`/`skip` (also `into_iter`/`iter_mut`). Both are lazy like the
  adapter chains: `take(0)`, filter-false and `skip(1)` do not run the
  predicate, inner map/filter closures and eager take/skip arguments keep
  their semantics. Usable with option terminals (`unwrap_or`, `is_some`,
  `is_none`, `if let Some`), annotated/unannotated option locals;
  `Option<usize>` is carried as Option<i32> in the subset. Examples: f1
  `1381`, f2 `305`, f3 `1111127`, f4 `1023`, f5 `611226`.
  `opt_iter_peel_chain` (200, +4) accepts `find`/`position`;
  `opt_iter_adapters_eval` (538, +4) leaves them to the option path;
  `opt_iter_chain_option_temp` (1,223, +313) requires exactly 1 closure
  argument and evaluates the predicate closure after the adapter stages via
  `opt_iter_closure_eval` (bool expected), gated by `Tag == 1`: for `find`
  it sets `Tag = 0` if the predicate is false (payload otherwise kept); for
  `position` it allocates a result tag slot (1 if tag==1 and predicate true,
  else 0) plus zero i32 payload and output type i32.
  `opt_iter_chain_is_next` (42, +4) detects find/position; `opt_method_temp`
  (1,966, +10) accepts them with 1 argument in the chain branch;
  `check_stmt` (1,180, +3) combines the is_tp candidate check;
  `try_let_scalar_opt_temp` (244, +4) accepts find/position.
  `is_iter_find_expr` and `str_find_expr` exclude Option::iter find chains
  from the Vec/String find paths. Limits: `position`/`find` only on local
  option variables with scalar payload and adapter chains
  `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip`; predicate closure
  exactly 1 parameter and bool return; `Option<String>`/named payload find
  chains outside; no `find_map`, no `rposition`, no comparator min/max
  variants; value semantics of Option::iter (no reference semantics; tests
  use `map`/`copied` for rustc-conforming deref forms); `collect` remains
  limited to annotated `Vec<scalar>`. Hot frames:
  `opt_iter_chain_option_temp` **1,223 (+313)**, `opt_method_temp` **1,966
  (+10)**, `opt_iter_peel_chain` **200 (+4)**, `opt_iter_adapters_eval`
  **538 (+4)**, `opt_iter_chain_is_next` **42 (+4)**,
  `try_let_scalar_opt_temp` **244 (+4)**, `check_stmt` **1,180 (+3)**;
  unchanged: `infer_chain` 14,686, `infer_call` 9,919, `infer_methodcall`
  12,953, `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `emit_position_scan`
  1,477, `check_let_vec` 7,535, `check_let_opt` 3,759,
  `check_let_unnannotated` 3,807, `opt_iter_eval_stages` 828,
  `opt_iter_closure_eval` 215, `opt_iter_closure2_eval` 228,
  `check_for_option_iter` 236, `check_for_iter` 5,059. Regression
  `option_iter_position_find_rustc_parity` = `1381 1381 305 305 1111127
  1111127 1023 1023 611226 611226`. 1202 tests, release fixpoint
  `c2 == c3` 26,381,322 B (c1 26,382,004; **76.1 s**; native 2,697 ms,
  guest1 37,199 ms, guest2 36,022 ms), selfhost `whole` 26,376,347 B, guest
  **215/1042/1,375 MiB** (peak 1,375 MiB, reserve 673 MiB), browser big ok
  (Chrome 159, gz 3.91 MB, compiler 25.2 MB), J5 454 / 11,476 ms / 1,375
  MiB, J1 1269 tests / 24 suites, dashboard 1213 tests (1202/11), audit
  240/240 (603 skipped), dist 26,382,004 B (SHA `ae673584…`), gate
  `--extended` ALL GREEN.
- **C10: Option::iter collect/min/max after adapters (v2.964):**
  `let v: Vec<T> = o.iter()[adapter].collect()` collects the 0/1 element of
  the option iterator chain into a `Vec<scalar>` (i32/i64/f32/f64/bool)
  after `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip` (also
  `into_iter`/`iter_mut`); `Some`/empty filter yield 0 or 1 element and the
  Vec is usable normally afterwards (len/index/push/iter).
  `o.iter()[adapter].min()` and `.max()` yield the option value of the
  element (identical to next/last for the 0/1 iterator, including laziness:
  `take(0)` blocks inner map/filter closures, `skip(1)` runs them once and
  yields None, take/skip arguments eager) and work with all option terminals
  (`unwrap_or`, `unwrap`, `is_some`, `is_none`, `if let Some`,
  annotated/unannotated locals). Examples: f1 `2057`, f2 `31`, f3 `1127`, f4
  `121583`, f5 `10163`.
  `opt_iter_peel_chain` (196, +6) accepts `collect`/`min`/`max`;
  `opt_iter_adapters_eval` (534, +6) leaves them to the option path;
  `opt_iter_chain_option_temp` (910, +6) accepts the three terminals
  (min/max like next/last). `opt_iter_chain_is_next` (38, +4) additionally
  detects min/max for `check_stmt` (if let Some/else), `check_let_opt`
  (annotated option let), `check_let_unnannotated` and
  `try_let_scalar_opt_temp` (unannotated option let); `opt_method_temp`
  (1,956, +4) accepts min/max in the chain branch. New helper
  `opt_iter_chain_is_collect` (32) and hook in `check_let_vec` (7,535, +119):
  after evaluating the tag/payload temps (including eager take/skip
  arguments) `vec_construction` with capacity 1 is called and `VecPush` runs
  in an `If(tag == 1)`; payload type must match the `Vec<T>` annotation
  (otherwise German message `Option::iter().collect() liefert Vec<X>, aber
  Vec<Y> annotiert`). Limits: `collect` only with annotated `Vec<scalar>`
  (i32/i64/f32/f64/bool; `Vec<String>`/named structs and unannotated collect
  locals outside); element count 0 or 1; `min`/`max` only without comparator
  variants (`min_by`/`max_by`/`min_by_key`/`max_by_key` on Option::iter
  outside), `min`/`max` without `copied`/`map` follow the value semantics of
  Option::iter (no reference semantics); `position`/`find`/fold rest and
  `Vec<String>` payloads remain outside; receiver local option variable with
  scalar payload. Hot frames: `check_let_vec` **7,535 (+119)**,
  `opt_iter_chain_option_temp` **910 (+6)**, `opt_iter_peel_chain` **196
  (+6)**, `opt_iter_adapters_eval` **534 (+6)**, `opt_iter_chain_is_next`
  **38 (+4)**, `opt_method_temp` **1,956 (+4)**, `check_let_opt` **3,759
  (+4)**, `check_let_unnannotated` **3,807 (+4)**, `try_let_scalar_opt_temp`
  **240 (+4)**, new helper `opt_iter_chain_is_collect` 32; unchanged:
  `infer_chain` 14,686, `infer_call` 9,919, `infer_methodcall` 12,953,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `emit_position_scan` 1,477,
  `opt_iter_eval_stages` 828, `opt_iter_closure_eval` 215,
  `opt_iter_closure2_eval` 228, `check_for_option_iter` 236, `check_for_iter`
  5,059, `check_stmt` 1,177. Regression `option_iter_collect_min_max_rustc_parity`
  = `2057 2057 31 31 1127 1127 121583 121583 10163 10163`. 1201 tests,
  release fixpoint `c2 == c3` 26,364,137 B (c1 26,364,819; **79.2 s**;
  native 2,790 ms, guest1 40,254 ms, guest2 35,865 ms), selfhost `whole`
  26,359,162 B, guest **215/1041/1,374 MiB** (peak 1,374 MiB, reserve
  674 MiB), browser big ok (Chrome 159, gz 3.91 MB, compiler 25.1 MB), J5 454
  / 8,655 ms / 1,374 MiB, J1 1268 tests / 24 suites, dashboard 1212 tests
  (1201/11), audit 240/240 (602 skipped), dist 26,364,819 B (SHA
  `2a1838bb…`), gate `--extended` ALL GREEN.
- **C10: Option::iter next/last after adapters (v2.963):**
  `o.iter()[adapter].next()` and `.last()` (also `into_iter`/`iter_mut`) now
  yield the option value for scalar payloads (i32/i64/f32/f64/bool) with the
  adapters `map`/`filter`/`rev`/`copied`/`cloned`/`take`/`skip`. For the 0/1
  iterator next and last are identical; semantics are lazy as in rustc: for
  `None` or filter-false map/filter closures do not run, `take(0)` also
  blocks earlier inner map/filter closures (blocked_after), `skip(1)` runs
  inner map/filter closures exactly once and yields None, `skip(0)`/`take(1)`
  pass the item, `rev`/`copied`/`cloned` are identity; take/skip arguments
  are evaluated eagerly in chain order (also for None/filter-false). The
  option value is available to all existing option terminals: `unwrap_or`,
  `unwrap`, `expect`, `unwrap_or_default`, `unwrap_or_else` (lazy),
  `is_some`, `is_none`, `is_some_and`, `is_none_or`, `map_or`,
  `map_or_else`, and option `filter`/`map` after next/last; usable in
  expressions, annotated/unannotated `Option<scalar>` locals and
  `if let Some(x) = ...`/else. Examples: f1 `105435`, f2 `10013725`, f3
  `11801452`, f4 `12047`, f5 `1023`, f6 `12455`.
  `opt_iter_peel_chain` (190, +4) accepts `next`/`last` as terminal;
  `opt_iter_adapters_eval` (528, +4) leaves them to the new path. New helper
  `opt_iter_chain_option_temp` (904) builds the tag/payload temps as a
  statement sequence in `self.pending`: tag starts as the root tag, payload
  is loaded only when tag==1; map/filter closures run only when tag==1 and
  are blocked by later take(0) stages (`blocked_after` OR over later take
  slots), filter sets tag=0 on false, take/skip set tag according to rustc
  `n as usize` bits (0/nonzero), rev/copied/cloned are identity; the output
  payload is assigned only when tag==1 (None stays 0). `opt_method_temp`
  (1,952, +8) plugs in the helper so `opt_chain_finish` covers all option
  terminals unchanged. New helper `opt_iter_chain_is_next` (34) detects the
  chains for `check_stmt` (1,177, +19; if let Some/else via
  iflet_opt_take_pop), `check_let_opt` (3,755, +14; annotated let incl.
  payload type check), `check_let_unnannotated` (3,803, +2) and
  `try_let_scalar_opt_temp` (236, +2; unannotated let). Limits: receiver
  local option variable with scalar payload (`Option<String>`/struct/enum
  with adapter next/last outside; direct `iter().next()`/`last()` without
  adapters remain available for String/named from v2.959); map result
  scalar, filter bool; `collect`/`position`/`find`/`min`/`max`/`step_by`/
  `chain`/`zip` and `while let Some(x) = <chain>.next()` remain outside;
  further option terminals after next follow the existing scalar option
  path. Hot frames: `check_stmt` **1,177 (+19)**, `check_let_opt` **3,755
  (+14)**, `opt_method_temp` **1,952 (+8)**, `opt_iter_peel_chain` **190
  (+4)**, `opt_iter_adapters_eval` **528 (+4)**, `check_let_unnannotated`
  **3,803 (+2)**, `try_let_scalar_opt_temp` **236 (+2)**, new helpers
  `opt_iter_chain_option_temp` 904, `opt_iter_chain_is_next` 34; unchanged:
  `infer_chain` 14,686, `infer_call` 9,919, `infer_methodcall` 12,953,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `emit_position_scan` 1,477,
  `opt_iter_eval_stages` 828, `opt_iter_closure_eval` 215,
  `opt_iter_closure2_eval` 228, `check_for_option_iter` 236, `check_for_iter`
  5,059. Regression `option_iter_next_last_rustc_parity` = `105435 105435
  10013725 10013725 11801452 11801452 12047 12047 1023 1023 12455 12455`.
  1200 tests, release fixpoint `c2 == c3` 26,353,057 B (c1 26,353,739;
  **79.7 s**; native 2,740 ms, guest1 39,178 ms, guest2 37,499 ms), selfhost
  `whole` 26,348,082 B, guest **215/1041/1,374 MiB** (peak 1,374 MiB, reserve
  674 MiB), browser big ok (Chrome 159, gz 3.90 MB, compiler 25.1 MB), J5 454
  / 8,328 ms / 1,374 MiB, J1 1267 tests / 24 suites, dashboard 1211 tests
  (1200/11), audit 240/240 (601 skipped), dist 26,353,739 B (SHA
  `97d27a0e…`), gate `--extended` ALL GREEN.
- **C10: Option::iter take/skip adapters (v2.962):**
  The adapters `take` and `skip` now work on `Option::iter()` chains (also
  `into_iter`/`iter_mut`) and combine with
  `map`/`filter`/`rev`/`copied`/`cloned` and the terminals
  `sum`/`count`/`any`/`all`/`fold`. Arguments are evaluated eagerly in chain
  order (also for `None` or a failed filter, including side effects), exactly
  once; the 0/1-iterator semantics match rustc also for `n as usize` with
  negative i32 bits (`take(nonzero)` passes, `take(0)` empties; `skip(0)`
  passes, `skip(nonzero)` empties). Examples: f1 `15106`, f2
  `87630005`/`92140500`, f3 `121220010`, f4 `111132147`, f5 `3100659`.
  `opt_iter_peel_chain` (186, +4) accepts `take`/`skip`;
  `opt_iter_adapters_eval` (524, +129) evaluates the arguments of all
  take/skip stages eagerly in chain order in isolated pending windows and
  allocates one I32 temp slot per stage in `stage_slots` (before fold init
  evaluation); all eager statements (take/skip args and fold init) are placed
  in the always-true `TExpr::If` wrapper, so they run exactly once and
  independently of `self.pending`/block-closure flushes.
  `opt_iter_eval_stages` (828, +129) handles `take`/`skip` as a condition
  stage (`take`: `count != 0`, `skip`: `count == 0`) with the filter empty
  value (fold = current accumulator, else sum/count 0, any false, all true)
  and threads `stage_slots`. Limits: `take`/`skip` argument must be
  usize/i32 (cast `n as usize` treated as I32 bits; 0/1-iterator half-line
  semantics, no general step_by/chain/zip); other adapters/terminals as in
  v2.960/v2.961 (map result scalar, fold accumulator scalar,
  collect/position/find/min/max/next/last after adapters outside); receiver
  local option variable; closure exactly 1 or 2 parameters. Hot frames:
  `opt_iter_adapters_eval` **524 (+129)**, `opt_iter_eval_stages` **828
  (+129)**, `opt_iter_peel_chain` **186 (+4)**, `opt_iter_closure2_eval` 228
  unchanged; `infer_chain` 14,686 unchanged, others unchanged (9,919 /
  12,953 / 2,787 / 4,305 / 1,944 / 3,741 / 1,158 / 3,801 / 1,477).
  Regression `option_iter_take_skip_rustc_parity` = `15106 15106 87630005
  92140500 87630005 121220010 121220010 111132147 111132147 3100659 3100659
  15106 87630005 111132147`. 1199 tests, release fixpoint `c2 == c3`
  26,309,555 B (c1 26,310,237; **83.5 s**; native 2,817 ms, guest1 41,534 ms,
  guest2 38,898 ms), selfhost `whole` 26,304,580 B, guest
  **215/1038/1,371 MiB** (peak 1,371 MiB, reserve 677 MiB), browser big ok
  (Chrome 159, gz 3.90 MB, compiler 25.1 MB), J5 454 / 7,885 ms / 1,371 MiB,
  J1 1266 tests / 24 suites, dashboard 1210 tests (1199/11), audit 240/240
  (600 skipped), dist 26,310,237 B (SHA `3a54a26b…`), gate `--extended` ALL
  GREEN.
- **C10: Option::iter fold with adapters (v2.961):**
  Terminal `fold` now works on `Option::iter()` chains with the adapters
  `map`/`filter`/`rev`/`copied`/`cloned` (also `into_iter`/`iter_mut`). The
  initial value is evaluated eagerly and exactly once (also for `None` or an
  empty filter, including block-init side effects); the fold closure is lazy
  (no calls for `None` or filter-false). Accumulator scalar
  (i32/i64/f32/f64/bool), closure with 2 parameters (`acc`, Item), expression
  and block bodies with statements and captures; payloads scalar/String/named
  struct/enum. Examples: f1 `571055`, f2 `1111122`, f3 `7010`, f4 `181535560`,
  f5 `805906`, f6 `1171`, f7 `63`.
  `opt_iter_adapters_eval` (395, +163) validates `fold` as terminal with 2
  arguments, evaluates the init expression in an isolated pending window
  (`take_pending_from`), allocates the accumulator slot and wraps the result
  in an always-true `TExpr::If` with init statements + `Assign(acc, init)` as
  `then_block` (eager, independent of `self.pending` and block-closure
  `check_stmt` flushes). `opt_iter_eval_stages` (699, +118) threads
  `acc_slot`/`acc_ty`; the filter empty value for `fold` is the current
  accumulator, the terminal calls the new helper `opt_iter_closure2_eval`
  (228; binds parameter 0 as single at `acc_slot`, parameter 1 to the item,
  checks result type == `acc_ty`) and appends `Assign(acc, body)` to `pre`.
  `opt_iter_peel_chain` (182, +2) accepts `fold`. Limits: `fold` only with
  scalar accumulator (i32/i64/f32/f64/bool; String/struct/enum accumulator
  outside), closure exactly 2 parameters, body result must match accumulator
  type (block body with tail); `fold` only as terminal (not chained further),
  `collect`/`position`/`find`/`min`/`max`/`step_by`/`take`/`skip`/`chain`/
  `zip` and `next`/`last` after adapters remain outside; map result still
  scalar; receiver local option variable. Hot frames:
  `opt_iter_adapters_eval` **395 (+163)**, `opt_iter_eval_stages` **699
  (+118)**, new helper `opt_iter_closure2_eval` 228, `opt_iter_peel_chain`
  **182 (+2)**; `infer_chain` 14,686 unchanged, others unchanged (9,919 /
  12,953 / 2,787 / 4,305 / 1,944 / 3,741 / 1,158 / 3,801 / 1,477). Regression
  `option_iter_fold_rustc_parity` = `571055 571055 1111122 1111122 7010 7010
  181535560 181535560 805906 805906 1171 1171 63 63`. 1198 tests, release
  fixpoint `c2 == c3` 26,296,958 B (c1 26,297,640; **74.4 s**; native
  2,705 ms, guest1 35,327 ms, guest2 36,037 ms), selfhost `whole` 26,291,983
  B, guest **214/1038/1,370 MiB** (peak 1,370 MiB, reserve 678 MiB), browser
  big ok (Chrome 159, gz 3.90 MB, compiler 25.1 MB), J5 454 / 7,870 ms /
  1,370 MiB, J1 1265 tests / 24 suites, dashboard 1209 tests (1198/11),
  audit 240/240 (599 skipped), dist 26,297,640 B (SHA `4b854c9a…`), gate
  `--extended` ALL GREEN.
- **C10: Option::iter adapter chains (v2.960):**
  `o.iter().map(..).sum()`, `o.iter().filter(..).count()`, `o.iter().any(..)`,
  `o.iter().all(..)`, `.rev()`, `.copied()`, `.cloned()` and arbitrary
  nestings (`filter().map().sum()`, `map().filter().count()`,
  `map().any(..)`, `filter().filter().count()`) on local `Option` variables
  now work (also `into_iter`/`iter_mut`). The chains are lazy: for `None`
  or a failed filter the map/filter closures do not run (`all` on empty is
  true, `any` false, `sum`/`count` 0); block-body closures with statements
  and captures work. Payload types: scalar (i32/i64/f32/f64/bool), String,
  named struct/enum; map result scalar; `sum` for numeric items
  (i32/i64/f32/f64). Examples: f1 `101215610`, f2 `3801`, f3 `1011010`, f4
  `15`, f5 `100070`, f6 `74505187`, f7 `100020200`, f8 `311230100`.
  New hook `opt_iter_adapters_eval` at the start of `infer_chain` (14,686,
  +53) detects chains from local `Option` variables with terminal
  `sum`/`count`/`any`/`all`; `opt_iter_peel_chain` (180) peels the AST chain
  backwards and collects adapters, `opt_iter_root_item` (92) determines
  payload binding (scalar, String, named struct/enum), `opt_iter_bind_param`
  (31) binds the closure parameter (single or multi/Str/Struct/Enum),
  `opt_iter_closure_eval` (215) infers expression and block-body closures
  with pending/env isolation, `opt_iter_eval_stages` (581) builds the nested
  condition structure (`filter` -> `If(pred) { rest } else { empty terminal
  value }`, `map` -> temp slot + assign), `opt_iter_empty_val` (23) returns
  the empty value (sum 0, count 0, any false, all true). Everything runs in a
  `TExpr::If` on `Tag == 1`, so pending statements of closures execute only
  in the active branch. Limits: terminals `sum`/`count`/`any`/`all`;
  adapters `map`/`filter`/`rev`/`copied`/`cloned`; map result must be scalar
  (String/struct/enum as map result outside); `sum` only for numeric items
  (i32/i64/f32/f64); receiver must be a local option variable;
  Option<Vec>/Option<tuple> payloads outside; closure exactly 1 parameter
  (tuple/0/2 rejected), block body needs tail expression;
  `collect`/`fold`/`position`/`find`/`min`/`max`/`step_by`/`take`/`skip`/
  `chain`/`zip` and `next`/`last` after adapters remain outside; `count`
  without adapters stays the existing tag fast path. Hot frames:
  `infer_chain` **14,686 (+53)**, new helpers `opt_iter_eval_stages` 581,
  `opt_iter_adapters_eval` 232, `opt_iter_closure_eval` 215,
  `opt_iter_peel_chain` 180, `opt_iter_root_item` 92, `opt_iter_bind_param`
  31, `opt_iter_empty_val` 23; others unchanged (9,919 / 12,953 / 2,787 /
  4,305 / 1,944 / 3,741 / 1,158 / 3,801 / 1,477). Regression
  `option_iter_adapter_chain_rustc_parity` = `101215610 101215610 3801 3801
  1011010 1011010 15 15 100070 100070 74505187 74505187 100020200 100020200
  311230100 311230100`. 1197 tests, release fixpoint `c2 == c3` 26,271,651 B
  (c1 26,272,333; **81.4 s**; native 2,715 ms, guest1 38,323 ms, guest2
  39,982 ms), selfhost `whole` 26,266,676 B, guest **214/1037/1,369 MiB**
  (peak 1,369 MiB, reserve 679 MiB), browser big ok (Chrome 159, gz 3.89 MB,
  compiler 25.1 MB), J5 454 / 11,717 ms / 1,369 MiB, J1 1264 tests / 24
  suites, dashboard 1208 tests (1197/11), audit 240/240 (598 skipped), dist
  26,272,333 B (SHA `4258b724…`), gate `--extended` ALL GREEN.
- **C10: Option::iter for/count/next/last (v2.959):**
  `for x in o.iter()` and `for x in o.into_iter()` (also `iter_mut`) on local
  `Option` variables (scalar, String, named struct/enum) now work; the binding
  is the payload (`*x` on scalars as in the rustc example, field
  accesses/String methods on named/String, `match` on enum payloads),
  `break`/`continue` work. None options yield 0 iterations, Some exactly 1.
  `Option::iter().count()` returns the tag (0/1). Examples: f1 `-2605`, f2
  `367344`, f3 `5512`, f4 `55397`, f5 `324018`.
  `Option::iter().next()`/`.last()`: the parser collapse to `first`/`last` is
  treated as option identity in chains (`o.iter().next().unwrap_or(..)`,
  `is_some()`, `is_none()`, `is_some_and(..)`), in
  `if let Some(x) = o.iter().next()`/`last()` (rewritten to `Stmt::Match` with
  Some/wild arms in `check_stmt`), in annotated `let x: Option<T> = ...`
  (identity in `check_let_opt`) and unannotated `let x = ...` (synthetic
  annotated let in `check_let_unnannotated`, enum suffix mapping
  i32/i64/f32/f64/bool/String/named); Option<String> additionally via
  `is_opt_str_var_expr`/`opt_str_chain_parts`.
  New helper `opt_iter_var` (45 slots) detects `iter`/`into_iter`/`iter_mut`
  on `__opt_*` enum variables; new helper `check_for_option_iter` (236 slots)
  builds the while loop (index slot `ib` < tag, binding on payload slots
  `base+1`, `rewrite_for_tstmt` for `continue`, pending before the loop);
  `check_for_iter` (5,059, +13) dispatches there; `infer_chain` (14,633, +39)
  answers `count` with a tag field get; `check_stmt` (1,158, +193) rewrites
  option `if let` on first/last to `Stmt::Match`; `check_let_unnannotated`
  (3,801, +95) synthesizes annotated option lets; `check_let_opt` (3,741, +68)
  accepts first/last identity; `opt_method_temp` (1,944, +22) detects scalar
  option first/last; `is_opt_str_var_expr` (38, +15) and
  `opt_str_chain_parts` (6,256, +58) handle Option<String> identity. Limits:
  receiver must be a local `Option` variable (call/field receivers and
  `Option<Vec>`/`Option<tuple>` payloads outside); iterator adapters such as
  `.map(..).sum()`/`.any(..)`/`.filter(..).count()` on `Option::iter()` and
  `match <call>.iter().next()` directly as scrutinee remain outside (use a
  local in between); `Option::iter()` yields the payload as a value (no
  reference semantics, `*x` is identity); `into_iter`/`iter_mut` share the
  identity path (no move/borrow tracking). Hot frames: `check_stmt`
  **1,158 (+193)**, `check_let_unnannotated` **3,801 (+95)**, `check_let_opt`
  **3,741 (+68)**, `opt_str_chain_parts` **6,256 (+58)**, `infer_chain`
  **14,633 (+39)**, `opt_method_temp` **1,944 (+22)**, `is_opt_str_var_expr`
  **38 (+15)**, `check_for_iter` **5,059 (+13)**, new helpers
  `check_for_option_iter` 236, `opt_iter_var` 45; others unchanged (9,919 /
  12,953 / 2,787 / 4,305 / 1,477 / 2,176 / 3,329 / 2,075 / 805 / 43 / 36).
  Regression `option_iter_for_count_next_last_rustc_parity` = `-2605 -2605
  367344 367344 5512 5512 55397 55397 324018 324018 324018 367344`. 1196
  tests, release fixpoint `c2 == c3` 26,201,983 B (c1 26,202,665; **82.9 s**;
  native 2,795 ms, guest1 39,339 ms, guest2 40,157 ms), selfhost `whole`
  26,197,008 B, guest **214/1031/1,362 MiB** (peak 1,362 MiB, reserve
  686 MiB), browser big ok (Chrome 159, gz 3.88 MB, compiler 25.0 MB), J5 454
  / 8,538 ms / 1,362 MiB, J1 1263 tests / 24 suites, dashboard 1207 tests
  (1196/11), audit 240/240 (597 skipped), dist 26,202,665 B (SHA `ba2b10ae…`),
  gate `--extended` ALL GREEN.
- **C10/D1: Result-local value-match wildcard bindings and guards (v2.958):**
  In value match on local Result locals, `other => ..` and `other @ _ => ..`
  now bind the whole Result value for guard/body/value (e.g. `other.is_ok()`,
  `other.is_err()`, `other.unwrap()`; shadowing outer variables is restored
  after the match), multiple wildcard arms (`_ if cond => ..`, `_ => ..` as
  ordered fallback chain; at most one unconditional wildcard) and guards with
  pending statements (e.g. `format!(...)` or `d.as_secs()`) work: guard
  pending runs in the Bool wrapper `If` only when the tag matches,
  pre-existing pending is preserved. Examples: f1 `-60`, f2 `33`/`22`, f3
  `-15`/`65`, f4 `10`, f5 `19`, f6 `2`.
  `infer_matche_result_local` (805 slots, +172) binds wildcard bindings via
  `env_define_multi` with `recv_base` slots and `CompositeId::Struct(recv_si)`
  and unbinds after guard/body/value; wildcard arms are processed backwards
  as an ordered `TExpr::If` fallback chain (guards wrapped, unconditional
  wildcard sets `have_wild` and counts for exhaustiveness, multiple
  unconditional wildcards -> error). New helper `wrap_guard_if` (36 slots)
  wraps newly generated guard pending statements in a Bool wrapper `If`
  (`then_block = pending`, `then_val = guard`, `else = false`) on the right
  side of the tag `&&`; guards capture only pending since
  `mark = self.pending.len()` before guard inference, so pre-existing pending
  is preserved (no pending rejection anymore). Limits: wildcard arm with more
  than one binding is rejected; multiple unconditional wildcard arms are
  rejected; guarded wildcards do not count for exhaustiveness (Ok+Err or one
  unconditional `_` needed); the parser separates wildcard arms from Ok/Err
  arms, so Ok/Err arms are always tested before the wildcard chain (wildcards
  typically last); payload binding matches statement match (no new drop/move
  tracking changes). Hot frames: `infer_matche_result_local` **805 (+172)**,
  new helper `wrap_guard_if` 36; others unchanged (2,075 / 43 / 14,594 /
  9,919 / 12,953 / 2,787 / 4,305 / 1,922 / 3,673 / 965 / 3,706 / 1,477 /
  3,329 / 424). Regression `result_local_value_match_wild_guard_rustc_parity`
  = `-60 -60 33 22 -15 65 10 10 19 19 2 2 -60 22`. 1195 tests, release
  fixpoint `c2 == c3` 26,155,960 B (c1 26,156,642; **63.5 s**; native
  2,547 ms, guest1 30,130 ms, guest2 30,496 ms), selfhost `whole` 26,150,985
  B, guest **213/1029/1,359 MiB** (peak 1,359 MiB, reserve 689 MiB), browser
  big ok (Chrome 159, gz 3.88 MB, compiler 24.9 MB), J5 454 / 9,740 ms /
  1,359 MiB, J1 1262 tests / 24 suites, dashboard 1206 tests (1195/11),
  audit 240/240 (596 skipped), dist 26,156,642 B (SHA `4a021edb…`), gate
  `--extended` ALL GREEN.
- **C10/D1: value match on local Result locals (v2.957):**
  Local Result locals (`@res(...)`, e.g. from `duration_since`, `elapsed` or
  Result functions) can now be matched in value position:
  `match r { Ok(d) => .., Err(e) => .. }` in annotated/unannotated lets
  (`let m = match r { .. }`, `let m: i32 = match r { .. }`), function tails
  and returns. Value expressions, block bodies with statements, `if` branch
  values, diverging `panic!` arms (with expected/accumulated type), `_`
  fallback and guards (incl. `d.as_secs()` with temp pending) work; Ok/Err
  binds (`d`, `e`, `_`) bind scalar, String and named payloads. Examples:
  f1 `9810`, f2 `5`, f3 `-68`, f4 `195`, f5 `4202`/`307`, f6
  `1`/`2`/`3`/`4`.
  `infer_matche` (2,075 slots, +35) detects a local variable with
  `env_multi` Struct `@res(...)` (field `none`) before `match_scrutinee_loc`
  and delegates to `infer_matche_result_local` (633 slots, new). It reads
  ok/err names via `res_marker_names`, payload slots via `payload_slots`, and
  builds the value match backwards as a nested `TExpr::If` chain (Ok
  `tag==1` / Err `tag==0`, first arm wins; exhaustiveness Ok+Err or
  wildcard). Payload binds (`Ok(d)`, `Err(e)`, `_` skipped) alias the payload
  slots via the new helper `bind_result_payload_var` (43 slots; scalar,
  String, named struct/enum, enum hint). Guards are inferred after binding;
  guard pending statements (e.g. `d.as_secs()`) are isolated in a Bool
  wrapper `If` on the right side of the tag `&&` (short-circuit), so they run
  only when the tag matches — guard fallthrough and Err guards are exact.
  Limits: wildcard `_` arm with binding or guard is rejected (error);
  exhaustiveness requires Ok+Err or `_`; guards with pre-existing pending
  outside the match expression remain invalid as with enum match; payload
  binding matches statement match (no new drop/move tracking changes);
  statement `match` on Result locals stays unchanged. Hot frames:
  `infer_matche` **2,075 (+35)**, new helpers `infer_matche_result_local`
  633, `bind_result_payload_var` 43; others unchanged (14,594 / 9,919 /
  12,953 / 2,787 / 4,305 / 1,922 / 3,673 / 965 / 3,706 / 1,477 / 3,329 /
  424). Regression `result_local_value_match_rustc_parity` = `9810 9810 5 5
  -68 -68 195 195 4202 307 1 2 3 4 4`. 1194 tests, release fixpoint
  `c2 == c3` 26,146,636 B (c1 26,147,318; **69.5 s**; native 2,666 ms,
  guest1 33,568 ms, guest2 32,985 ms), selfhost `whole` 26,141,661 B, guest
  **213/1028/1,359 MiB** (peak 1,359 MiB, reserve 689 MiB), browser big ok
  (Chrome 159, gz 3.88 MB, compiler 24.9 MB), J5 454 / 8,475 ms / 1,359 MiB,
  J1 1261 tests / 24 suites, dashboard 1205 tests (1194/11), audit 240/240
  (595 skipped), dist 26,147,318 B (SHA `7e341356…`), gate `--extended` ALL
  GREEN.
- **C10: split_ascii_whitespace and ASCII form-feed whitespace (v2.956):**
  `s.split_ascii_whitespace().count()`, `for w in s.split_ascii_whitespace()`,
  `.collect()` (also `Vec<&str>` and field/literal receivers such as
  `p.name.split_ascii_whitespace()` or
  `String::from(" x y ").split_ascii_whitespace()`), `.map(..).sum()`,
  `.filter(..).count()`, `.filter(..).collect()` and `.nth(k)` now work like
  `split_whitespace`. The parser normalizes `split_ascii_whitespace` as a
  method name to `split_whitespace` at the three construction sites (postfix
  `parse_unary_and_cast`, direct variable method call in `parse_primary_ident`,
  field-method-call loop in `parse_primary_ident`); field accesses with this
  name are not renamed. Examples: f1 `557`, f2 `1023`, f3 `57`, f4 `323`.
  `ws_pred` skips only `k == 11` (previously 11 and 12), so form feed `0x0C`
  (12) separates and vertical tab `0x0B` (11) does not — together with
  space/tab/LF/CR the rustc set `char::is_ascii_whitespace` {9,10,12,13,32};
  `str_split_ws_count` (379 slots, +4) checks byte 12 as well.
  `split_whitespace` shares the byte predicate (form feed now included;
  VT/Unicode whitespace remain its known limit). Limits: same iterator forms
  as `split_whitespace` (next/last/any/all/position are not supported for
  either); `split_whitespace` stays byte-/ASCII-based (VT 0x0B and Unicode
  whitespace are not split there; form feed 0x0C newly included); the method
  name is normalized to `split_whitespace` in the AST (diagnostics may mention
  `split_whitespace`). Hot frames: `Parser::parse_primary_ident` **3,329
  (+6)**, `Parser::parse_unary_and_cast` **1,565 (+4)**, `str_split_ws_count`
  **379 (+4)**; others unchanged (14,594 / 9,919 / 12,953 / 2,787 / 4,305 /
  1,922 / 3,673 / 965 / 3,706 / 1,477 / 641 / 39 / 121 / 25 / 59). Regression
  `str_split_ascii_whitespace_rustc_parity` = `557 557 1023 1023 57 57 323
  323`. 1193 tests, release fixpoint `c2 == c3` 26,106,887 B (c1 26,107,569;
  **92.6 s**; native 3,088 ms, guest1 44,652 ms, guest2 44,666 ms), selfhost
  `whole` 26,101,912 B, guest **213/1027/1,357 MiB** (peak 1,357 MiB, reserve
  691 MiB), browser big ok (Chrome 159, gz 3.87 MB, compiler 24.9 MB), J5 454
  / 8,558 ms / 1,357 MiB, J1 1260 tests / 24 suites, dashboard 1204 tests
  (1193/11), audit 240/240 (594 skipped), dist 26,107,569 B (SHA `095113a5…`),
  gate `--extended` ALL GREEN.
- **D4: SystemTime::elapsed() as local Result and Result-local unwrap_or_else (v2.955):**
  `let e = t.elapsed()` for SystemTime locals (`let t = SystemTime::now();`,
  `UNIX_EPOCH`, `SystemTime::now() +/- Duration`) and direct chains
  `let e = SystemTime::now().elapsed()`,
  `let e = (SystemTime::now() - Duration::from_secs(5)).elapsed()`,
  `UNIX_EPOCH.elapsed()` now produce an `@res(i64,i32)` struct
  `[I32 tag=1, I64 diff=0, I32 pad=0]` (frozen mock clock, Ok(0) like the
  direct chain). `.is_ok()`, `.is_err()`, `.is_ok_and(..)`,
  `.is_err_and(..)`, `.unwrap()`, `.expect(..)`, `.unwrap_or(..)`,
  `.unwrap_or_else(..)`, `if let Ok(d) = e` and statement
  `match e { Ok(d) => .., Err(_) => .. }` work on it;
  `Instant::now().elapsed()` stays an i64 Duration. Examples: f1 `1110101`,
  f2 `1101101`, f3 `24140`, f4 `7`.
  Result-local `unwrap_or_else` on local `@res(...)` Result locals
  (duration_since and elapsed locals) is now lazy: the closure runs only in
  the Err branch, 0/1 parameters, scalar Err payload bound at the Err slot,
  pending statements of the closure stay exclusively in the Else branch.
  New `\u{1}stime:<name>` markers for SystemTime locals;
  `stime_expr_like` (121 slots) recognizes `SystemTime::now`/
  `SystemTime::UNIX_EPOCH` (also qualified ends_with), variables
  `UNIX_EPOCH`/`SystemTime::UNIX_EPOCH` and stime-marked variables, plus
  `Add` with one stime side and `Sub` with stime left/non-stime right;
  `is_stime_var` (25) checks the marker. `check_stmt1_let` (792, +14) sets
  the stime marker in the i64 path; `marker_key_matches` (108, +12),
  `clear_markers` (269, +16) and `marker_entries` (456, +34) account for
  `inst:`/`stime:`, so shadowing (e.g. SystemTime -> Instant) removes stale
  markers and block-init lets keep markers. `check_let_unnannotated`
  (3,706, +181) intercepts `elapsed()` with a stime receiver, validates
  `systime_i64` and returns `InitGroup` `[1,0,0]`. `infer_methodcall`
  (12,953, +158) extends the local `@res(...)` branch with `unwrap_or_else`
  (lazy closure, pending isolation into the Else branch). Limits: receiver
  must be a local SystemTime local or a direct
  `now()/UNIX_EPOCH +/- Duration` chain expression; SystemTime function
  parameters lose their type as i64 alias and are not marked; value `match`
  on local Result locals remains outside (statement match works); the
  `unwrap_or_else` Err parameter is a scalar i32 placeholder (no
  `.duration()` on the bound error; direct `if let Err(e)` chains on
  `duration_since` remain the path for `e.duration()`). Hot frames:
  `check_let_unnannotated` **3,706 (+181)**, `infer_methodcall` **12,953
  (+158)**, `marker_entries` **456 (+34)**, `clear_markers` **269 (+16)**,
  `check_stmt1_let` **792 (+14)**, `marker_key_matches` **108 (+12)**, new
  helpers `stime_expr_like` 121, `is_stime_var` 25; others unchanged
  (14,594 / 9,919 / 2,787 / 4,305 / 1,922 / 3,673 / 965 / 1,477 / 3,323 /
  59). Regression `systemtime_elapsed_local_result_rustc_parity` =
  `1110101 1110101 1101101 1101101 24140 24140 7 7`. 1192 tests, release
  fixpoint `c2 == c3` 26,105,945 B (c1 26,106,627; **76.0 s**; native
  2,715 ms, guest1 35,108 ms, guest2 37,889 ms), selfhost `whole` 26,100,970
  B, guest **213/1027/1,357 MiB** (peak 1,357 MiB, reserve 691 MiB), browser
  big ok (Chrome 159, gz 3.87 MB, compiler 24.9 MB), J5 454 / 8,116 ms /
  1,357 MiB, J1 1259 tests / 24 suites, dashboard 1203 tests (1192/11),
  audit 240/240 (593 skipped), dist 26,106,627 B (SHA `f0003394…`), gate
  `--extended` ALL GREEN.
- **C10: overflowing_* arithmetic tuples (v2.954):**
  `overflowing_add`, `overflowing_sub`, `overflowing_mul`, `overflowing_div`,
  `overflowing_rem`, `overflowing_neg`, `overflowing_abs`, `overflowing_shl`
  and `overflowing_shr` for i32/i64 return the Rust tuple `(T, bool)` and
  work as `let (v, o) = x.overflowing_*(..)` as well as unannotated tuple
  locals `let c = x.overflowing_*(..)` with `c.0`/`c.1`. Results match rustc
  exactly (wrapping result + overflow flag, incl. MIN/-1 special cases for
  div/rem without trap, neg/abs MIN flag, shl/shr mask and flag
  `rhs < 0 || rhs >= bits`; division/rem by zero still traps like rustc).
  Example: f1/f2/f3 `-1812727638 -181128821 63220310 -550011614 -76344504
  -2143434242 7597185733695961 -819610738232329 40083501386510629`.
  `lib.rs` appends 18 subset-compatible helpers `__wrs_ovf_<op>_<i32|i64>`
  on demand via `src_has_overflowing` (needle `.` + `overflowing_`, no
  self-trigger) and `overflowing_helpers` (240 slots host function) in
  `prepare`. New free helper `overflowing_op_name` (55 slots) validates
  method name/arity; `infer_methodcall` (12,795 slots, +136) checks a single
  local i32/i64 receiver and the argument type (shl/shr argument i32) and
  returns `TExpr::Call` to the helper with `rets=[T, Bool]`;
  `check_let_unnannotated` (3,525 slots, +123) synthesizes a `@tret(T,bool)`
  tuple local via `ensure_tup_local_struct` for `let c = x.overflowing_*(..)`
  (`c.0`/`c.1`), while `let (v, o) = x.overflowing_*(..)` uses the existing
  `check_lettuple_call` path. Limits: receiver must be a local scalar
  variable i32/i64 (like `checked_*`/`wrapping_*`); methods on
  literals/expressions/fields not supported; shl/shr argument is i32 (`u32`
  in the subset, negative values set the overflow flag); helpers are
  appended only for sources containing `.overflowing_`. Hot frames:
  `infer_methodcall` **12,795 (+136)**, `check_let_unnannotated` **3,525
  (+123)**, new helper `overflowing_op_name` 55; others unchanged (14,594 /
  9,919 / 2,787 / 4,305 / 1,922 / 3,673 / 965 / 1,477 / 2,646 / 762 / 652
  / 642 / 3,315 / 59). Regression `int_overflowing_ops_rustc_parity` =
  `-1812727638 -181128821 63220310 -550011614 -76344504 -2143434242
  7597185733695961 -819610738232329 40083501386510629`. 1191 tests, release
  fixpoint `c2 == c3` 26,076,110 B (c1 26,076,792; **82.2 s**; native
  2,647 ms, guest1 39,844 ms, guest2 39,410 ms), selfhost `whole` 26,071,135
  B, guest **213/1026/1,356 MiB** (peak 1,356 MiB, reserve 692 MiB), browser
  big ok (Chrome 159, gz 3.87 MB, compiler 24.9 MB), J5 454 / 8,330 ms /
  1,356 MiB, J1 1258 tests / 24 suites, dashboard 1202 tests (1191/11),
  audit 240/240 (592 skipped), dist 26,076,792 B (SHA `55b1a43f…`), gate
  `--extended` ALL GREEN.
- **C4: find-map named results from calls/fields/variables/blocks (v2.953):**
  `v.iter().map(|q| mkp(q)).find(|p| ...)`, `map(|q| q.mk())`
  (function/method calls with struct/enum return), `map(|q| q.inner)`/
  `q.inner.clone()` (struct/enum fields, also nested), `map(|q| q.k.clone())`
  (enum field), `map(|q| p0.clone())` (outer variable clone), `map(|p| p.clone())`
  (identity/clone of a named element) and block closures
  `map(|q| { let z = ...; P { x: z, y: q.b } })`, `{ let z = ...; mkpv(z, q.b) }`
  and String blocks `{ let y = *x * 2; format!("v{}", y) }` now work in
  annotated/unannotated lets, direct `if let` forms, `match` expressions and
  `.is_some_and(..)`/`.is_none_or(..)` chains — incl. `filter` before/after
  `map`. Examples: f1 `13444100`, f2 `1322287`, f3 `53058`, f4 `5261`.
  `pos_map_named_name` (89, +41) takes source element info and delegates to
  `pos_map_named_expr_name` (154, new): StructLit/EnumLit, `Call`/`MethodCall`
  via `call_ret_name` (method calls on the map param via source named ID +
  `fn_idx_get`), `Var` via `pos_map_var_named` (26, new: map param from source
  named element, else `env_multi` struct/enum or `env_enum_hint`), `FieldGet`/
  `FieldMethodCall clone` via `pos_map_field_named` (36, new:
  `struct_field_pos_opt` + `struct_custom_name` + `pos_map_named_kind`),
  `MethodCall`/`Chain clone` and block tail via `closure_tail_ast`.
  `pos_map_named_expr` (85, new) normalizes clone forms
  (`FieldMethodCall`/`MethodCall`/`Chain`) to `FieldGet`/`Var`/recursively for
  `composite_values`/`enum_assign`. `pos_map_body_is_str` (202, +19) unwraps
  block tails. `emit_position_scan` (1,477, +214) runs prefix statements for
  named/String block bodies via `block_stmts`, materializes the tail and
  restores the block env before unbinding (String block via
  `clos_str_value_slots`). Limits: named map results now via literals, calls
  (function/method with known return type), field access/clone,
  variables/identity clone and block tail; `if`/`match` expressions as map
  body remain outside; String blocks via prefix statements + String tail;
  `position()` with String/named map stays rejected; struct literals in `if`
  conditions still require parentheses `(P { .. })`; `Option<&str>` is
  `Option<String>` in the subset. Hot frames: `emit_position_scan` **1,477
  (+214)**, `pos_map_named_name` **89 (+41)**, `pos_map_body_is_str` **202
  (+19)**, new helpers `pos_map_named_expr_name` 154, `pos_map_named_expr` 85,
  `pos_map_field_named` 36, `pos_map_var_named` 26; others unchanged (14,594 /
  9,919 / 12,659 / 2,787 / 4,305 / 1,922 / 965 / 3,673 / 3,402 / 279 / 255 /
  23 / 17 / 17 / 31 / 3,315 / 59). Regression
  `iter_find_map_named_call_field_var_rustc_parity` = `13444100 13444100
  1322287 1322287 53058 53058 5261 5261`. 1190 tests, release fixpoint
  `c2 == c3` 26,056,026 B (c1 26,056,708; **84.9 s**; native 2,718 ms, guest1
  39,509 ms, guest2 42,475 ms), selfhost `whole` 26,051,051 B, guest
  **213/1025/1,355 MiB** (peak 1,355 MiB, reserve 693 MiB), browser big ok
  (Chrome 159, gz 3.86 MB, compiler 24.8 MB), J5 454 / 8,229 ms / 1,355 MiB,
  J1 1257 tests / 24 suites, dashboard 1201 tests (1190/11), audit 240/240
  (591 skipped), dist 26,056,708 B (SHA `08328e82…`), gate `--extended` ALL
  GREEN.
- **C4: find with map and Option<String>/named payload (v2.952):**
  `v.iter().map(|s| s.as_str()).find(|s| ...)`, `map(|s| s.clone())`,
  `map(|x| format!("v{}", x))`, `map(|p| p.name.clone())`/`as_str()`
  (String field), `map(|q| P { x: .., y: .. })` (struct literal) and
  `map(|k| K::B)` (enum literal) now work in annotated and unannotated
  option lets, direct `if let Some(x) = chain.map(..).find(..)` forms,
  `match` expressions and `.is_some_and(..)`/`.is_none_or(..)` on the
  chain — incl. `filter` before and after `map` (map/filter evaluation
  order like rustc) and String sources such as Vec<String>/Vec<Struct>/
  Vec<i32>. Examples: f1 `43413376`, f2 `30200`, f3 `1867085`, f4
  `37312`, f5 `344333`. `emit_position_scan` (1,263 slots, +291) takes
  `multi_ok` and supports String/named map results: String via
  `clos_str_value_slots` (`map_tys=[I32,I32]`, `map_kind=CompositeId::Str`,
  `map_is_str`, 2 slots `ys`/`ys+1`, filter-after-map binds
  `f_tys=map_tys`/`f_kind=map_kind`, out copy/zero init per `map_tys`
  slot), named via `pos_map_named_name` (48, StructLit/EnumLit) +
  `pos_map_named_kind` (23) + `pos_map_named_slots` (17)/
  `pos_map_named_cid` (17): struct literal via `composite_values` in
  `ys..ys+n` (`CompositeId::Struct`), enum literal via `enum_assign`
  (`CompositeId::Enum`), return `Ty::Unit`; scalar path unchanged, all
  other callers `multi_ok=false`. New helpers `pos_map_body_is_str`
  (183, String classification for unannotated/if-let forms) and
  `named_field_is_str` (31). `iter_find_string_named_temp` (255, +11)
  classifies map results and builds the matching option enum
  (`opt_enum_idx(true,name)` or `opt_enum_idx(false,"",Ty::Str)`),
  enabling `match`/`is_some_and`/`is_none_or` on map find chains (String
  sets `base+3=0`). `check_let_opt` (3,673, +73) checks the map result
  type `Ty::Str` for annotated `Option<String>`/`Option<&str>` (sets
  `base+3=0`) and the map name against `opt_name` plus slot count
  `nsl0+1 == info.slots.len()` for `Option<P>`/`Option<E>`.
  `check_let_unnannotated` (3,402, +71) classifies map String/named in the
  `fu_hm` branch (named option enum or `__opt_String` 4 slots).
  `check_iflet_find_scalar` (279, +73) binds direct `if let Some(x) =
  chain.map(..).find(..)` forms as Str/named multi. Limits: named map
  result only via struct/enum literals (no call/variable/`if`/`match` map
  body); unannotated String map result only via recognized String
  expressions (literal, `format!`, String methods on String param/field,
  String field, String variable); `position()` with String/named map
  result stays rejected; struct literals in `if` conditions still require
  parentheses `(P { .. })`; `Option<&str>` is `Option<String>` in the
  subset. Hot frames: `emit_position_scan` **1,263 (+291)**,
  `check_let_opt` **3,673 (+73)**, `check_let_unnannotated` **3,402
  (+71)**, `check_iflet_find_scalar` **279 (+73)**,
  `iter_find_string_named_temp` **255 (+11)**, new helpers
  `pos_map_named_name` 48, `pos_map_body_is_str` 183,
  `named_field_is_str` 31, `pos_map_named_kind` 23, `pos_map_named_slots`
  17, `pos_map_named_cid` 17; others unchanged (14,594 / 9,919 / 12,659
  / 2,787 / 4,305 / 1,922 / 965 / 2,176 / 1,243 / 972 / 146 / 486 / 26 /
  2,646 / 140 / 762 / 652 / 642 / 3,315 / 59). Regression
  `iter_find_map_option_string_named_rustc_parity` = `43413376 43413376
  30200 30200 1867085 1867085 37312 37312 344333 344333`. 1189 tests,
  release fixpoint `c2 == c3` 26,020,026 B (c1 26,020,708; **105.7 s**;
  native 3,521 ms, guest1 57,776 ms, guest2 44,160 ms), selfhost `whole`
  26,015,051 B, guest **212/1024/1,353 MiB** (peak 1,353 MiB, reserve
  695 MiB), browser big ok (Chrome 159, gz 3.86 MB, compiler 24.8 MB), J5
  454 / 7,966 ms / 1,353 MiB, J1 1256 tests / 24 suites, dashboard 1200
  tests (1189/11), audit 240/240 (590 skipped), dist 26,020,708 B
  (SHA `e60f61a8…`), gate `--extended` ALL GREEN.
- **D4: Duration::from_secs_f64/f32 exact rounding and traps (v2.951):**
  Both constructors now use the same exact half-to-even rounding as
  `try_from_secs_f64/f32` (ties such as `1.5e-9` -> 1, `5e-10` -> 1,
  `1.0000000005` -> 1000000001, `976562.5e-9` -> 976562) and trap on
  invalid values (negative, NaN, infinity; overflow beyond the
  i64-nanosecond limit `> 9223372036.854774` s as documented
  representation limit). They work in unannotated/annotated `let`, direct
  chains (`as_nanos`/`as_micros`/`as_millis`/`as_secs`), `+`, comparisons,
  `saturating_add`/`saturating_sub`/`checked_add`. Examples: f64mix
  `754406576` (24 values), f32mix `807608676` (11 values), traps
  `1500000000 TRAP TRAP TRAP TRAP`. The parser normalizes
  `Duration::from_secs_f64(`/`from_secs_f32(` (also via `std::time::`/
  `time::` paths) to the synthetic wrappers
  `__wrs_dur_from_secs_f64`/`__wrs_dur_from_secs_f32` (`-> i64`), which
  call `__wrs_dur_try_secs_f64/f32` and return `unwrap()` on `is_ok()`,
  otherwise `panic!("invalid duration")` (trap). `lib::dur_try_helpers` is
  extended by both wrappers; `src_has_dur_try` additionally triggers on
  `::from_secs_f64(`/`::from_secs_f32(` (needle construction without
  self-trigger). `typecheck::dur_expr_like` recognizes the wrapper calls
  as Duration expressions. Limits: subset Duration is i64 nanoseconds;
  values above `9223372036.854774` s trap whereas rustc accepts up to u64
  seconds (documented representation limit); trap via
  `panic!("invalid duration")`; old `duration_call` branches for
  `from_secs_f64/f32` remain as dead fallback. Hot frames: `dur_expr_like`
  **59 (+4)**, `Parser::parse_primary_ident` **3,323 (+8)**; others
  unchanged (14,594 / 9,919 / 12,659 / 2,787 / 4,305 / 1,922 / 3,600 /
  965 / 3,331 / 2,176 / 1,243 / 972 / 146 / 486 / 26 / 2,646 / 140 / 762
  / 652 / 642 / 463 / 564 / 149 / 86). Regressions
  `duration_from_secs_f64_f32_rustc_parity` = `754406576 754406576
  807608676 807608676` and `duration_from_secs_f64_invalid_traps` =
  `1500000000 TRAP TRAP TRAP TRAP`. 1188 tests, release fixpoint
  `c2 == c3` 25,939,337 B (c1 25,940,023; **82.4 s**; native 2,714 ms,
  guest1 41,613 ms, guest2 37,795 ms), selfhost `whole` 25,934,366 B,
  guest **212/1021/1,350 MiB** (peak 1,350 MiB, reserve 698 MiB), browser
  big ok (Chrome 159, gz 3.85 MB, compiler 24.7 MB), J5 454 / 13,766 ms /
  1,350 MiB, J1 1255 tests / 24 suites, dashboard 1199 tests (1188/11),
  audit 240/240 (589 skipped), dist 25,940,023 B (SHA `9fb12123…`), gate
  `--extended` ALL GREEN.
- **C4: scan with map/filter/rev before scan (v2.950):**
  `v.iter().rev().scan(..)`, `v.iter().map(f).scan(..)`,
  `v.iter().filter(p).scan(..)` and combinations in any order
  (`filter(p).map(f)`, `map(f).filter(p)`, `rev()` at any position, double
  `rev` = identity, `copied`/`cloned`) now work for all scan terminals
  (`sum`, `count`, `any`, `all`, `for`, `collect`, `fold`) and for
  `Vec<scalar>`/`Vec<String>`/`Vec<Struct>`; map output scalar/bool, filter
  on source or map result, laziness/side-effect order like rustc (map/
  filter only run until None/take stop, filter-before-map prevents map on
  misses). Examples: f1 `3043012`, f2 `1692797445`, f3 `4274554`. New
  helper `scan_prep_src` (564 slots) peels `copied`/`cloned` (identity),
  `map` (max 1, output scalar/bool), `filter` (max 1, predicate on source
  or map result) and `rev` (parity) in any order, analyzes the base vec
  (`analyze_iter_base` + `scan_elem_info`), allocates source slots and an
  optional map result slot (`env_define_elem_param` for source/map param),
  infers map/filter closures with pending isolation (`saved_p`), orders
  `pre_a` and `pre_b` as well as `pred` (Vec member for cloning without
  FieldMethodCall) and `ix_slot` for rev. `scan_pre_loads` (86 slots) emits
  `ix = len - 1 - ib` before the element loads when rev is active (logical
  counter `ib` stays 0..len, `scan_elem_loads` uses `ix`). `scan_loop_body`
  (149 slots) builds the loop body: loads, `pre_a`, optional filter gate
  `If(pred){pre_b; body_pre; tag_if} else {ib += 1}`, otherwise `pre_b;
  body_pre; tag_if`. All five scan functions use the helpers. Limits: at
  most one `map` and one `filter` before `scan` (map output scalar/bool, no
  String/named); `skip`/`take`/`skip_while`/`take_while` before `scan` not
  supported; `scan(...).rev()` stays outside (not compilable in rustc,
  `Scan` is not a `DoubleEndedIterator`); post-scan adapters unchanged.
  Hot frames: new helper `scan_prep_src` 564, `scan_loop_body` 149,
  `scan_pre_loads` 86, `infer_iter_scan_fold` **1,912 (-97)**,
  `lower_scan_collect` **1,737 (-11)**, `check_for_scan` **1,727 (-3)**,
  `infer_iter_scan_sum` **1,721 (-3)**, `infer_iter_scan_term` **1,950
  (-3)**, `scan_elem_info` 72, `scan_elem_loads` 84; others unchanged
  (14,594 / 9,919 / 12,659 / 2,787 / 4,305 / 1,922 / 3,600 / 965 / 3,331 /
  2,176 / 1,243 / 972 / 146 / 486 / 26 / 2,646 / 140 / 762 / 652 / 642 /
  3,315). Regression `scan_pre_map_filter_rev_rustc_parity` = `3043012
  3043012 1692797445 1692797445 4274554 4274554`. 1186 tests, release
  fixpoint `c2 == c3` 25,934,864 B (c1 25,935,550; **78.6 s**; native
  2,603 ms, guest1 37,620 ms, guest2 38,082 ms), selfhost `whole`
  25,929,893 B, guest **212/1021/1,350 MiB** (peak 1,350 MiB, reserve
  698 MiB), browser big ok (Chrome 159, gz 3.85 MB, compiler 24.7 MB), J5
  454 / 8,041 ms / 1,350 MiB, J1 1253 tests / 24 suites, dashboard 1197
  tests (1186/11), audit 240/240 (587 skipped), dist 25,935,550 B
  (SHA `635b4eae…`), gate `--extended` ALL GREEN.
- **D1: checked_shl/checked_shr and match on checked integer expressions (v2.949):**
  `i32`/`i64` methods `checked_shl(rhs)`/`checked_shr(rhs)` return
  `Option<T>` (`None` when `rhs < 0` or `rhs >= 32`/`64`; shift argument
  is `i32` like `wrapping_shl`/`u32` in the subset; i64 shift is
  arithmetic) and work in unannotated/annotated `let`, `if let Some(v) =
  ...`, `.unwrap_or(..)`/`.unwrap()`/`.is_some_and(..)` and direct `match
  x.checked_shl(2) { Some(v) => .., None => .. }`; direct `match`
  expressions on `x.checked_add/sub/mul/div/rem/neg/abs` now work as
  well. Example: f `-1075836391` (`n=0`), `-1075826391` (`n=5`),
  `-1075636391` (`n=100`). `opt_method_temp` (1,922 slots, +149) has a
  `checked_shl`/`checked_shr` branch (receiver local single variable
  i32/i64, shift argument forced to i32, overflow condition `rhs < 0 ||
  rhs >= bits`, shift value `x << (rhs as rt)` / `x >> (rhs as rt)` via
  `BinOp::Shl`/`Shr`, result via `checked_option_slots(ofv, rt, rexpr)`).
  `try_let_checked_opt` (164, +4), `check_let_opt` (3,600, +4) and
  `check_stmt` (965, +4) add `checked_shl`/`checked_shr` to their method
  lists. New helper `is_int_checked_expr` (45 slots) detects
  `checked_add/sub/mul/div/rem/shl/shr` (1 arg) and `checked_neg/abs`
  (0 args) on i32/i64 single variables and is added to the
  `infer_matchcall_scalar_opt` guard. Limits: receiver must be a local
  scalar variable (like `checked_add`), shift argument `i32` (`u32` in the
  subset); no `overflowing_*`; direct `match` only with scalar Option
  payload; shift result without trap (wasm masks the shift amount, the
  result is discarded on `None`). Hot frames: `opt_method_temp` **1,922
  (+149)**, `check_let_opt` **3,600 (+4)**, `check_stmt` **965 (+4)**,
  `try_let_checked_opt` **164 (+4)**, new helper `is_int_checked_expr` 45;
  others unchanged (14,594 / 9,919 / 12,659 / 2,787 / 4,305 / 5,046 /
  8,045 / 3,331 / 2,176 / 1,243 / 972 / 146 / 486 / 26 / 72 / 84 / 2,009 /
  1,724 / 1,953 / 1,730 / 1,748 / 206 / 105 / 96 / 244 / 2,646 / 140 /
  762 / 652 / 642 / 108 / 3,315). Regression
  `int_checked_shl_shr_match_rustc_parity` = `-1075836391 -1075826391
  -1075636391`. 1185 tests, release fixpoint `c2 == c3` 25,909,213 B
  (c1 25,909,899; **83.0 s**; native 2,613 ms, guest1 39,425 ms, guest2
  40,641 ms), selfhost `whole` 25,904,242 B, guest **211/1020/1,348 MiB**
  (peak 1,348 MiB, reserve 700 MiB), browser big ok (Chrome 159, gz 3.85
  MB, compiler 24.7 MB), J5 454 / 7,985 ms / 1,348 MiB, J1 1252 tests /
  24 suites, dashboard 1196 tests (1185/11), audit 240/240 (586 skipped),
  dist 25,909,899 B (SHA `ccc97e48…`), gate `--extended` ALL GREEN.
- **D4: Duration::try_from_secs_f64/f32 (v2.948):**
  Both constructors now return `Result<Duration, E>` (in the subset
  `Result<i64, i32>` with Duration = i64 nanoseconds) and work with all
  generic Result forms: `let r = Duration::try_from_secs_f64(x);`
  (unannotated or `Result<i64, i32>`), `.is_ok()`/`.is_err()`/`.unwrap()`/
  `.unwrap_or(..)`, `match ... { Ok(d) => .., Err(_) => .. }` (value and
  statement) as well as `if let Ok(d) = r` statements and direct chains.
  Rounding matches Rust's `try_from_secs!` macro exactly (round half to
  even, incl. ties such as `1.5e-9` -> 1, `2.5e-9` -> 3, `1.0000000005`
  -> 1000000001, `976562.5e-9` -> 976562, subnormals, `-0.0` -> Ok(0));
  errors on negative/NaN/infinite/overflow. Examples: f64mix `254046976`
  (26 values), f32mix `151906725` (11 values), edges `255` (NaN/inf/
  negative/2e19 overflow). The parser normalizes
  `Duration::try_from_secs_f64(`/`f32(` (also via `std::time::`/`time::`
  paths) to the synthetic functions `__wrs_dur_try_secs_f64`/
  `__wrs_dur_try_secs_f32` (`Result<i64, i32>`); `lib::prepare` appends the
  helpers (`src_has_dur_try`/`dur_try_helpers`, trigger
  `try_from_secs_f64(`/`try_from_secs_f32(` via needle construction without
  self-trigger) only when needed. The helpers round exactly: bit
  decomposition via `f64::to_bits` (53-bit mantissa, `*1953125`, hi/lo
  32-bit split in i64, no u128), `exp < -31` -> 0, shift and
  round-half-to-even branches for `s <= 32` and `s > 32`, `f32` exactly
  widened to f64. Limits: subset Duration is i64 nanoseconds; values
  above the i64-nanosecond limit (`x > 9223372036.854774` s, about 292
  years) return `Err`, whereas rustc accepts up to u64 seconds
  (documented representation limit); `Result<i64, i32>` annotation is a
  subset form (the rustc type is `Result<Duration, TryFromFloatSecsError>`);
  no `?` propagation special case (error type i32). Hot frame:
  `Parser::parse_primary_ident` **3,315 (+8)**; typecheck hot frames
  unchanged (14,594 / 9,919 / 12,659 / 2,787 / 4,305 / 5,046 / 8,045 /
  961 / 3,596 / 3,331 / 2,176 / 1,243 / 972 / 146 / 486 / 26 / 72 / 84 /
  2,009 / 1,724 / 1,953 / 1,730 / 1,748 / 1,773 / 206 / 105 / 96 / 244 /
  2,646 / 140 / 762 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49 / 7,416 / 161 / 200 / 125). Regression
  `duration_try_from_secs_f64_f32_rustc_parity` = `254046976 254046976
  151906725 151906725 255 255`. 1184 tests, release fixpoint
  `c2 == c3` 25,895,803 B (c1 25,896,489; **87.8 s**; native 2,653 ms,
  guest1 45,427 ms, guest2 39,449 ms), selfhost `whole` 25,890,832 B,
  guest **211/1019/1,347 MiB** (peak 1,347 MiB, reserve 701 MiB), browser
  big ok (Chrome 159, gz 3.85 MB, compiler 24.7 MB), J5 454 / 8,399 ms /
  1,347 MiB, J1 1251 tests / 24 suites, dashboard 1195 tests (1184/11),
  audit 240/240 (585 skipped), dist 25,896,489 B (SHA `d4267ef2…`), gate
  `--extended` ALL GREEN.
- **C4: match and predicates on find chains with String/named payload (v2.947):**
  `match v.iter().find(|s| ...) { Some(s) => ..., None => ... }` (String
  element, incl. guards, `filter` before `find`), the same for named
  elements (`Some(p) => p.x`, `Some(k) if *k == ...`) and
  `v.iter().find(...).is_some_and(|s| ...)`/`.is_none_or(...)` with
  String/Struct/Enum payload (hit/miss/None, short-circuit) now work.
  Examples: f1 `2420233` (Vec<String>), f2 `11304352` (Vec<Struct>), f3
  `25132` (Vec<Enum> with `derive(PartialEq)`). New helper
  `iter_find_string_named_temp` (244 slots) detects `find` with String
  element (`opt_enum_idx(false,"",Ty::Str)`, payload kind
  `CompositeId::Str`) or named element (`opt_enum_idx(true,&fname,Ty::I32)`,
  kind `composite_of_named_id(fid)`), peels adapters via
  `peel_pos_adapters` (without `map` only), builds the option slots
  (`enum_slots_idx(eidx)`) with `emit_position_scan` directly into `base+1`
  and zeroes `base+3` for `__opt_String` (4 slots). `infer_chain` (14,594
  slots, +31) has an early iterator find branch in the
  `is_option_chain_terminal` block for `is_some_and`/`is_none_or`
  (`opt_pred_slots` with `CompositeId::Enum(eidx)`).
  `scalar_opt_match_build` (762 slots, +25) now takes `kind: CompositeId`:
  `CompositeId::Str` binds `Some(s)` as Str multi (`vec![I32,I32]`),
  `Struct(si)`/`Enum(ei)` bind via `env_define_elem_param`, scalar unchanged
  (`CompositeId::Vec(tt)`), `SomeLit` remains scalar-only.
  `infer_matchcall_scalar_opt` (140 slots, +63) checks
  `iter_find_string_named_temp` first for iterator option chains and builds
  the match via `scalar_opt_match_build(mb,Ty::I32,mk,...)` (scan statements
  before the If in `pending`); `infer_matchcall` (2,646 slots, +2). Limits:
  `find` with `map` and String/named payload remains rejected (map output
  scalar/bool; map-to-String/named output is not supported pipeline-wide);
  statement match arms without value on chains (also scalar) remain
  outside; `Some` literal patterns only for scalar payloads; `Option<&str>`
  annotation not supported; enum comparison in rustc requires
  `#[derive(PartialEq)]`. Hot frames: new helper
  `iter_find_string_named_temp` 244, `infer_matchcall_scalar_opt` **140
  (+63)**, `scalar_opt_match_build` **762 (+25)**, `infer_chain` **14,594
  (+31)**, `infer_matchcall` **2,646 (+2)**; others unchanged (9,919 /
  12,659 / 2,787 / 4,305 / 5,046 / 8,045 / 961 / 3,596 / 3,331 / 2,176 /
  1,243 / 972 / 146 / 486 / 26 / 72 / 84 / 2,009 / 1,724 / 1,953 / 1,730 /
  1,748 / 1,773 / 206 / 105 / 96 / 652 / 642 / 108 / 1,561 / 2,073 / 351 /
  302 / 6,198 / 49 / 7,416 / 161 / 200 / 125). Regression
  `iter_find_chain_match_pred_string_named_rustc_parity` = `2420233 2420233
  11304352 11304352 25132 25132`. 1183 tests, release fixpoint
  `c2 == c3` 25,877,919 B (c1 25,878,605; **73.1 s**; native 2,700 ms,
  guest1 35,711 ms, guest2 34,391 ms), selfhost `whole` 25,872,948 B,
  guest **211/1018/1,346 MiB** (peak 1,346 MiB, reserve 702 MiB), browser
  big ok (Chrome 159, gz 3.84 MB, compiler 24.7 MB), J5 454 / 7,474 ms /
  1,346 MiB, J1 1250 tests / 24 suites, dashboard 1194 tests (1183/11),
  audit 240/240 (584 skipped), dist 25,878,605 B (SHA `8ff638f0…`), gate
  `--extended` ALL GREEN.
- **C4: Option returns for String and named elements in find (v2.946):**
  `let o: Option<String> = v.iter().find(|s| ...)` and unannotated
  `let o = v.iter().filter(...).find(|s| ...)` (String element, incl.
  `unwrap`/`unwrap_or`/`is_some`/`is_none`/`match Some/None`) as well as
  `Option<P>`/`Option<E>` (named element, incl. `unwrap` with field access,
  `unwrap_or(P {..})`, `match`/`if let Some(q)`) now work in annotated and
  unannotated option lets. Examples: f1 `-88669` (Vec<String>), f2
  `-6874749` (Vec<Struct>), f3 `1205` (Vec<Enum> with `derive(PartialEq)`).
  `check_let_opt` (3,596 slots, +271) has new paths in its `find_hit`
  branch for `Option<String>` (element `Ty::Str` via `emit_position_scan`
  directly into the option slots `base+1`/`base+2`, then `base+3 = 0`;
  without `map` only) and named elements (`Option<P>`/`Option<E>`: `fo_hm`
  rejected, name checked against `opt_name`, slot count
  `named_elem_slots(fid).len()+1 == info.slots.len()`, `emit_position_scan`
  with `out_base=base+1`). `check_let_unnannotated` (3,331 slots, +227) has
  new paths in its `find_hit0` branch for String elements (option enum
  `opt_enum_idx(false,"",Ty::Str)`, slots `fbase`, `emit_position_scan`
  with `out_base=fbase+1`, `fbase+3 = 0` when 4 slots) and named elements
  (`opt_enum_idx(true,&fname,Ty::I32)`, `fbase`/`fbase+1` directly). Both
  paths use `peel_pos_adapters` + `analyze_iter_base` and skip the
  `option_scalar_parts` route. Limits: `find` with `map` and
  `Option<String>`/`Option<Struct>`/`Option<Enum>` rejected; direct
  `match <find-chain>` scrutinee with String/named payload and
  `is_some_and`/`is_none_or` on String/named `find` still outside; at most
  one `map` + one `filter` (`peel_pos_adapters`), map output scalar/bool;
  `Option<&str>` annotation not supported (only `Option<String>`); enum
  comparison in rustc requires `#[derive(PartialEq)]`. Hot frames:
  `check_let_opt` **3,596 (+271)**, `check_let_unnannotated` **3,331
  (+227)**; others unchanged (14,563 / 9,919 / 12,659 / 2,787 / 4,305 /
  5,046 / 8,045 / 961 / 2,176 / 1,243 / 972 / 146 / 486 / 26 / 72 / 84 /
  2,009 / 1,724 / 1,953 / 1,730 / 1,748 / 1,773 / 206 / 105 / 96 / 2,644 /
  652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 7,416 / 161 /
  200 / 125). Regression `iter_find_option_string_named_rustc_parity` =
  `-88669 -88669 -6874749 -6874749 1205 1205`. 1182 tests, release
  fixpoint `c2 == c3` 25,849,125 B (c1 25,849,811; **68.2 s**; native
  2,637 ms, guest1 31,899 ms, guest2 33,311 ms), selfhost `whole`
  25,844,154 B, guest **211/1017/1,345 MiB** (peak 1,345 MiB, reserve
  703 MiB), browser big ok (Chrome 159, gz 3.84 MB, compiler 24.7 MB), J5
  454 / 8,436 ms / 1,345 MiB, J1 1249 tests / 24 suites, dashboard 1193
  tests (1182/11), audit 240/240 (583 skipped), dist 25,849,811 B
  (SHA `5f041b9d…`), gate `--extended` ALL GREEN.
- **C4: scan terminals for String and named elements (v2.945):**
  `sum()`, `count()`, `any(..)`, `all(..)`, `for x in ...scan(...)` and
  `collect()` now work with String and named source elements (previously
  numeric `Vec<scalar>` only), including `None` stops, adapters after
  `scan` (`filter`/`take`/`skip`/`map`; map output scalar/bool) and field
  access/`len()` in the scan closure. Examples: f1 `1037104`, f2
  `16004794`. New helpers `scan_elem_info` (72 slots) and
  `scan_elem_loads` (84 slots) encapsulate element setup (String as
  two-slot view `CompositeId::Str` with `Load` off 0/4, named as
  multi-slot `LoadAt` with stride/offsets from `named_offs_ok` and
  `composite_of_named_id`, numeric scalar as before) and element loads.
  `infer_iter_scan_sum` (1,724 slots, -9), `infer_iter_scan_term` (1,953
  slots, -11; count/any/all), `check_for_scan` (1,730 slots, -9; for loop)
  and `lower_scan_collect` (1,748 slots, -2; collect) use both helpers and
  bind scan closure parameter `x` via `env_define_elem_param`. Limits:
  scan closure `Some` value and adapters still see the scalar/bool scanner
  value (map output scalar/bool), `scan` must be the source, no `rev`,
  state/`Some` value scalar/bool; `scan` terminals `sum`/`count`/`any`/
  `all`/`for`/`collect` and `scan`+`fold` are covered for String/named
  source elements. Hot frames: `scan_elem_info` 72 (new), `scan_elem_loads`
  84 (new), `check_for_scan` **1,730 (-9)**, `infer_iter_scan_sum`
  **1,724 (-9)**, `infer_iter_scan_term` **1,953 (-11)**,
  `lower_scan_collect` **1,748 (-2)**; others unchanged (14,563 / 9,919 /
  12,659 / 2,787 / 4,305 / 5,046 / 8,045 / 961 / 2,009 / 2,176 / 3,325 /
  3,104 / 1,773 / 1,243 / 972 / 146 / 486 / 26 / 206 / 105 / 96 / 2,644 /
  652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 7,416 / 161
  / 200 / 125). Regression `iter_scan_terminals_string_named_rustc_parity`
  = `1037104 1037104 16004794 16004794`. 1181 tests, release fixpoint
  `c2 == c3` 25,820,997 B (c1 25,821,683; **84.8 s**; native 3,414 ms,
  guest1 43,254 ms, guest2 37,709 ms), selfhost `whole` 25,816,026 B,
  guest **211/1016/1,344 MiB** (peak 1,344 MiB, reserve 704 MiB), browser
  big ok (Chrome 159, gz 3.83 MB, compiler 24.6 MB), J5 454 / 7,427 ms /
  1,344 MiB, J1 1248 tests / 24 suites, dashboard 1192 tests (1181/11),
  audit 240/240 (582 skipped), dist 25,821,683 B (SHA `9d4f39a2…`), gate
  `--extended` ALL GREEN.
- **C4: scan+fold for String and named elements (v2.944):**
  `v.iter().scan(init, |st, x| ...).fold(acc, |a, y| ...)` now supports
  String and named source elements (previously numeric `Vec<scalar>` only):
  String elements are a two-slot view (ptr/len, `x.len()`/`x.as_str()`),
  named elements are multi-slot bindings with field access (`q.x`, `q.y`),
  including `None` stops, counters/pre-statements and adapters after `scan`
  (`map`/`filter`/`take`/`skip`/`take_while`/`skip_while`; map output
  scalar/bool). Examples: f1 `102163`, f2 `16030091`. `infer_iter_scan_fold`
  (2,009 slots, +79) builds element slots/types generically (`el_tys`/
  `el_kind`/`el_stride`/`el_offs`, `el_is_str`/`el_is_named`): String
  elements load two slots via `Load` off 0/4 (binder `CompositeId::Str`),
  named elements via `LoadAt` with stride/offsets from `named_offs_ok`
  (binder via `env_define_elem_param`), numeric scalar as before. Scan
  closure parameter `x` binds via `env_define_elem_param`, adapter closures
  bind to `val_tys`/`val_kind` (map output remains scalar/bool, then
  `val_tys=[mty]`), fold closure parameter `x` binds to the final adapter
  value via `env_define_elem_param`; element loads are emitted per iteration
  from `loads` in the loop body. Limits: `scan`+`fold` (only this chain) for
  String/named source elements; scan closure `Some` value and map output
  remain scalar/bool (no String/named payload), `scan` must be the source,
  no `rev`, accumulator scalar/bool; the other scan terminals (`sum`/
  `count`/`any`/`all`/`for`/`collect`) remain numeric for now. Hot frame:
  `infer_iter_scan_fold` **2,009 (+79)**; others unchanged (14,563 / 9,919 /
  12,659 / 2,787 / 4,305 / 5,046 / 8,045 / 961 / 2,176 / 3,325 / 3,104 /
  1,773 / 1,243 / 972 / 146 / 486 / 26 / 206 / 105 / 96 / 2,644 / 652 /
  642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,733 / 1,964 /
  1,739 / 1,750 / 7,416 / 161 / 200 / 125). Regression
  `iter_scan_fold_string_named_rustc_parity` = `102163 102163 16030091
  16030091`. 1180 tests, release fixpoint `c2 == c3` 25,817,591 B
  (c1 25,818,277; **70.1 s**; native 2,573 ms, guest1 31,754 ms, guest2
  35,500 ms), selfhost `whole` 25,812,620 B, guest **211/1016/1,344 MiB**
  (peak 1,344 MiB, reserve 704 MiB), browser big ok (Chrome 159, gz 3.83
  MB, compiler 24.6 MB), J5 454 / 8,067 ms / 1,344 MiB, J1 1247 tests /
  24 suites, dashboard 1191 tests (1180/11), audit 240/240 (581 skipped),
  dist 25,818,277 B (SHA `b560ccd8…`), gate `--extended` ALL GREEN.
- **C4: single-field struct bindings in iterator pipelines (v2.943):**
  Closure parameters for `Vec<Struct>` elements are now bound as a
  multi-slot binding with `CompositeId::Struct` even when the struct has
  only one field (`struct P { x: i32 }`); previously `infer_filter_pred`,
  `emit_position_scan` (map/predicate closure) and `infer_iter_filter_anyall`
  bound a single slot as scalar `Single`, so `q.x` failed with
  `unbekannte struct-variable` or a wrong slot binding. Single-slot enum
  elements bind as `Single` with `enum_hint = 1 + ei`. Single-field structs
  therefore work in `map`/`filter`/`position`/`find`/`any`/`all`/`count`
  chains including `if let Some(p) = v.iter().find(..)`, `match`,
  `.is_some_and(..)` and unannotated option lets. Example: f `5550135`.
  New helper method `env_define_elem_param` (26 slots) encapsulates element
  parameter binding and replaces five `if tys.len() == 1` bindings in
  `infer_filter_pred` (146 slots, -7), `emit_position_scan` (972 slots, -14;
  map and predicate closure) and `infer_iter_filter_anyall` (486 slots, -14;
  filter and any/all predicate). Limits: affects closure parameter bindings
  for named elements (one-slot struct, one-slot enum); named option returns
  (`Option<Struct>`/`Option<Enum>` from `find`) and String-element `find` as
  option remain outside, at most one `map` and one `filter`, map output
  scalar/bool. Hot frames: `env_define_elem_param` 26 (new),
  `emit_position_scan` **972 (-14)**, `infer_filter_pred` **146 (-7)**,
  `infer_iter_filter_anyall` **486 (-14)**; others unchanged (14,563 /
  9,919 / 12,659 / 2,787 / 4,305 / 5,046 / 8,045 / 961 / 2,176 / 3,325 /
  3,104 / 1,773 / 1,243 / 206 / 105 / 96 / 2,644 / 652 / 642 / 108 / 1,561 /
  2,073 / 351 / 302 / 6,198 / 49 / 1,733 / 1,964 / 1,930 / 1,739 / 1,750 /
  7,416 / 161 / 200 / 125). Regression
  `iter_single_field_struct_pipeline_rustc_parity` = `5550135 5550135`.
  1179 tests, release fixpoint `c2 == c3` 25,812,984 B (c1 25,813,670;
  **92.7 s**; native 2,695 ms, guest1 43,419 ms, guest2 46,240 ms),
  selfhost `whole` 25,808,013 B, guest **211/1016/1,343 MiB** (peak
  1,343 MiB, reserve 705 MiB), browser big ok (Chrome 159, gz 3.83 MB,
  compiler 24.6 MB), J5 454 / 8,416 ms / 1,343 MiB, J1 1246 tests /
  24 suites, dashboard 1190 tests (1179/11), audit 240/240 (580 skipped),
  dist 25,813,670 B (SHA `3df84ffb…`), gate `--extended` ALL GREEN.
- **C4: match, unannotated lets and predicates on find/position chains (v2.942):**
  `match v.iter().map(m).find(p) { Some(x) => ..., None => ... }`,
  `match v.iter().position(p) { Some(i) => ..., None => ... }` (also
  `rposition`, `filter.map.find`, `map.filter.find`, `map.position` and
  named elements with `map`), unannotated
  `let o = v.iter().map(m).filter(f).find(p);` (scalar payload) and
  `.is_some_and(..)`/`.is_none_or(..)` on `find`/`position` chains now work
  including counters/pre-statements, hit and None cases. Examples: f1
  `241219989`, f2 `1140`. New helper `is_iter_option_chain_expr` (96 slots)
  detects iterator `find` (via `is_iter_find_expr`) and `position`/
  `rposition` chains (via `analyze_iter_position().ok`). `opt_method_temp`
  (1,773 slots, +10) starts its chain branch with an iterator option branch
  (`option_scalar_parts`, tag=so.base, payload=so.base+1, type=so.ty);
  `infer_matchcall_scalar_opt` accepts `is_iter_option_chain_expr(init)`.
  `check_let_unnannotated` (3,104 slots, +74) has a `find_hit0` branch
  (after `option_scalar_parts` Option enum via `opt_enum_idx(false,"",so.ty)`,
  allocated slots, `env_define_multi`, `InitGroup` of tag+payload; String
  element rejected). `infer_chain` (14,563 slots, +37) has an iterator
  option branch in the `is_some_and`/`is_none_or` block
  (`option_scalar_parts` + synthetic Option enum + `opt_pred_slots`,
  predicate parameter carries the scalar value). Limits: `match` arms with
  scalar payload (no String/named payload match), unannotated `let` only
  scalar payload and without String element; at most one `map` and one
  `filter` (`peel_pos_adapters`), map output scalar/bool;
  `.unwrap_or_default()`/`.unwrap_or_else(..)`/`.map_or(..)`/
  `.map_or_else(..)`/`.map(..)`/`.and_then(..)` on `find` chains still
  outside, `find_map`/`last` unchanged, `find` with String element not
  supported. Hot frames: `check_let_unnannotated` **3,104 (+74)**,
  `infer_chain` **14,563 (+37)**, `opt_method_temp` **1,773 (+10)**, new
  helper `is_iter_option_chain_expr` 96; others unchanged (9,919 / 12,659 /
  2,787 / 4,305 / 5,046 / 8,045 / 961 / 2,176 / 3,325 / 1,243 / 986 / 206 /
  105 / 2,644 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 /
  1,733 / 1,964 / 1,930 / 1,739 / 1,750 / 7,416 / 161 / 200 / 125).
  Regression `iter_find_match_unannotated_pred_rustc_parity` = `241219989
  241219989 1140 1140`. 1178 tests, release fixpoint `c2 == c3` 25,813,319 B
  (c1 25,814,005; **91.9 s**; native 2,763 ms, guest1 43,138 ms, guest2
  45,659 ms), selfhost `whole` 25,808,348 B, guest **211/1016/1,343 MiB**
  (peak 1,343 MiB, reserve 705 MiB), browser big ok (Chrome 159, gz 3.83
  MB, compiler 24.6 MB), J5 454 / 7,956 ms / 1,343 MiB, J1 1245 tests /
  24 suites, dashboard 1189 tests (1178/11), audit 240/240 (579 skipped),
  dist 25,814,005 B (SHA `40683dfa…`), gate `--extended` ALL GREEN.
- **C4: map/filter adapters in find (v2.941):**
  `v.iter().map(m).find(p)`, `v.iter().filter(f).find(p)`,
  `v.iter().filter(f).map(m).find(p)` and `v.iter().map(m).filter(f).find(p)`
  now work in `if let Some(x) = ...` (also over `Vec<Struct>` fields and
  `Vec<String>` `len()`), as `let o: Option<T> = ...find(..)` (scalar) and in
  chains `.unwrap()`/`.unwrap_or(..)`/`.is_some()`/`.is_none()`, including
  counters/pre-statements in map/filter closures, None case and
  `unwrap_or` default. Examples: f1 `86958`, f2 `68969`, f3 `736230`. New
  helper `is_iter_find_expr` (105 slots) detects iterator `find` chains
  (peels `filter`/`map`/`skip`/`take`/`skip_while`/`take_while`/`rev`/
  `copied`/`cloned`/`enumerate`/`step_by`/`inspect`/`flat_map`/`chain`/
  `scan` down to the `analyze_iter_base` source) and keeps iterator find
  out of the string `find` path (`str_find_expr`, `infer_chain`
  string-find branch). `emit_position_scan` (986 slots, +75) now returns
  `Result<Ty,TError>` (map result type), copies `ys` into the output slot
  when `has_out && has_map` (otherwise element slots) and zero-initializes
  the output slot before the loop with `zero_texpr` (non-map: all element
  slots). `check_iflet_find_scalar` (206 slots, +39) accepts `mclo`/`has_m`/
  `map_first`: with map it runs `emit_position_scan` first (scan statements
  buffered in `scan_stmts`, locals slot type corrected to the map type),
  defines binding `x` as `Single` with the map type and checks `then`/`else`
  afterwards; scan statements are placed before the `If` in `pending`.
  `option_scalar_parts` (1,243 slots, +152) has a `find` branch (found/fidx
  slots, output slot directly after found for `ScalarOpt{base:found,ty:out_ty}`,
  `emit_position_scan` with `has_out=true`; without map only scalar element
  type, named only with map, String element rejected). `check_let_opt`
  (3,325 slots, +78) has `find_hit` for Option lets (`InitGroup` of
  tag+payload, type check against annotation, `is_named`/`String` rejected);
  the `infer_chain` option terminal accepts chain `find` (`is_some`/
  `is_none`/`unwrap`/`unwrap_or`/`expect`). The `check_stmt1_iflet` find
  dispatch (2,176 slots, +80) uses `peel_pos_adapters` instead of
  `peel_iter_filter` for `find` and passes map arguments (`find_map`/`last`
  unchanged). Limits: at most one `map` and one `filter`, map output
  scalar/bool (no String/Struct), `find` with String element not supported,
  unannotated `let o = ...find(..)` not supported (annotated `Option<T>`
  is), direct `match <find-chain>` scrutinee still outside, `find_map`/`last`
  without map adapters, `filter()`-only with named element in `if let`
  unchanged via `check_iflet_find_named`. Hot frames: `check_stmt1_iflet`
  **2,176 (+80)**, `check_let_opt` **3,325 (+78)**, `option_scalar_parts`
  **1,243 (+152)**, `emit_position_scan` **986 (+75)**,
  `check_iflet_find_scalar` **206 (+39)**, `check_iflet_find_named` **132
  (+1)**, `infer_chain` **14,526 (+1)**, new helper `is_iter_find_expr`
  105; others unchanged (9,919 / 12,659 / 2,787 / 4,305 / 5,046 / 8,045 /
  961 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,733 /
  1,964 / 1,930 / 1,739 / 1,750 / 7,416 / 161 / 200 / 125). Regression
  `iter_find_map_filter_rustc_parity` = `86958 86958 68969 68969 736230
  736230`. 1177 tests, release fixpoint `c2 == c3` 25,796,085 B
  (c1 25,796,771; **65.2 s**; native 2,518 ms, guest1 32,024 ms, guest2
  30,501 ms), selfhost `whole` 25,791,114 B, guest **211/1016/1,343 MiB**
  (peak 1,343 MiB, reserve 705 MiB), browser big ok (Chrome 159, gz 3.83
  MB, compiler 24.6 MB), J5 454 / 7,159 ms / 1,343 MiB, J1 1244 tests /
  24 suites, dashboard 1188 tests (1177/11), audit 240/240 (578 skipped),
  dist 25,796,771 B (SHA `cfc70219…`), gate `--extended` ALL GREEN.
- **C4: map/filter adapters in position/rposition (v2.940):**
  `v.iter().map(m).position(p)`, `v.iter().filter(f).map(m).position(p)`,
  `v.iter().map(m).filter(f).position(p)` and `v.iter().map(m).rposition(p)`
  now work (also over `Vec<Struct>` elements with field access and
  `Vec<String>` with `len()`), including counters/pre-statements in
  map/filter closures, `Option<usize>` lets, `if let Some(i) = ...` and
  `unwrap_or(...)`. `filter().rposition()` remains rejected (not
  ExactSize). Examples: f1 `119112`, f2 `21163`, f3 `20121`. New peeler
  `peel_pos_adapters` (125 slots) detects up to one `filter` and one `map`
  (outer-to-inner) with a `map_first` flag for map-before-filter;
  `PosInfo`/`PosLoc` carry `has_map`/`mclo` (or `mclo_id`)/`map_first`;
  `analyze_iter_position` (161, +21) and `analyze_iter_position_loc`
  (200, +28) use it. `emit_position_scan` (911 slots, +319) analyzes the
  map closure (parameter bound to element slots, scalar/bool result in ys
  slot, pre-statements) and binds the position predicate to the final
  value; with `map_first` the map closure runs before the filter (filter
  predicate binds ys, map runs for every element), otherwise inside the
  filter branch (filter binds xs). `idx_src` stays fc with filter
  (filtered index) or ib. Limits: at most one `map` and one `filter`; map
  output scalar/bool (no String/Struct), `filter`+`rposition` and
  `map`+`filter`+`rposition` rejected (ExactSize), `find` with `map` not
  extended, direct `match <position-chain>` scrutinee still outside. Hot
  frames: `emit_position_scan` **911 (+319)**, `option_scalar_parts`
  **1,091 (+41)**, `analyze_iter_position_loc` **200 (+28)**,
  `analyze_iter_position` **161 (+21)**, `check_stmt1_iflet` **2,096
  (+21)**, `infer_binary` **3,483 (+21)**, `option_if_assign` **1,005
  (+21)**, `option_map_assign` **450 (+21)**, `check_iflet_find_scalar`
  **167 (+19)**, `check_iflet_find_named` **131 (+19)**, new peeler
  `peel_pos_adapters` 125; others unchanged (14,525 / 9,919 / 12,659 /
  2,787 / 4,305 / 5,046 / 8,045 / 961 / 652 / 642 / 108 / 1,561 / 2,073 /
  351 / 302 / 6,198 / 49 / 1,733 / 1,964 / 1,930 / 1,739 / 1,750 / 7,416).
  Regression `iter_position_map_filter_rustc_parity` = `119112 119112
  21163 21163 20121 20121`. 1176 tests, release fixpoint `c2 == c3`
  25,770,029 B (c1 25,770,707; **66.8 s**; native 2,490 ms, guest1
  31,475 ms, guest2 32,540 ms), selfhost `whole` 25,765,050 B, guest
  **210/1015/1,341 MiB** (peak 1,341 MiB, reserve 707 MiB), browser big
  ok (Chrome 159, gz 3.83 MB, compiler 24.6 MB), J5 454 / 8,556 ms /
  1,341 MiB, J1 1243 tests / 24 suites, dashboard 1187 tests (1176/11),
  audit 240/240 (577 skipped), dist 25,770,707 B (SHA `e7963e30…`), gate
  `--extended` ALL GREEN.
- **D4: Duration checked forms and checked_mul overflow fix (v2.939):**
  `match a.checked_*() { Some(d) => .., None => .. }` now works
  (MethodCall on a Duration variable and direct chain receivers such as
  `Duration::from_secs(10).checked_div(3)`), as well as
  `if let Some(d) = Duration::from_secs(1).checked_add(...)`,
  `let o: Option<Duration> = Duration::from_secs(3).checked_add(...)` and
  unannotated `let o = Duration::from_secs(10).checked_div(4)`. Examples:
  f1 `165`, f2 `1103`, f3 `1987`, f4 `35147`. Fixes: `checked_mul` on
  Duration now uses `mof` (`mul_overflow_expr`) for the overflow tag
  instead of `a == MAX`: `Duration::MAX.checked_mul(0)` -> `Some(0)`,
  `MAX.checked_mul(1)` -> `Some(MAX)`, `MAX.checked_mul(2)` -> `None`
  (previously MAX*0/MAX*1 wrongly `None`). `checked_sub` on a Duration
  variable with a non-call argument now uses the Duration underflow rule
  `a < b` -> `None` (previously integer saturating -> wrongly
  `Some(negative)`). Existing regression
  `env_io_instant_and_duration_checked_edges` now expects `7855 7855`
  instead of `6855 6855` (rustc-correct: `3s.checked_mul(u32::MAX).is_none()`
  is true). New helpers `is_duration_checked_chain` (50 slots) and
  `is_duration_checked_expr` (32 slots), used in the
  `infer_matchcall_scalar_opt` guard, in `check_let_opt` `tr_hit` (chain
  branch), in `try_let_checked_opt` (chain branch) and in the `check_stmt`
  if-let dispatcher (chain `is_tp`). Limits: Duration remains i64
  nanoseconds with `Duration::MAX` sentinel (MAX+ZERO checked_add stays a
  sentinel boundary), `checked_div` argument as i32/i64 instead of u32,
  `checked_rem` not extended, `Instant` checked_* bindings without inst
  marker. Hot frames: `check_stmt` **961 (+20)**, `check_let_opt`
  **3,247 (+20)**, `try_let_checked_opt` **160 (+74)**, `opt_method_temp`
  **1,763 (-16)**, new helpers 50/32; others unchanged (14,525 / 9,919 /
  12,659 / 2,787 / 4,305 / 5,046 / 8,045 / 652 / 642 / 108 / 1,561 /
  2,073 / 351 / 302 / 6,198 / 49 / 1,733 / 1,964 / 1,930 / 1,739 / 1,750 /
  7,416). Regression `duration_checked_forms_rustc_parity` =
  `165 165 1103 1103 1987 1987 35147 35147`. 1175 tests, release fixpoint
  `c2 == c3` 25,748,133 B (c1 25,748,811; **68.8 s**; native 2,510 ms,
  guest1 33,176 ms, guest2 32,811 ms), selfhost `whole` 25,743,154 B,
  guest **210/1014/1,340 MiB** (peak 1,340 MiB, reserve 708 MiB), browser
  big ok (Chrome 159, gz 3.82 MB, compiler 24.6 MB), J5 454 / 7,910 ms /
  1,340 MiB, J1 1242 tests / 24 suites, dashboard 1186 tests (1175/11),
  audit 240/240 (576 skipped), dist 25,748,811 B (SHA `322e2363…`), gate
  `--extended` ALL GREEN.
- **D4: env::args_os rest forms (v2.938):**
  `for a in env::args_os()` (`env::`/`std::env::`) binds to a synthetic
  empty `Vec<String>` (0 iterations, body never runs),
  `let v: Vec<String> = env::args_os().collect()` yields an empty Vec,
  `let o: Option<String> = env::args_os().next()` and `.nth(k)` yield
  `None`, `env::args_os().skip(n).count()` yields 0. `.count()`,
  `.is_empty()` and `.next().is_none()` already existed. `OsString`
  remains outside the subset (String alias mock; rustc yields real
  `OsString` values, so this is a direct mock test without rustc value
  comparison); the mock is consistently empty. Example: `255`. The
  existing `env::args` branches in `check_for_iter`, `infer_chain`,
  `check_let_opt` and `check_let_vec` also accept `env::args_os`/
  `std::env::args_os`. Hot frames: `infer_chain` **14,525 (+4)**,
  `check_for_iter` **5,046 (+4)**, `check_let_opt` **3,227 (+4)**,
  `check_let_vec` **7,416 (+4)**; others unchanged (9,919 / 12,659 /
  2,787 / 4,305 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 /
  302 / 6,198 / 49 / 1,733 / 1,964 / 1,930 / 1,739 / 1,750). Limits:
  empty mock (no real process arguments), `OsString` not in the subset,
  `.skip(n)` only in the `count` form, no `for` over
  `env::args_os().skip(n)`. Regression `env_args_os_rest_forms_empty_mock`
  = `255 255`. 1174 tests, release fixpoint `c2 == c3` 25,738,470 B
  (c1 25,739,148; **66.6 s**; native 2,562 ms, guest1 32,546 ms, guest2
  31,282 ms), selfhost `whole` 25,733,491 B, guest **210/1013/1,340 MiB**
  (peak 1,340 MiB, reserve 708 MiB), browser big ok (Chrome 159, gz 3.82
  MB, compiler 24.5 MB), J5 454 / 7,494 ms / 1,340 MiB, J1 1241 tests /
  24 suites, dashboard 1185 tests (1174/11), audit 240/240 (575 skipped),
  dist 25,739,148 B (SHA `d37bb905…`), gate `--extended` ALL GREEN.
- **C4: scan adapters for fold (v2.937):**
  `v.iter().scan(init, |st, y| ...)` with `map`/`filter`/`skip(n)`/`take(n)`/
  `skip_while`/`take_while` before `.fold(start, |acc, x| ...)` now works
  in any order (also `copied`/`cloned`), including `None` stops,
  counters/pre-statements, `take(0)` (scan closure never called),
  `take_while` stop and bool payload/accumulator. The fold closure
  parameter `x` binds to the final adapter value; fold init is evaluated
  after the adapter arguments. Examples: f1 `40052449`, f2 `9081681`.
  `infer_iter_scan_fold` (1,930 slots, +1,041) peels `copied`/`cloned`
  and the adapters after `scan` (outer-to-inner, reversed inner-to-outer),
  analyzes them in a preparation phase (map into fresh scalar/bool slot,
  filter bool predicate, skip/take i32 argument once before the loop into
  limit + counter slots, skip_while persistent skip/proceed slots,
  take_while done slot in while condition) and wraps them backwards
  around the fold kernel (`fold_pre` + `acc = fold_val`). `ib += 1` stays
  unconditional behind the pipeline in the `Some` branch; `None` sets
  `done`. Limits: `scan` must be the source, no `rev` between, source
  `Vec<scalar>` numeric, scan payload/map output/accumulator scalar/bool,
  fold closure must return the accumulator type; `fold` with String/named
  elements still outside. Hot frame: `infer_iter_scan_fold` **1,930
  (+1,041)**; others unchanged (14,521 / 9,919 / 12,659 / 2,787 / 4,305 /
  5,042 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49 / 1,733 / 1,964 / 1,739 / 1,750 / 7,412). Regression
  `iter_scan_fold_adapters_rustc_parity` = `40052449 40052449 9081681
  9081681`. 1173 tests, release fixpoint `c2 == c3` 25,738,145 B
  (c1 25,738,823; **68.4 s**; native 2,703 ms, guest1 35,155 ms, guest2
  30,312 ms), selfhost `whole` 25,733,166 B, guest **210/1013/1,340 MiB**
  (peak 1,340 MiB, reserve 708 MiB), browser big ok (Chrome 159, gz 3.82
  MB, compiler 24.5 MB), J5 454 / 7,222 ms / 1,340 MiB, J1 1240 tests /
  24 suites, dashboard 1184 tests (1173/11), audit 240/240 (574 skipped),
  dist 25,738,823 B (SHA `074e2938…`), gate `--extended` ALL GREEN.
- **C4: scan with fold (v2.936):**
  `v.iter().scan(init, |st, y| ...).fold(start, |acc, x| ...)` now works
  directly on the scan over `Vec<scalar>`: 2-param scan closure with
  mutable state and Option body (`Some`/`None`, `if`, block with
  pre-statements), fold init evaluated after the scan init, fold closure
  `|acc, x|` with per-item pre-statements and a freely chosen scalar/bool
  accumulator type, result is the accumulator slot. A `None` from the scan
  closure ends the fold loop; the accumulator keeps its current value.
  Example: `1412473`. New helper `infer_iter_scan_fold` (889 slots) with
  dispatch in the `fold` branch of `infer_chain` for Chain receivers
  (before `peel_iter_map_loc`); it binds mutable `st` to the state slot,
  `x` to the element load, builds the while loop with `done` flag (`None`
  sets `done=1`), `ib += 1` in the Some branch, and returns the accumulator
  slot. Limits: only a direct `fold` right after `scan` (no `map`/`filter`/
  `take`/`skip`/`take_while`/`skip_while` adapters between `scan` and
  `fold`), `scan` must be the source, no `rev`, source `Vec<scalar>`
  numeric, payload scalar/bool, accumulator scalar/bool, fold closure must
  return the accumulator type. Hot frames: `infer_chain` **14,521 (+40)**,
  new helper 889; others unchanged (9,919 / 12,659 / 2,787 / 4,305 / 5,042 /
  8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 /
  1,733 / 1,964 / 1,739 / 1,750 / 7,412). Regression
  `iter_scan_fold_rustc_parity` = `1412473 1412473`. 1172 tests, release
  fixpoint `c2 == c3` 25,683,331 B (c1 25,684,009; **67.7 s**; native
  2,554 ms, guest1 33,327 ms, guest2 31,451 ms), selfhost `whole`
  25,678,352 B, guest **210/1011/1,337 MiB** (peak 1,337 MiB, reserve
  711 MiB), browser big ok (Chrome 159, gz 3.81 MB, compiler 24.5 MB),
  J5 454 / 7,598 ms / 1,337 MiB, J1 1239 tests / 24 suites, dashboard
  1183 tests (1172/11), audit 240/240 (573 skipped), dist 25,684,009 B
  (SHA `68127e03…`), gate `--extended` ALL GREEN.
- **C4: scan with skip/take for collect and for-loops (v2.935):**
  `v.iter().scan(init, |st, y| ...)` with `skip(n)`/`take(n)` before
  `.collect()` and in `for` loops now works in any order with
  `map`/`filter`/`copied`/`cloned`/`take_while`/`skip_while`. `skip(n)`
  discards the first n items, `take(n)` runs at most n items and stops
  without further scan closure calls (`take(0)` never calls the scan
  closure); `skip(>len)` yields empty output. `continue`/`break`/counters/
  `None` stops and filter/map combinations match rustc. Examples:
  f1 `162020`, f2 `4607180`. `lower_scan_collect` (1,750 slots, +274)
  and `check_for_scan` (1,739 slots, +270) accept kinds 5 (`skip`) and 6
  (`take`); `skip`/`take` evaluate their i32 argument once before the
  loop (limit slot in `init_flags`, counter slot init 0); `skip` wraps
  `if ctr < lim { ctr += 1 } else { body }`, `take` wraps
  `if ctr < lim { ctr += 1; body }` and adds `ctr < lim` to the while
  condition. `check_for_iter` dispatcher peels `skip`/`take` as well.
  Limits: `scan` must be the source, no `rev` between, source
  `Vec<scalar>` numeric, collect target `Vec<scalar/bool>`, for exactly
  1 pattern name; n as i32 (negative unchecked). Hot frames:
  `check_for_scan` **1,739 (+270)**, `lower_scan_collect` **1,750
  (+274)**; others unchanged (14,481 / 9,919 / 12,659 / 2,787 / 4,305 /
  5,042 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49 / 1,733 / 1,964 / 7,412). Regression
  `iter_scan_skip_take_collect_for_rustc_parity` = `162020 162020
  4607180 4607180`. 1171 tests, release fixpoint `c2 == c3` 25,622,072 B
  (c1 25,622,750; **67.5 s**; native 2,588 ms, guest1 30,318 ms, guest2
  34,284 ms), selfhost `whole` 25,617,093 B, guest **209/1009/1,334 MiB**
  (peak 1,334 MiB, reserve 714 MiB), browser big ok (Chrome 159, gz 3.80
  MB, compiler 24.4 MB), J5 454 / 8,081 ms / 1,334 MiB, J1 1238 tests /
  24 suites, dashboard 1182 tests (1171/11), audit 240/240 (572 skipped),
  dist 25,622,750 B (SHA `1553504f…`), gate `--extended` ALL GREEN.
- **C4: scan with skip/take for sum/count/any/all (v2.934):**
  `v.iter().scan(init, |st, y| ...)` with `skip(n)`/`take(n)` before
  `.sum()`, `.count()`, `.any(|z| ...)` and `.all(|z| ...)` now works in
  any order with `map`/`filter`/`copied`/`cloned`/`take_while`/`skip_while`.
  `skip(n)` discards the first n items (scan closure still runs,
  downstream adapters do not), `take(n)` runs at most n items and stops
  without further scan closure calls (`take(0)` never calls the scan
  closure); `skip(>len)` yields an empty chain. Counters/pre-statements,
  `None` stops and `any`/`all` short-circuit match rustc. Examples:
  f1 `1620212`, f2 `223311`. `infer_iter_scan_sum` (1,733 slots, +270)
  and `infer_iter_scan_term` (1,964 slots, +271) accept kinds 5 (`skip`)
  and 6 (`take`); `skip`/`take` evaluate their i32 argument once before
  the loop (limit slot in `init_flags`, counter slot init 0); `skip`
  wraps `if ctr < lim { ctr += 1 } else { body }`, `take` wraps
  `if ctr < lim { ctr += 1; body }` and adds `ctr < lim` to the while
  condition. Limits: `scan` must be the source, no `rev` between, source
  `Vec<scalar>` numeric, map output numeric/sum or scalar/bool/terminal;
  `skip(n)`/`take(n)` with `scan` in `collect()`/`for` not yet
  supported; n as i32 (negative unchecked). Hot frames:
  `infer_iter_scan_sum` **1,733 (+270)**, `infer_iter_scan_term`
  **1,964 (+271)**; others unchanged (14,481 / 9,919 / 12,659 / 2,787 /
  4,305 / 5,042 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 /
  302 / 6,198 / 49 / 1,469 / 1,476 / 7,412). Regression
  `iter_scan_skip_take_terminals_rustc_parity` = `1620212 1620212 223311
  223311`. 1170 tests, release fixpoint `c2 == c3` 25,593,428 B
  (c1 25,594,106; **86.3 s**; native 3,328 ms, guest1 43,127 ms, guest2
  39,560 ms), selfhost `whole` 25,588,449 B, guest **209/1007/1,333 MiB**
  (peak 1,333 MiB, reserve 715 MiB), browser big ok (Chrome 159, gz 3.80
  MB, compiler 24.4 MB), J5 454 / 8,249 ms / 1,333 MiB, J1 1237 tests /
  24 suites, dashboard 1181 tests (1170/11), audit 240/240 (571 skipped),
  dist 25,594,106 B (SHA `5243517b…`), gate `--extended` ALL GREEN.
- **C4: scan with take_while/skip_while for collect (v2.933):**
  `v.iter().scan(init, |st, y| ...)` with `take_while`/`skip_while`
  before `.collect()` now works, alone and combined with
  `map`/`filter`/`copied`/`cloned` in any order, including `None` stops,
  counters/pre-statements and `Vec<i32>` targets. `skip_while` skips the
  prefix (predicate evaluated only there) and collects from the first
  `false` onward without further predicate calls; `take_while` stops
  collecting at the first `false` (item not pushed, scan closure not
  polled again). Example: `310318576`. `lower_scan_collect` (1,476
  slots, +282) accepts kinds 7 (`skip_while`) and 8 (`take_while`);
  `skip_while` keeps persistent `skip` (init 1) + per-iteration
  `proceed` (init 1) slots; `take_while` uses the existing scan `done`
  slot (sets `done=1` on `false`). `ib += 1` stays unconditional behind
  the pipeline. Limits: `scan` must be the source, no `rev` between,
  source `Vec<scalar>` numeric, target `Vec<scalar/bool>`. Hot frame:
  `lower_scan_collect` **1,476 (+282)**; others unchanged (14,481 /
  9,919 / 12,659 / 2,787 / 4,305 / 5,042 / 8,045 / 941 / 652 / 642 / 108 /
  1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,463 / 1,693 / 1,469 / 7,412).
  Regression `iter_scan_take_skip_while_collect_rustc_parity` =
  `310318576 310318576`. 1169 tests, release fixpoint `c2 == c3`
  25,564,800 B (c1 25,565,478; **85.2 s**; native 3,295 ms, guest1
  40,669 ms, guest2 40,971 ms), selfhost `whole` 25,559,821 B, guest
  **209/1006/1,331 MiB** (peak 1,331 MiB, reserve 717 MiB), browser big
  ok (Chrome 159, gz 3.79 MB, compiler 24.4 MB), J5 454 / 9,860 ms /
  1,331 MiB, J1 1236 tests / 24 suites, dashboard 1180 tests (1169/11),
  audit 240/240 (570 skipped), dist 25,565,478 B (SHA `d646b3b2…`), gate
  `--extended` ALL GREEN.
- **C4: scan with take_while/skip_while for sum/count/any/all (v2.932):**
  `v.iter().scan(init, |st, y| ...)` with `take_while`/`skip_while`
  before `.sum()`, `.count()`, `.any(|z| ...)` and `.all(|z| ...)` now
  works, alone and combined with `map`/`filter`/`copied`/`cloned` in any
  order. `skip_while` evaluates pre-statements/predicate only while
  skipping the prefix and passes all elements from the first `false`
  onward without further predicate calls. `take_while` ends the chain at
  the first `false` (item not added/counted/evaluated, scan closure not
  polled again); `any`/`all` short-circuit, counters/pre-statements and
  `None` stops match rustc. Examples: f1 `31031979`, f2 `41334545`.
  `infer_iter_scan_sum` (1,463 slots, +323) and `infer_iter_scan_term`
  (1,693 slots, +282) accept kinds 7 (`skip_while`) and 8
  (`take_while`); `skip_while` keeps persistent `skip` (init 1) and
  per-iteration `proceed` (init 1) slots; sum-path `take_while` keeps
  persistent `done` (init 0, `done==0` in while condition); terminal-path
  `take_while` sets the existing `stop` slot (short-circuit stops scan
  closure immediately). Limits: `scan` must be the source, no `rev`
  between, source `Vec<scalar>` numeric, map output numeric/sum or
  scalar/bool/terminal; `collect()` with `take_while`/`skip_while` after
  `scan` not yet supported. Hot frames: `infer_iter_scan_sum`
  **1,463 (+323)**, `infer_iter_scan_term` **1,693 (+282)**; others
  unchanged (14,481 / 9,919 / 12,659 / 2,787 / 4,305 / 5,042 / 8,045 / 941 /
  652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,469 /
  1,194 / 7,412). Regression
  `iter_scan_take_skip_while_terminals_rustc_parity` = `31031979 31031979
  41334545 41334545`. 1168 tests, release fixpoint `c2 == c3`
  25,550,536 B (c1 25,551,214; **81.2 s**; native 3,207 ms, guest1
  38,594 ms, guest2 39,093 ms), selfhost `whole` 25,545,557 B, guest
  **208/1005/1,330 MiB** (peak 1,330 MiB, reserve 718 MiB), browser big
  ok (Chrome 159, gz 3.79 MB, compiler 24.4 MB), J5 454 / 9,969 ms /
  1,330 MiB, J1 1235 tests / 24 suites, dashboard 1179 tests (1168/11),
  audit 240/240 (569 skipped), dist 25,551,214 B (SHA `a35f378a…`), gate
  `--extended` ALL GREEN.
- **C4: for-loops over scan with take_while/skip_while (v2.931):**
  `for x in v.iter().scan(init, |st, y| ...).take_while(...)` and
  `.skip_while(...)` now work, alone and combined with
  `map`/`filter`/`copied`/`cloned` in any order. `skip_while` evaluates
  pre-statements/predicate only while skipping the prefix, locks
  skipping permanently at the first `false` and passes that item and all
  later ones to the body without further predicate calls. `take_while`
  ends the loop at the first `false` (item not passed to the body, scan
  closure not polled again). `continue`/`break`/counters/`None` stops
  match rustc. Example: `1153872701`. `check_for_scan` (1,469 slots,
  +323) accepts `take_while` (kind 8) and `skip_while` (kind 7) plus
  `map`/`filter`/`copied`/`cloned`; `skip_while` keeps persistent `skip`
  (init 1) and per-iteration `proceed` (init 1) slots; `take_while` keeps
  persistent `done` (init 0) and adds `done==0` to the while condition;
  `ib += 1` stays unconditional behind the pipeline. `check_for_iter`
  dispatcher peels `take_while`/`skip_while` as well. Limits: `scan`
  must be the source, no `rev` between `scan` and `for`, source
  `Vec<scalar>` numeric, map output scalar/bool, exactly 1 pattern name;
  `take_while`/`skip_while` in sum/collect/count/any/all chains not yet
  supported. Hot frame: `check_for_scan` **1,469 (+323)**; others
  unchanged (5,042 / 14,481 / 9,919 / 12,659 / 2,787 / 4,305 / 8,045 /
  941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,140 /
  1,411 / 1,194 / 7,412). Regression
  `for_scan_take_skip_while_rustc_parity` = `1153872701 1153872701`.
  1167 tests, release fixpoint `c2 == c3` 25,519,444 B (c1 25,520,122;
  **83.9 s**; native 3,206 ms, guest1 40,584 ms, guest2 39,822 ms),
  selfhost `whole` 25,514,465 B, guest **208/1003/1,328 MiB** (peak
  1,328 MiB, reserve 720 MiB), browser big ok (Chrome 159, gz 3.78 MB,
  compiler 24.3 MB), J5 454 / 10,011 ms / 1,328 MiB, J1 1234 tests / 24
  suites, dashboard 1178 tests (1167/11), audit 240/240 (568 skipped),
  dist 25,520,122 B (SHA `b035600f…`), gate `--extended` ALL GREEN.
- **C4: for-loops over scan adapters (map/filter) (v2.930):**
  `for x in v.iter().scan(init, |st, y| ...).filter(...).map(...)` and
  all `map`/`filter`/`copied`/`cloned` combinations after `scan` now
  work. The for pattern binds to the final adapter value;
  filter-rejected items skip the body but advance safely; `continue`
  counts the index exactly once (rewrite + unconditional `ib += 1`),
  `break` ends the loop, `None` from the scan closure also ends it.
  Counter/pre-statements in scan and adapter closures match rustc.
  Example: `3811094`. `check_for_scan` (1,146 slots, +434) peels
  `copied`/`cloned` and `map`/`filter`, analyzes adapters (map into
  fresh slot, filter bool predicate, pre-statements), binds the for
  pattern to `val_slot`/`val_ty` and wraps the for-body backwards around
  adapters; `check_for_iter` detects `scan` behind adapters and routes
  to `check_for_scan`. Limits: `scan` must be the source, no
  `take_while`/`skip_while`/`rev` between `scan` and `for`, source
  `Vec<scalar>` numeric, map output scalar/bool, exactly 1 pattern name.
  Hot frames: `check_for_iter` **5,042 (+64)**, `check_for_scan`
  **1,146 (+434)**; others unchanged (14,481 / 9,919 / 12,659 / 2,787 /
  4,305 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49 / 1,140 / 1,411 / 1,194 / 7,412). Regression
  `for_scan_adapters_rustc_parity` = `3811094 3811094`. 1166 tests,
  release fixpoint `c2 == c3` 25,502,544 B (c1 25,503,222; **83.6 s**;
  native 3,330 ms, guest1 40,904 ms, guest2 39,080 ms), selfhost `whole`
  25,497,565 B, guest **208/1002/1,327 MiB** (peak 1,327 MiB, reserve
  721 MiB), browser big ok (Chrome 159, gz 3.77 MB, compiler 24.3 MB),
  J5 454 / 9,778 ms / 1,327 MiB, J1 1233 tests / 24 suites, dashboard
  1177 tests (1166/11), audit 240/240 (567 skipped), dist 25,503,222 B
  (SHA `018abc09…`), gate `--extended` ALL GREEN.
- **C4: scan adapters (map/filter) for sum (v2.929):**
  `v.iter().scan(init, |st, x| ...)` with `map`/`filter` adapters after
  `scan` before `.sum()` now works: `scan().map().sum()`,
  `scan().filter().sum()`, `scan().filter().map().sum()`,
  `scan().map().filter().sum()`, including `None` stops,
  counters/pre-statements and `i32`/`f64`. Filter-rejected items advance
  safely; accumulator type is the final map type (`val_ty`). Examples:
  f1 `418056`, f2 `12441`. `infer_iter_scan_sum` (1,140 slots, +467)
  peels `copied`/`cloned` identity and `map`/`filter`, analyzes adapters
  (map into fresh numeric slot, filter bool predicate, pre-statements)
  and wraps them backwards around `acc += val_slot`; new payload slot
  `yv`; `ib += 1` sits unconditionally after the pipeline in the `Some`
  branch, `None` sets `done`. Limits: `scan` must be the source (no
  `filter`/`map` before `scan`), no `take_while`/`skip_while`/`rev`
  between `scan` and `sum`, source `Vec<scalar>` numeric variable/field
  (no temporary `vec![..].iter().scan`), map output numeric. Hot frame:
  `infer_iter_scan_sum` **1,140 (+467)**; others unchanged (14,481 /
  9,919 / 12,659 / 2,787 / 4,305 / 4,978 / 8,045 / 941 / 652 / 642 / 108 /
  1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 1,411 / 712 / 1,194 / 7,412).
  Regression `iter_scan_sum_adapters_rustc_parity` = `418056 418056
  12441 12441`. 1165 tests, release fixpoint `c2 == c3` 25,477,944 B
  (c1 25,478,622; **86.9 s**; native 3,292 ms, guest1 41,952 ms, guest2
  41,317 ms), selfhost `whole` 25,472,965 B, guest **208/1001/1,326 MiB**
  (peak 1,326 MiB, reserve 722 MiB), browser big ok (Chrome 159, gz 3.77
  MB, compiler 24.3 MB), J5 454 / 9,578 ms / 1,326 MiB, J1 1232 tests /
  24 suites, dashboard 1176 tests (1165/11), audit 240/240 (566 skipped),
  dist 25,478,622 B (SHA `4d77696d…`), gate `--extended` ALL GREEN.
- **C4: scan adapters (map/filter) for count/any/all (v2.928):**
  `v.iter().scan(init, |st, x| ...)` with `map`/`filter` adapters after
  `scan` before `.count()`, `.any(|y| ...)` and `.all(|y| ...)` now works
  in any order: `scan().filter().count()`, `scan().map().count()`,
  `scan().filter().map().count()`, `scan().filter().any()`,
  `scan().map().any()`, `scan().filter().map().all()`, including `None`
  stops, counters/pre-statements and short-circuit. Filter-rejected items
  advance safely (no infinite loop); short-circuit stops the scan closure
  immediately like rustc. Examples: f1 `2421`, f2 `144122443`.
  `infer_iter_scan_term` (1,411 slots, +410) peels `copied`/`cloned`
  identity and `map`/`filter`, analyzes adapters (map into fresh slot,
  filter bool predicate, pre-statements) and wraps them backwards around
  the terminal kernel; `ib += 1` sits unconditionally after the pipeline
  in the `Some` branch. Limits: `scan` must be the source (no
  `filter`/`map` before `scan`), no `take_while`/`skip_while`/`rev`
  between `scan` and terminal, source `Vec<scalar>` numeric, payload
  scalar/bool. Hot frames: `infer_chain` **14,481 (-7)**,
  `infer_iter_scan_term` **1,411 (+410)**; others unchanged (9,919 /
  12,659 / 2,787 / 4,305 / 4,978 / 8,045 / 941 / 652 / 642 / 108 / 1,561 /
  2,073 / 351 / 302 / 6,198 / 49 / 673 / 712 / 1,194 / 7,412). Regression
  `iter_scan_terminal_adapters_rustc_parity` = `2421 2421 144122443
  144122443`. 1164 tests, release fixpoint `c2 == c3` 25,453,675 B
  (c1 25,454,353; **69.9 s**; native 2,532 ms, guest1 32,923 ms, guest2
  34,133 ms), selfhost `whole` 25,448,696 B, guest **208/1000/1,325 MiB**
  (peak 1,325 MiB, reserve 723 MiB), browser big ok (Chrome 159, gz 3.77
  MB, compiler 24.3 MB), J5 454 / 9,864 ms / 1,325 MiB, J1 1231 tests /
  24 suites, dashboard 1175 tests (1164/11), audit 240/240 (565 skipped),
  dist 25,454,353 B (SHA `d0740bb7…`), gate `--extended` ALL GREEN.
- **C4: Iterator::scan for count/any/all (v2.927):**
  `v.iter().scan(init, |st, x| ...).count()`, `.any(|y| ...)` and
  `.all(|y| ...)` work over `Vec<scalar>` sources with numeric state and
  scalar/bool `Some` payload. State persists across iterations; the
  Option body is evaluated via `option_field_values` including
  pre-statements. `count` counts `Some` payloads until the first `None`
  (i32 result as usize substitute); `any`/`all` bind the payload,
  evaluate the predicate including pre-statements and stop immediately
  on the first match (`any` -> true) or mismatch (`all` -> false) — the
  stop slot also ends further scan closure calls, so counters and side
  effects match rustc. A `None` from the scan closure ends all three
  terminals. Empty source: `count` 0, `any` false, `all` true. Examples:
  f1 `4420`, f2 `10134442`. New helper `infer_iter_scan_term` (1,001
  slots) with dispatch in the `any`/`all`/`count` branch of `infer_chain`.
  Limits: only a direct terminal right after `scan` (no `map`/`filter`
  adapters), source `Vec<scalar>` numeric, payload scalar/bool, no
  `rev`/`filter` before `scan`. Hot frames: `infer_chain` **14,488 (+47)**,
  new helper 1,001; others unchanged (9,919 / 12,659 / 2,787 / 4,305 /
  4,978 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49 / 673 / 712 / 1,194 / 7,412). Regression
  `iter_scan_count_any_all_rustc_parity` = `4420 4420 10134442 10134442`.
  1163 tests, release fixpoint `c2 == c3` 25,431,667 B (c1 25,432,345;
  **69.6 s**; native 2,603 ms, guest1 34,278 ms, guest2 32,471 ms),
  selfhost `whole` 25,426,688 B, guest **208/1000/1,324 MiB** (peak
  1,324 MiB, reserve 724 MiB), browser big ok (Chrome 159, gz 3.76 MB,
  compiler 24.3 MB), J5 454 / 7,766 ms / 1,324 MiB, J1 1230 tests / 24
  suites, dashboard 1174 tests (1163/11), audit 240/240 (564 skipped),
  dist 25,432,345 B (SHA `64b14420…`), gate `--extended` ALL GREEN.
- **D4: env::set_var/remove_var no-op mock (v2.926):**
  Both functions (`env::` and `std::env::`) previously compiled to
  `TExpr::Unreachable(Ty::Unit)` and trapped at runtime. They now
  evaluate their arguments and return `TExpr::Unit` (no-op mock):
  `set_var(key, value)` checks arity 2 and evaluates key and value as
  string/path expressions (`is_str_operand` + `str_slots`, otherwise
  `infer` with `Ty::Str`); `remove_var(key)` checks arity 1 and
  evaluates the key. The mock environment remains statically empty
  (`env::var` always `Err`, `env::var_os` always `None`); `set_var`
  followed by `env::var` still yields `Err` (documented boundary).
  Example `f(n) = 7` for n=0/5. Hot frame: `infer_call` **9,919 (+232)**;
  others unchanged (14,441 / 12,659 / 2,787 / 4,305 / 4,978 / 8,045 / 941 /
  652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 673 / 712 /
  1,194 / 7,412). Regression
  `env_set_remove_var_noop_rustc_parity` = `7 7`. 1162 tests, release
  fixpoint `c2 == c3` 25,368,940 B (c1 25,369,618; **67.1 s**; native
  2,516 ms, guest1 32,615 ms, guest2 31,628 ms), selfhost `whole`
  25,363,961 B, guest **207/997/1,321 MiB** (peak 1,321 MiB, reserve
  727 MiB), browser big ok (Chrome 159, gz 3.75 MB, compiler 24.2 MB),
  J5 454 / 7,616 ms / 1,321 MiB, J1 1229 tests / 24 suites, dashboard
  1173 tests (1162/11), audit 240/240 (563 skipped), dist 25,369,618 B
  (SHA `20398ac4…`), gate `--extended` ALL GREEN.
- **D4: thread::available_parallelism, yield_now and panicking (v2.925):**
  `thread::available_parallelism()`/`std::thread::available_parallelism()`/
  `core::thread::available_parallelism()` returns a mock
  `Result<NonZeroUsize, Error>` with value `1`. Chains with rustc
  parity: `.is_ok()` -> `true`, `.is_err()` -> `false`, `.unwrap()`/
  `.expect("..")` -> `NonZeroUsize` value `1`, `.get()` on `unwrap()`/
  `expect()` chains -> `1` (usize as i32). Examples: `is_ok`,
  `is_err() == false`, `unwrap().get() >= 1`, `expect("cpu").get() >= 1`,
  `unwrap().get() > 0`. `thread::yield_now()`/`std::thread::yield_now()`/
  `core::thread::yield_now()` is a no-op (`Unit`); `thread::panicking()`/
  `std::thread::panicking()`/`core::thread::panicking()` returns `false`.
  Example `f(n) = 127` for n=0/3. New helper
  `is_thread_avail_parallel_name`; branches in `infer_call`; early chain
  block in `infer_chain` handles `is_ok`/`is_err`/`unwrap`/`expect` and
  `get` on `unwrap()`/`expect()` chains (expected message evaluated).
  Limits: mock `1` (not real CPU count), no `let` Result local, no
  further Result methods, `thread::spawn` rejected. Hot frame:
  `infer_chain` **14,441 (+204)**; others unchanged (12,659 / 2,787 /
  4,305 / 4,978 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 /
  302 / 6,198 / 49 / 673 / 712 / 1,194 / 7,412). Regression
  `thread_available_parallelism_yield_panicking_rustc_parity` = `127
  127`. 1161 tests, release fixpoint `c2 == c3` 25,353,549 B
  (c1 25,354,227; **62.8 s**; native 2,489 ms, guest1 29,297 ms, guest2
  30,735 ms), selfhost `whole` 25,348,570 B, guest **207/997/1,321 MiB**
  (peak 1,321 MiB, reserve 727 MiB), browser big ok (Chrome 159, gz 3.75
  MB, compiler 24.2 MB), J5 454 / 7,869 ms / 1,321 MiB, J1 1228 tests /
  24 suites, dashboard 1172 tests (1161/11), audit 240/240 (562 skipped),
  dist 25,354,227 B (SHA `06c64d38…`), gate `--extended` ALL GREEN.
- **C4: scan collect with map/filter adapters (v2.924):**
  `v.iter().scan(init, |st, x| ...).collect()` and chains with optional
  `map`/`filter` adapters after `scan` (`.scan(..).map(..).collect()`,
  `.scan(..).filter(..).map(..).collect()`, `.scan(..).map(..).filter(..).collect()`,
  plus `.copied()`/`.cloned()` identity) work over `Vec<scalar>` sources
  with numeric state and scalar/bool payload. State persists across
  iterations; Option body evaluated via `option_field_values`; `Some`
  binds payload and runs adapters in correct order; `None` sets `done`
  and stops; Some payloads are collected. Examples: f1 `1788504`,
  f2 `41060`. New helper `lower_scan_collect` (1,194 slots) with dispatch
  in `check_let_vec` before `lower_iter_collect_chain`. Limits: `scan`
  must be the source (no `filter`/`map` before `scan`), source/state/output
  scalar/bool (no String/Named), no `rev`. Hot frames: previous hot
  frames unchanged (14,237 / 12,659 / 2,787 / 4,305 / 4,978 / 8,045 / 941 /
  652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 / 6,198 / 49 / 673 / 712);
  new `lower_scan_collect` 1,194, `check_let_vec` 7,412. Regression
  `iter_scan_collect_rustc_parity` = `1788504 1788504 41060 41060`.
  1160 tests, release fixpoint `c2 == c3` 25,338,220 B (c1 25,338,898;
  **74.7 s**; native 2,535 ms, guest1 36,388 ms, guest2 35,540 ms),
  selfhost `whole` 25,333,241 B, guest **207/997/1,320 MiB** (peak
  1,320 MiB, reserve 728 MiB), browser big ok (Chrome 159, gz 3.75 MB,
  compiler 24.2 MB), J5 454 / 7,969 ms / 1,320 MiB, J1 1227 tests / 24
  suites, dashboard 1171 tests (1160/11), audit 240/240 (561 skipped),
  dist 25,338,898 B (SHA `ebd55665…`), gate `--extended` ALL GREEN.
- **C4: Iterator::scan for sum and for-loops (v2.923):**
  `v.iter().scan(init, |st, x| ...)` works for `.sum()` and
  `for x in v.iter().scan(...)` over `Vec<scalar>` (`i32`/`i64`/`f64`).
  The closure has two params `|st, x|`, state `st` is mutable
  (`*st += *x`), the initial value `init` lives in a state slot across
  iterations. Closure bodies return an Option (`Some(v)`/`None`,
  `if cond { Some(v) } else { None }`, blocks with prefix statements +
  tail option); `Some` yields the payload (sum or for-body with bound
  pattern), `None` ends the loop early (done slot in the while
  condition). `for`-scan supports `continue`/`break` and side-effect
  counters. Examples: f1 `20`, f2 `4044`, f3 `1750`, f4 `3630`,
  f5 `103`. New helpers `infer_iter_scan_sum` (673 slots; dispatch in
  the `sum` branch) and `check_for_scan` (712 slots; early `scan`
  branch in `check_for_iter`). Both bind mutable `st` to the state slot
  and `x` to the element load, infer payload type from the first
  `Some(..)` argument and use `option_field_values(body, pay_ty, "",
  "scan")` including prefix statements. Limits: only direct `.sum()`
  terminal and `for` (no map/filter/collect after scan), state/source
  numeric, for-payload scalar/bool, no rev/filter before scan. Hot
  frames: `infer_chain` **14,237 (+20)**, `check_for_iter` **4,978
  (+14)**; new helpers 673/712; others unchanged (12,659 / 2,787 /
  4,305 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 / 302 /
  6,198 / 49). Regression `iter_scan_sum_and_for_rustc_parity` =
  `20 20 4044 4044 1750 3630 103`. 1159 tests, release fixpoint
  `c2 == c3` 25,268,527 B (c1 25,269,205; **78.6 s**; native 2,656 ms,
  guest1 38,293 ms, guest2 37,363 ms), selfhost `whole` 25,263,548 B,
  guest **207/994/1,317 MiB** (peak 1,317 MiB, reserve 731 MiB),
  browser big ok (Chrome 159, gz 3.74 MB, compiler 24.1 MB), J5 454 /
  8,116 ms / 1,317 MiB, J1 1226 tests / 24 suites, dashboard 1170
  tests (1159/11), audit 240/240 (560 skipped), dist 25,269,205 B
  (SHA `d3088bf8…`), gate `--extended` ALL GREEN.
- **D4: env::set_current_dir Result methods (v2.922):**
  `env::set_current_dir(path)`/`std::env::set_current_dir(path)` evaluates
  its argument (string literal/variable/`Path::new(..)`/`PathBuf`) and
  returns a mock `Result<(), Error>` with success. Chains with rustc
  parity: `.is_ok()` -> `true`, `.is_err()` -> `false`, `.unwrap()`,
  `.expect("..")`, `.unwrap_or(..)`, `.unwrap_or_default()` -> `()`;
  arguments and the `.expect` message are evaluated. Example `f(n) = 7`
  for n=0/5. New helper `is_env_set_current_dir_name`; `infer_call`
  checks arity (exactly 1 argument), evaluates string/path expressions
  via `str_slots` (otherwise `infer` with `Ty::Str`) and returns
  `TExpr::Unit`. An early chain handler in `infer_chain` handles
  `is_ok`/`is_err`/`unwrap`/`expect`/`unwrap_or`/`unwrap_or_default`
  directly (unknown methods produce a German diagnostic). Limits: no
  `let` Result local, no `unwrap_or_else`, no `unwrap_or(())`; the mock
  always succeeds. Hot frames: `infer_chain` **14,217 (+226)** from the
  early set_current_dir chain block; others unchanged (12,659 / 2,787 /
  4,305 / 4,964 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073 / 351 /
  302 / 6,198 / 49). Regression
  `env_set_current_dir_result_methods_rustc_parity` = `7 7`. 1158 tests,
  release fixpoint `c2 == c3` 25,177,596 B (c1 25,178,274; **71.1 s**;
  native 2,620 ms, guest1 33,132 ms, guest2 35,031 ms), selfhost `whole`
  25,172,617 B, guest **206/991/1,313 MiB** (peak 1,313 MiB, reserve
  735 MiB), browser big ok (Chrome 159, gz 3.73 MB, compiler 24.0 MB),
  J5 454 / 8,216 ms / 1,313 MiB, J1 1225 tests / 24 suites, dashboard
  1169 tests (1158/11), audit 240/240 (559 skipped), dist 25,178,274 B
  (SHA `51cbd79c…`), gate `--extended` ALL GREEN.
- **D4: thread::current().name() (v2.921):**
  Returns static `Some("main")` (`Option<&str>`). Supported chains with
  rustc parity: `is_some()`, `is_none()`, `unwrap()`, `expect("name")`,
  `unwrap_or("x")`, `unwrap_or_default()`, `== Some("main")`,
  `!= Some("other")`, `unwrap().len()`, `map(|x| x.len()).unwrap_or(0)`,
  `is_some_and(|x| x == "main")` and `is_none_or(|x| x == "main")`.
  Example `f(n) = 7677` for n=0/5. New helper `is_thread_name_expr`
  (49 slots) recognizes `Chain { recv: Call(thread::current|
  std::thread::current|core::thread::current), method: "name", args: [] }`.
  `str_opt_chain_src` accepts the source as an Option<String> chain;
  `opt_str_chain_parts` (6,198 slots) returns tag `1` plus string slots
  for `"main"`. Limits: only the direct chain (no separate handle);
  `thread::spawn` stays rejected for the WASM target. Hot frames
  unchanged (13,991 / 12,659 / 2,787 / 4,305 / 4,964 / 8,045 / 941 / 652 /
  642 / 108 / 1,561 / 2,073 / 351 / 302). Regression
  `thread_name_chain_rustc_parity` = `7677 7677`. 1157 tests, release
  fixpoint `c2 == c3` 25,154,522 B (c1 25,155,198; **63.4 s**; native
  2,523 ms, guest1 29,318 ms, guest2 31,353 ms), selfhost `whole`
  25,149,541 B, guest **206/990/1,312 MiB** (peak 1,312 MiB, reserve
  736 MiB), browser big ok (Chrome 159, gz 3.73 MB, compiler 24.0 MB),
  J5 454 / 7,982 ms / 1,312 MiB, J1 1224 tests / 24 suites, dashboard
  1168 tests (1157/11), audit 240/240 (558 skipped), dist 25,155,198 B
  (SHA `cc56a79c…`), gate `--extended` ALL GREEN.
- **C4: take_while/skip_while for-loops (v2.920):**
  `for x in v.iter().take_while(|x| ...)` and `skip_while` work for
  `Vec<i32>`/`Vec<String>`, including closure captures and `&mut`
  counters, `break`/`continue`, and combinations with `filter`/`map`
  in any order (`filter(...).take_while(...).map(...)`,
  `take_while(...).filter(...).map(...)`, `skip_while(...).filter(...).map(...)`)
  with rustc semantics: `take_while` evaluates the predicate up to and
  including the first `false` and stops the loop; `skip_while` evaluates
  only while skipping the prefix and processes all elements from the
  first `false` without further predicate calls. Examples: f1 `7243985`,
  f2 `411015`. `check_for_iter` peel accepts `take_while`/`skip_while`
  alongside `map`/`filter`; `for_peel_map_closure` assigns kind 2/3,
  `for_map_stage_prep` infers bool predicates (`for-take_while`/
  `for-skip_while`). In the non-rt pipeline, `take_while` sets a shared
  `done` slot on `false` (init 0, `done == 0` in the while condition,
  pre-statements before the if); `skip_while` uses per-stage `skip` and
  `proceed` slots (init `skip=1`), pre-statements/predicate run only
  while `skip==1`, on `false` it sets `skip=0` and `proceed=1`, then the
  body runs without further predicate calls. Combining with
  `take`/`skip`/`enumerate`/`step_by` is rejected in German. Hot frames:
  `check_for_iter` **4,964 (+301)**, `for_map_stage_prep` 351,
  `for_runtime_wrap` 302; others unchanged (13,991 / 12,659 / 2,787 /
  4,305 / 8,045 / 941 / 652 / 642 / 108 / 1,561 / 2,073). Regression
  `iter_take_skip_while_for_rustc_parity` = `7243985 7243985 411015
  411015`. 1156 tests, release fixpoint `c2 == c3` 25,149,935 B
  (c1 25,150,611; **63.6 s**; native 2,424 ms, guest1 30,617 ms, guest2
  30,309 ms), selfhost `whole` 25,144,954 B, guest **206/990/1,312 MiB**
  (peak 1,312 MiB, reserve 736 MiB), browser big ok (Chrome 159, gz 3.73
  MB, compiler 24.0 MB), J5 454 / 7,682 ms / 1,312 MiB, J1 1223 tests /
  24 suites, dashboard 1167 tests (1156/11), audit 240/240 (557 skipped),
  dist 25,150,611 B (SHA `58fcaaa8…`), gate `--extended` ALL GREEN.
- **C4: take_while/skip_while collect (v2.919):**
  `v.iter().take_while(|x| ...).map(|x| *x).collect()`, `skip_while` likewise,
  plus `.copied()`/`.cloned()` chains and `Vec<String>` work. Combinations
  with `filter`/`map` in any order (`filter(...).take_while(...).map(...)`,
  `take_while(...).filter(...).map(...)`, `skip_while(...).filter(...).map(...)`) keep
  rustc semantics: `take_while` evaluates the predicate up to and
  including the first `false` (including side effects/pre-statements) and
  only includes `true` elements; `skip_while` evaluates only while
  skipping the prefix and includes all elements from the first `false`
  without further predicate calls. Examples: f1 `3470424`, f2 `33462`,
  f3 `313305226`. `lower_iter_collect_chain` gained adapter kinds 7
  (`skip_while`) and 8 (`take_while`) plus `.copied()`/`.cloned()` identity
  in the peel. `take_while` creates a `done` slot (init 0), adds
  `done == 0` to the while condition and wraps the body as
  `if pred { body } else { done = 1 }` (pre-statements before the if).
  `skip_while` creates `skip` (init 1) and `proceed` slots; pre-statements
  and predicate run inside `if skip == 1`, on `false` set `skip = 0` and
  `proceed = 1`; `body` runs only when `proceed == 1`. Limits:
  `Vec<scalar/String>` only, no `rev` with take_while/skip_while. Hot
  frames unchanged (13,991 / 12,659 / 2,787 / 4,305 / 4,663 / 8,045 / 941 /
  652 / 642 / 108 / 1,561 / 2,073). Regression
  `iter_take_skip_while_collect_rustc_parity` = `3470424 3470424 33462
  313305226`. 1155 tests, release fixpoint `c2 == c3` 25,134,103 B
  (c1 25,134,779; **59.0 s**; native 2,492 ms, guest1 28,252 ms, guest2
  27,979 ms), selfhost `whole` 25,129,122 B, guest **206/989/1,311 MiB**
  (peak 1,311 MiB, reserve 737 MiB), browser big ok (Chrome 159, gz 3.72
  MB, compiler 24.0 MB), J5 454 / 7,789 ms / 1,311 MiB, J1 1222 tests /
  24 suites, dashboard 1166 tests (1155/11), audit 240/240 (556 skipped),
  dist 25,134,779 B (SHA `b323ae0f…`), gate `--extended` ALL GREEN.
- **C4: take_while/skip_while sum for Vec<scalar> (v2.918):**
  `v.iter().take_while(|x| ...).sum()` and
  `v.iter().skip_while(|x| ...).sum()` work for
  `Vec<i32>`/`Vec<i64>`/`Vec<f64>`, including closure captures and
  `&mut` counters (side effects like rustc: `take_while` calls the
  predicate up to and including the first `false` and sums only the
  `true` elements; `skip_while` skips until the first `false` whose
  predicate still runs, then sums the rest including that element in a
  second loop). Examples: `f1 = 72444`, i64 `130`, f64 `100`. New helpers
  `infer_iter_while_sum` (642 slots) and `infer_iter_while_sum_opt` (108
  slots, extracted from `infer_chain`); dispatch in the `sum` branch before
  the filter peel. Limits: `.sum()` only (no `.collect()`/`for`/String/
  Named), `Vec<scalar>` only. Hot frames: `infer_chain` 13,991 (+20),
  `infer_methodcall` 12,659, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 8,045, `check_stmt` 941,
  `check_iflet_find_map` 652, `parse_unary_and_cast` 1,561. Regression
  `iter_take_skip_while_sum_rustc_parity` = `72444 72444 130 100`. 1154
  tests, release fixpoint `c2 == c3` 25,116,704 B (c1 25,117,380;
  **66.0 s**; native 2,514 ms, guest1 30,703 ms, guest2 32,586 ms),
  selfhost `whole` 25,111,723 B, guest **206/988/1,310 MiB** (peak
  1,310 MiB, reserve 738 MiB), browser big ok (Chrome 159, gz 3.72 MB,
  compiler 24.0 MB), J5 454 / 8,125 ms / 1,310 MiB, J1 1221 tests / 24
  suites, dashboard 1165 tests (1154/11), audit 240/240 (555 skipped),
  dist 25,117,380 B (SHA `2936799a…`), gate `--extended` ALL GREEN.
- **D4: env::current_exe and process::id (v2.917):**
  `std::env::current_exe()` / `env::current_exe()` returns a static
  `Result<PathBuf, Error>` with absolute mock path `/wrs_exe` (handled
  alongside `current_dir` via `is_env_current_dir_exe` in `is_path_expr`,
  `is_str_operand`, `str_slots` for `unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_default`/`unwrap_or_else` and `is_ok`/`is_err`). Parity for
  `is_ok()`, `is_err() == false`, `unwrap().is_absolute()`,
  `as_os_str().len() > 0`, `ends_with(..) == false`,
  `unwrap_or_default()` (non-empty), `unwrap_or_else(|_| ...)` and
  `unwrap_or(...)`. `std::process::id()` / `process::id()` returns
  deterministic mock `1` (`i32`); `id > 0`, `process::id() == id` and
  `let pid: u32 = process::id(); pid >= 1` match rustc; `thread::current().id()`
  comparisons are covered too. Hot frames: `infer_chain` 13,971 (+2),
  `infer_methodcall` 12,659, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` **8,045** (+17 from current_exe
  branches), `check_stmt` 941, `check_iflet_find_map` 652,
  `parse_unary_and_cast` 1,561. Regression
  `env_current_exe_process_id_rustc_parity` = `4095 4095 1 1`. 1153 tests,
  release fixpoint `c2 == c3` 25,081,797 B (c1 25,082,473; **58.9 s**;
  native 2,405 ms, guest1 29,418 ms, guest2 26,882 ms), selfhost `whole`
  25,076,816 B, guest **205/986/1,308 MiB** (peak 1,308 MiB, reserve
  740 MiB), browser big ok (Chrome 159, gz 3.72 MB, compiler 23.9 MB),
  J5 454 / 7,745 ms / 1,308 MiB, J1 1220 tests / 24 suites, dashboard 1164
  tests (1153/11), audit 240/240 (554 skipped), dist 25,082,473 B
  (SHA `10cf6a58…`), gate `--extended` ALL GREEN.
- **C4: Iterator::inspect via filter desugaring (v2.916):**
  `it.inspect(|x| { ...; })` works across all existing filter chains:
  `.inspect(..).sum()`, `.inspect(..).count()`, `.inspect(..).filter(..).count()`,
  `.inspect(..).map(..).collect()`, `for` loops incl. `break`/laziness,
  `.filter(..).inspect(..).sum()` (double filter), `.inspect(..).any(..)`/
  `.all(..)`/`.position(..)` and struct elements
  (`ps.iter().inspect(|q| { h += q.a; })`). Side effects run per element
  like rustc (`110519`, `3034580`, rustc-identical, break behavior
  included). Parser desugaring in the chain postfix of
  `parse_unary_and_cast`: `inspect` with one closure becomes `filter`
  whose closure body is wrapped by new free helper `inspect_wrap_true`
  as a block ending in `Tail BoolLit(true)` (block bodies reused; an
  existing tail expression is converted via `split_last_tail`). This
  reuses the entire filter infrastructure (laziness, early stop, double
  filters, side-effect order, Vec/String/struct elements). Hot frames
  unchanged (13,969 / 12,659 / 2,787 / 4,305 / 4,663 / 8,028 / 941);
  `check_iflet_find_map` 652, `parse_unary_and_cast` 1,561. Regression
  `iter_inspect_rustc_parity` = `110519 110519 3034580 3034580`. 1152
  tests, release fixpoint `c2 == c3` 25,080,844 B (c1 25,081,520;
  **64.6 s**; native 2,486 ms, guest1 29,574 ms, guest2 32,204 ms),
  selfhost `whole` 25,075,863 B, guest **205/986/1,308 MiB** (peak
  1,308 MiB, reserve 740 MiB), browser big ok (Chrome 159, gz 3.72 MB,
  compiler 23.9 MB), J5 454 / 9,650 ms / 1,308 MiB, J1 1219 tests / 24
  suites, dashboard 1163 tests (1152/11), audit 240/240 (553 skipped),
  dist 25,081,520 B (SHA `7fc36c56…`), gate `--extended` ALL GREEN.
- **C4: Iterator::find_map on iter/filter chains (v2.915):**
  `if let Some(q) = v.iter().find_map(|x| ...)` with optional
  `.filter(|x| ...)` works for `Vec<i32>`/`Vec<String>`/`Vec<Struct>`:
  closure bodies `if cond { Some(e) } else { None }` (including nested
  if/match desugaring and direct `Some(..)`) with scalar/bool/f64/String
  payloads (`Some(*x * 10)`, `Some(*x > 3)`, `Some(*x as f64 / 2.0)`,
  `Some(format!("v{}", *x))`, `Some(x.clone())`, `Some(p.a * 2)`).
  Filter predicates reuse the element-load base, are lazy, stop early
  after the first `Some`, and side-effect counters match rustc (`addc`:
  22 + 2*1000 = 2022). New helpers `find_map_tail_expr`,
  `find_map_some_arg_expr`, `alloc_find_elem_loads`,
  `check_iflet_find_map` (652 slots); dispatch in `check_stmt1_iflet`.
  Payload type comes from the first `Some(..)` argument (`is_str_operand`
  or probe `infer`), then `option_field_values(body, pty, "", "find_map")`;
  binds are 1 slot (scalar) or `CompositeId::Str` (2 slots); filter via
  `infer_filter_pred`; loop condition `ib < len && found == 0`. Limits:
  if-let form only, payload scalar/String only, block bodies with prefix
  `let` statements not supported. Hot frames unchanged (13,969 / 12,659 /
  2,787 / 4,305 / 4,663 / 8,028 / 941); new `check_iflet_find_map` 652.
  Regression `iter_find_map_rustc_parity` = `161 5150 5150 25 2022` + 2
  negative checks. 1151 tests, release fixpoint `c2 == c3` 25,074,867 B
  (c1 25,075,543; **64.2 s**; native 2,531 ms, guest1 28,264 ms, guest2
  33,187 ms), selfhost `whole` 25,069,886 B, guest **205/986/1,307 MiB**
  (peak 1,307 MiB, reserve 741 MiB), browser big ok (Chrome 159, gz 3.71
  MB, compiler 23.9 MB), J5 454 / 6,975 ms / 1,307 MiB, J1 1218 tests /
  24 suites, dashboard 1162 tests (1151/11), audit 240/240 (552 skipped),
  dist 25,075,543 B (SHA `7efdc32b…`), gate `--extended` ALL GREEN.
- **D4: process::exit and env::temp_dir (v2.914):**
  `std::process::exit(code)` / `process::exit(code)` evaluate `code` as
  `i32` (including side effects) and end in a trap (`TExpr::Unreachable`
  with the expected result type); tail forms like
  `fn die(n: i32) -> i32 { std::process::exit(n) }` and
  `if n > 0 { std::process::exit(1) } else { 2 }` work. Wrong arity and
  non-i32 code are rejected in German. Trap parity with rustc exit codes
  (like `process::abort`). `std::env::temp_dir()` / `env::temp_dir()`
  returns a static PathBuf `/tmp` (Path is a String alias), handled in
  `str_slots`, `is_str_operand`, `is_path_expr` and `check_let_str_fill`;
  `src_has_path_ends` detects `env::temp_dir(`. Works with `is_absolute()`,
  `as_os_str().len()`, `join(format!(..))`, `ends_with(..)`,
  `display().to_string()`, `to_str().is_some()`,
  `to_string_lossy().to_string()`, `file_name().is_some()` and
  `fs::write`/`fs::read_to_string`/`fs::remove_file` on
  `env::temp_dir().join(..)`. Hot frames: `infer_chain` 13,969,
  `infer_methodcall` 12,659, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` **8,028** (+55 from the temp_dir
  branch), `check_stmt` 941. Regression
  `env_temp_dir_and_process_exit_rustc_parity` = `127 127 3 3 6 0 -6 TRAP
  TRAP TRAP` + 2 negative checks. 1150 tests, release fixpoint
  `c2 == c3` 25,015,152 B (c1 25,015,828; **63.3 s**; native 2,528 ms,
  guest1 29,463 ms, guest2 31,033 ms), selfhost `whole` 25,010,171 B,
  guest **205/983/1,304 MiB** (peak 1,304 MiB, reserve 744 MiB), browser
  big ok (Chrome 159, gz 3.70 MB, compiler 23.9 MB), J5 454 / 7,634 ms /
  1,304 MiB, J1 1217 tests / 24 suites, dashboard 1161 tests (1150/11),
  audit 240/240 (551 skipped), dist 25,015,828 B (SHA `78f14c5d…`),
  gate `--extended` ALL GREEN.
- **C3: supertrait bounds in generic calls (v2.913):**
  `trait B: A` bounds in `fn call<T: B>` and `where T: B` check all methods
  including the super chain and allow calling inherited methods
  (`t.a()`/`t.da()`), default methods, multiple supertraits (`D: A + B`),
  transitive chains (`C: B`) and dyn dispatch (`&dyn B`). Negative cases
  report the missing direct or super method (`methode 'a' fehlt`).
  `FnCx::bound_check_named` now uses `trait_all_methods(tr)` instead of raw
  `tr_req_meta` markers (`\u{1}super:A`). Hot frames unchanged (13,969 /
  12,659 / 2,787 / 4,305 / 4,663 / 7,973 / 941). Regression
  `supertrait_bounds_rustc_parity` = rustc-identical `10 11 30 40 110 110` /
  `20 21 45 55 120 125` (n=0/5) + 2 negative checks. 1149 tests, release
  fixpoint `c2 == c3` 25,003,440 B (c1 25,004,116; **61.4 s**; native
  2,471 ms, guest1 29,613 ms, guest2 29,070 ms), selfhost `whole`
  24,998,459 B, guest **205/976/1,294 MiB** (peak 1,294 MiB, reserve
  754 MiB), browser big ok (Chrome 159, gz 3.70 MB), J5 454 / 7,391 ms /
  1,294 MiB, J1 1216 tests / 24 suites, dashboard 1160 tests (1149/11),
  audit 240/240 (550 skipped), dist 25,004,116 B (SHA `3fbcaed3…`), gate
  `--extended` ALL GREEN.
- **D3: debug for nested containers (v2.912):**
  `Vec<Vec<i32>>` (`[[1, 2], [3]]`, pretty multiline, `{:8?}`
  `[[       1,        2], [       3]]`, `{:+8?}`, `{:#8?}` with 15 spaces),
  `Vec<Vec<String>>` (strings ignore width), `Vec<Option<i32>>`
  (`[Some(5), None]`, pretty, `{:8?}` `[Some(       5), None]`), 
  `Vec<Option<String>>`, `Option<Vec<i32>>` (`Some([1, 2])`, `None`, pretty,
  `{:8?}`, `{:#8?}`) and `Option<Vec<String>>`. Struct fields (`S1` a..f)
  and enum tuple/struct variants (`E1::A..G`, `E2::N`) work
  compact/pretty/width. Edge cases: `[[], [4]]`, `{:*>8?}`
  `[[], [*******4]]`, `{:08?}` `[[], [00000004]]`, `{:.2?}`
  `[[], [4]]`/`[[], ["ab"]]`, `Some([])`/pretty `Some(\n    [],\n)`.
  `scan_container_types` detects nested keys `vec_@vvec(T)`,
  `vec___opt_T`, `opt_@optvec(T)`; `container_helpers` emits `vecvec`
  double-index loops, `vec-opt` via `let e: Option<T> = x[i]` + existing
  `opt_<T>` helpers, `opt-vec` via `Some(v)` + existing `vec_<T>` helpers
  with spec variants. New `dbg_slug`/`dbg_tag_slug` sanitize helper names;
  `dbg_struct_ok`/`dbg_enum_field_class` accept nested tags (w=3/w=4);
  `container_debug_tag`/pretty struct ctag prefer field names over element
  fallback. Hot frames unchanged (13,969 / 12,659 / 2,787 / 4,305 / 4,663 /
  7,973 / 941). Regression `nested_container_debug_rustc_parity` =
  31/15/15/7/31/31/7/8191/8191 (9 exports). 1148 tests, release fixpoint
  `c2 == c3` 25,003,088 B (c1 25,003,764; **62.3 s**; native 2,530 ms,
  guest1 30,524 ms, guest2 29,029 ms), selfhost `whole` 24,998,107 B, guest
  **205/976/1,294 MiB** (peak 1,294 MiB, reserve 754 MiB), browser big ok
  (Chrome 159, gz 3.70 MB), J5 454 / 7,345 ms / 1,294 MiB, J1 1215 tests /
  24 suites, dashboard 1159 tests (1148/11), audit 240/240 (549 skipped),
  dist 25,003,764 B (SHA `54916692…`), gate `--extended` ALL GREEN.
- **D3: debug for Vec/Option payloads and fields in enum variants (v2.911):**
  `#[derive(Debug)]` enums with `Vec<i32>`, `Vec<String>`, `Vec<P>`,
  `Option<i32>`, `Option<String>` and `Option<P>` in tuple and struct
  variants now work in `{:?}`/`{:#?}` and with width propagation
  `{:8?}`/`{:#8?}`: `V([1, 2])`, `S(["a", "b"])`, `O(Some(5))`, `O(None)`,
  `OS(Some("x"))`, `N { xs: [3, 4], o: Some(7) }`, `M([1, 2], Some("a"))`,
  `VP([P { x: 3 }, P { x: 4 }])`, `OP(Some(P { x: 5 }))`; pretty
  `V(\n    [\n        1,\n        2,\n    ],\n)`, `O(\n    Some(\n        5,\n    ),\n)`,
  `N {\n    xs: [\n        3,\n        4,\n    ],\n    o: Some(\n        7,\n    ),\n}`,
  `{:#8?}` padded multiline and `{:8?}` compact. `dbg_enum_field_class`/
  `dbg_enum_class_at` classify fields by width/metadata (`F`/`N:`/`C:` tags),
  `dbg_enum_ok` checks field count (`nn == nf`) and classes, the enum
  generator binds one pattern argument per declared field (`nf`) and pretty
  arms call `__dbgp_<tag>`/`__dbgp_<tag>__<hex>` with `ind + 4`.
  `Option<Vec<...>>` in enum payloads stays rejected. Hot frames unchanged
  (13,969 / 12,659 / 2,787 / 4,305 / 4,663 / 7,973 / 941). Regression
  `enum_payload_vec_option_debug_rustc_parity` = 16383/511 (14+9 checks).
  1147 tests, release fixpoint `c2 == c3` 24,993,495 B (c1 24,994,171;
  **61.7 s**; native 2,427 ms, guest1 29,855 ms, guest2 29,126 ms), selfhost
  `whole` 24,988,514 B, guest **204/975/1,294 MiB** (peak 1,294 MiB, reserve
  754 MiB), browser big ok (Chrome 159, gz 3.70 MB), J5 454 / 7,187 ms /
  1,294 MiB, J1 1214 tests / 24 suites, dashboard 1158 tests (1147/11),
  audit 240/240 (548 skipped), dist 24,994,171 B (SHA `a04801e8…`), gate
  `--extended` ALL GREEN.
- **D3: debug for named Option<Struct/Enum> (v2.910):**
  `Option<P>` and `Option<E>` with `#[derive(Debug)]` now work in `{:?}`
  (`Some(P { x: 5, s: "ab" })`, `Some(B(7))`, `Some(A)`,
  `Some(C { y: 3 })`, `None`), `{:#?}` (multiline) and width propagation
  `{:8?}` (`Some(P { x:        5, s: "ab" })`, `Some(B(       7))`,
  `Some(C { y:        3 })`) / `{:#8?}` (`Some(\n    B(\n               7,\n    ),\n)`).
  The `if kind == "opt" && named { supported = false; }` guard in
  `container_helpers` was removed; the existing named branches emit
  `__dbg_opt_<T>`/`__dbgp_opt_<T>` plus spec variants
  `__dbg_opt_<T>__<hex>`/`__dbgp_opt_<T>__<hex>`. Hot frames unchanged
  (13,969 / 12,659 / 2,787 / 4,305 / 4,663 / 7,973 / 941). Regression
  `option_named_debug_rustc_parity` = 31/511 (5+9 checks);
  `format::debug_option_named_positiv`; `debug_width_align_rustc_parity`
  negative check switched to a derive-less type. 1146 tests, release
  fixpoint `c2 == c3` 24,988,226 B (c1 24,988,902; **64.7 s**; native
  2,432 ms, guest1 31,250 ms, guest2 30,794 ms), selfhost `whole`
  24,983,245 B, guest **204/974/1,293 MiB** (peak 1,293 MiB, reserve
  755 MiB), browser big ok (Chrome 159, gz 3.70 MB), J5 454 / 7,372 ms /
  1,293 MiB, J1 1213 tests / 24 suites, dashboard 1157 tests (1146/11),
  audit 240/240 (547 skipped), dist 24,988,902 B (SHA `3b088e26…`),
  gate `--extended` ALL GREEN.
- **D3: debug width propagation for derived types, containers and custom Debug (v2.909):**
  format modifiers (`{:8?}`, `{:+8?}`, `{:08?}`, `{:.2?}`, `{:8.2?}`,
  `{:#8?}`) now reach the leaves of `#[derive(Debug)]` structs
  (`P { x:        5, s: "ab", f:      1.5, b: true     }`, `{:+8?}`,
  `{:08?}`, `{:.2?}` `f: 1.50, b: tr`, pretty `{:#8?}` with 4-space indent
  and field width), enums (`A`, `B(       7)`, `C { y:        7, s: "z" }`,
  pretty multiline), `Vec<i32>` (`[       1,        2]`, `{:+8?}`,
  `{:#8?}`), `Vec<String>` (strings ignore width/precision), `Option<i32>`
  (`Some(       5)`, `{:#8?}`), nested types (`Outer`/`Inner`/`Vec<Inner>`),
  and custom `impl Debug` using `f.pad` (`{:8?}` -> `ab      `, `{:>8?}` ->
  `      ab`). `prepare_inner` collects unescaped debug specs into
  `dbg_specs` and sets `want_dbg` for any debug spec; `lib.rs` emits
  per-spec helper variants `__dbg_<T>__<hex>` / `__dbg_vec_<tag>__<hex>` /
  `__dbg_opt_...` (compact) and `__dbgp_...` (pretty) via `dbg_spec_id`,
  `dbg_spec_alt`, `dbg_ph`, `dbg_fn`, `dbgp_fn`; `fmt_push_debug`
  dispatches containers/named types to those helpers (`dbg_spec_hex`) and
  explicit `fmt_debug` to `trait_fmt_slots`; `dbg_ph` uses
  `format!("{{:?}}")` to avoid accidental self-host debug scans. Hot frames:
  `infer_chain` 13,969, `infer_methodcall` 12,659 (+8), `check_stmt1_expr`
  2,787, `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973,
  `check_stmt` 941. Regression `debug_width_propagation_rustc_parity` =
  63/31/63/15 (6+5+6+4 checks) + negative checks `Option<P>` width and
  `{:x?}`. 1145 tests, release fixpoint `c2 == c3` 24,988,267 B (c1
  24,988,943; **74.1 s**; native 3,230 ms, guest1 35,439 ms, guest2 35,190 ms),
  selfhost `whole` 24,983,286 B, guest **204/974/1,293 MiB** (peak 1,293 MiB,
  reserve 755 MiB), browser big ok (Chrome 159, gz 3.70 MB), J5 454 /
  9,945 ms / 1,293 MiB, J1 1212 tests / 24 suites, dashboard 1156 tests
  (1145/11), audit 240/240 (546 skipped), dist 24,988,943 B
  (SHA `f953a87c…`), gate `--extended` ALL GREEN.
- **D3: Unicode-aware string precision (v2.908):**
  `format!("{:.1}", "äöü")` -> `"ä"`, `{:.2}` -> `"äö"`, `{:.4}` ->
  `"äöü"`, `{:.0}` -> `""`; with width `{:8.2}` -> `"äö      "`,
  `{:>8.2}` -> `"      äö"`, `{:^8.2}` -> `"   äö   "`, `{:4.0}` ->
  `"    "`; `"aäböc"` `{:.3}` -> `"aäb"`; `format!("{:.2}", s).len() == 4`.
  Custom `Display` with `f.pad` matches too (formatter precision cell
  truncates by characters). New `str_char_prefix_len(p0, l0, pv)` builds a
  byte loop (`(LoadByte & 0xC0) != 0x80` lead byte), counts characters in
  `cc`, breaks on `pv >= 0 && cc >= pv`; negative `pv` returns the full
  length. Used by `fmt_ph_push` and `Formatter::pad` instead of byte
  truncation; padding width was already character-based. Hot frames unchanged
  (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941). Regression
  `unicode_string_precision_rustc_parity` = 1023 / 63 (10+6 checks).
  1144 tests, release fixpoint `c2 == c3` 24,970,533 B (c1 24,971,209;
  **69.4 s**; native 2,513 ms, guest1 33,342 ms, guest2 33,291 ms), selfhost
  `whole` 24,965,552 B, guest **204/974/1,292 MiB** (peak 1,292 MiB, reserve
  756 MiB), browser big ok (Chrome 159, gz 3.69 MB), J5 454 / 7,848 ms /
  1,292 MiB, J1 1211 tests / 24 suites, dashboard 1155 tests (1144/11), audit
  240/240 (545 skipped), dist 24,971,209 B (SHA `085263b6…`), gate
  `--extended` ALL GREEN.
- **D3: debug width, alignment, fill, sign and precision for scalars (v2.907):**
  i32/i64 `{:8?}` (`       5`), `{:<8?}`, `{:>8?}`, `{:^8?}`, `{:*^8?}`,
  `{:_>8?}`, `{:+?}`, `{:+8?}`, `{:08?}` -5 (`-0000005`), `{:+08?}`,
  `{:#8?}`, `{:#08?}` (`00000005`), `{:08.2?}` (precision ignored); bool
  `{:8?}` (`true    ` default left), `{:08?}` (zero ignored), `{:+?}`,
  `{:.2?}` (`tr` truncation), `{:#?}`/`{:#8?}`/`{:>8?}`; float `{:8?}`,
  `{:+?}`, `{:08?}` (`000001.5`), `{:08.2?}` (`00001.50`), `{:+08.2?}`,
  `{:.0?}` half-even (1.5 -> `2`, 2.5 -> `2`), `{:.2?}` (`1.23`), `{:8.2?}`,
  `{:#?}`, `{:#8?}`; string debug ignores width and precision like rustc.
  `parse_debug_spec` parses fill/align/sign/`#`/zero/width/precision before
  `?`; `fmt_push_debug` routes floats (helpers/`fmt_push_float_style`),
  strings (`debug_str_slots`, no padding), bools (truncation + `str_pad_slots`
  default left), ints (`int_str_slots_fmt` + `str_pad_slots` for align);
  containers/derived types with modifiers get a German diagnostic. Subset
  fixes: no tuple-let from if branches, no `Bytes::is_empty`. Hot frames
  unchanged (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
  Regression `debug_width_align_rustc_parity` = 1048575 / 524287 (20+19
  checks) + 2 negative checks. 1143 tests, release fixpoint `c2 == c3`
  24,961,798 B (c1 24,962,474; **88.6 s**; native 2,530 ms, guest1 41,001 ms,
  guest2 44,805 ms), selfhost `whole` 24,956,817 B, guest **204/973/1,292 MiB**
  (peak 1,292 MiB, reserve 756 MiB), browser big ok (Chrome 159, gz 3.69 MB),
  J5 454 / 7,540 ms / 1,292 MiB, J1 1210 tests / 24 suites, dashboard 1154
  tests (1143/11), audit 240/240 (544 skipped), dist 24,962,474 B
  (SHA `2d4341c0…`), gate `--extended` ALL GREEN.
- **D3: float format signs and zero padding (v2.906):**
  `{:+}` (f64/f32, positive/negative/`+0.0`/`-0.0`: `+1.5`, `-1.5`, `+0`,
  `-0`, `+2.5`); zero padding `{:08.2}` (`00001.50`, `-0001.50`, `-0000.00`),
  `{:+08.2}` (`+0001.50`, `-0001.50`), width with sign `{:+10.2}`,
  alignment with zero flag `{:010.2}`/`{:<010.2}`/`{:^010.2}`
  (`-000001.50`), exponent `{:08e}`/`{:+e}`/`{:+08.2e}` (`+01.50e0`/
  `-01.50e0`), high precision `{:+020.20}`/`{:+025.20e}`, f32
  `{:+09.3}`/`{:+06.2}`. `parse_float_pad_spec` parses `+` sign and `0` flag
  before width; new helper `fmt_push_float_style` builds the sign-/zero-padded
  string (zero between sign and digits, zero flag ignores alignment like
  rustc); `fmt_push_float_prec`/`fmt_push_float_exp_hi` pass sign/zero
  through. `-0.0` sign fixed in `float_str_slots_fmt` (reciprocal sign check)
  and `float_str_slots_fmt_small` (`neg_src`/`use_neg_src`). Hot frames
  unchanged (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
  Regression `float_format_sign_zero_rustc_parity` = 348076 / 634424 (12+11
  checks); obsolete negative tests switched from `{:08}` to `{:08x}`.
  1142 tests, release fixpoint `c2 == c3` 24,923,393 B (c1 24,924,061;
  **72.4 s**; native 2,453 ms, guest1 35,873 ms, guest2 33,807 ms), selfhost
  `whole` 24,918,404 B, guest **204/972/1,290 MiB** (peak 1,290 MiB, reserve
  758 MiB), browser big ok (Chrome 159, gz 3.69 MB), J5 454 / 8,423 ms /
  1,290 MiB, J1 1209 tests / 24 suites, dashboard 1153 tests (1142/11), audit
  240/240 (543 skipped), dist 24,924,061 B (SHA `35bfd72b…`), gate
  `--extended` ALL GREEN.
- **D3: format-argument indices, calls, methods and float/bool detection (v2.905):**
  Vec/field-Vec indices (`v[1]`, `s.xs[0]`, `s.fs[1]`) for int/hex, floats
  (`{}`/`{:.2}`/`{:?}`) and bools (`{}`/`{:5}`); free calls (`g(n)`, `gf(n)`,
  `gb(n)`) in `{}`/`{:.2}`/`{:?}`; struct methods (`s.geti()`, `s.getf()`,
  `s.getb()`) incl. `{:#x}`/`{:.2}`/`{:?}`; string predicates `st.is_empty()`/
  `st.contains("b")`; float comparisons (`s.f > 0.0`) route to bool formatting.
  `is_int_format_arg` adds `Index`/`FieldIndex`; `is_bool_format_arg` adds
  `Index`/`FieldIndex`/`Call`/`MethodCall`/`Chain`/`FieldMethodCall`;
  `format_arg_float_ty` adds `Index`/`FieldIndex`/`Call`/`MethodCall` and
  excludes bool-producing `Binary` comparisons/logic and `Unary{Not}`;
  `is_float_format_arg` delegates to `format_arg_float_ty`. Hot frames
  unchanged (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
  Regression `format_arg_index_call_method_rustc_parity` = 33554367 / 1048575
  (27+20 checks) + negative check `format!("{:x}", 1.5)`; temp-file collision
  in `float_exp_precision_big_magnitude_rustc_parity` fixed (`floatexpb.*`).
  1141 tests, release fixpoint `c2 == c3` 24,887,422 B (c1 24,888,094;
  **72.4 s**; native 2,501 ms, guest1 34,535 ms, guest2 35,079 ms), selfhost
  `whole` 24,882,437 B, guest **969/1,287 MiB** (reserve 761 MiB), browser big
  ok (Chrome 159, gz 3.68 MB), J5 454 / 8,026 ms / 1,287 MiB, J1 1208 tests /
  24 suites, dashboard 1152 tests (1141/11), audit 240/240 (542 skipped), dist
  24,888,094 B (SHA `bc41a9f4…`), gate `--extended` ALL GREEN.
- **D3: format-argument expressions and bool display (v2.904):**
  `format!("{}", -n)` (i32/i64), `{:#x}` (`0xfffffffb`/`0xfffffffffffffffb`),
  `{:+}` (`+5`/`+2`), `{:05}` (`-0005`), `{:?}` (`-5`) for `-n`/`-n as i64`;
  bool display `{}`/`{:?}` for variables, literals, fields, `!b`, comparisons
  (`n > 0`, `n <= 0`, `n == 1`, `&&`/`||`); bool width/alignment/fill
  `{:5}`/`{:<5}`/`{:^5}` and width on comparisons; float expressions with
  `-f`/`f + 0.5` stay rustc-identical. `is_int_format_arg` handles
  `Unary{op:Neg}` recursively and excludes bool-producing
  `BinOp::{Eq,Ne,Lt,Le,Gt,Ge,And,Or}` from the int route; `is_bool_format_arg`
  recognizes `UnOp::Not` and comparison/logical `BinOp`; `format_slots` routes
  bool through `debug_bool_slots` (+ `str_pad_slots`). Hot frames unchanged
  (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941). Regression
  `format_arg_expressions_and_bool_rustc_parity` = 16776191 / 8191 (24+13
  checks) + negative check `format!("{:x}", true)`. 1140 tests, release
  fixpoint `c2 == c3` 24,880,628 B (c1 24,881,300; **70.6 s**; native 2,509 ms,
  guest1 34,153 ms, guest2 33,616 ms), selfhost `whole` 24,875,643 B, guest
  **969/1,287 MiB** (reserve 761 MiB), browser big ok (Chrome 159, gz 3.67 MB),
  J5 454 / 7,892 ms / 1,287 MiB, J1 1207 tests / 24 suites, dashboard 1151
  tests, audit 240/240 (541 skipped), dist 24,881,300 B (SHA `fac5b478…`),
  gate `--extended` ALL GREEN.
- **Speed checkpoint: FnCx diet and hot paths (v2.903):**
  `FnCx` 315 -> 198 slots via bundled metadata (`FnVisMeta`, `FnFuncMeta`,
  `FnOptVecMeta`, `GenMeta` family, `EnvFlags`, `str_small`, tagged
  `mark_slots`, `StrLitInit`, `TrReqMeta`, `ConstKv`, `StrLitKv`, `FnIdxKv`,
  `ConstBag`, `NamedPair`, dead vectors removed); `clear_markers` fast path
  (no 17 unbind tombstones without markers); `fnptr_call_extra`/`wasm_fn_value`
  import-signature lookup without full `fn_idx_meta` scan/clones;
  `prepare()` single parse (compiler source has no helper flags).
  Module 33,115,712 -> 24,865,478 B (-24.9 %), native Release 40.2M allocs
  (-68 %) / 2.52 GB (-40 %), release fixpoint 88.3 -> **78.3 s**
  (`c2 == c3` 24,870,463 B; c1 24,871,135; native 2,684 ms, guest1 39,165 ms,
  guest2 36,214 ms), guest **969/1,286 MiB** (reserve 762 MiB),
  browser big ok (Chrome 159, gz 3.67 MB), J5 454 / 7,949 ms / 1,286 MiB,
  J1 1206 tests / 24 suites, dashboard 1150 tests, audit 240/240, dist
  24,871,135 B (SHA `ca2d4321…`), gate `--extended` ALL GREEN. Hot frames
  unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941).
- **D3: float exponent precision 16–256 (v2.902):**
  `format!("{:.16e}" .. "{:.256e}")` (tested 16–30 and `.20E`) format f64/f32
  with exact round-half-even on p+1 significant digits via `__wrs_exp_prec`
  (`__wrs_exp_prec_f32`, `__wrs_exp_precE_f64/f32`). Covered: `1/3` at
  16/17/20/30, `0.1`/`0.1f32`/`1/3f32` at 20 digits, carry `9.99` `.1e` ->
  `1.0e1`, ties `2.5`/`3.5`/`9.5`, `0.0`/`-0.0` `.20e`, `1e-300`/`1e300`,
  `1e-5`, `-2/3`, width/alignment `{:30.20e}` etc., `5e-324` `.20e` =
  `4.94065645841246544177e-324`, uppercase `E`, `1.2345678901234567`
  `.16e`/`.17e`. Negative: `{:.257e}` and `{:.257}` rejected (cap 256).
  Implementation: `__wrs_exp_prec` splits `f64_bits` into mantissa * 2^e, builds
  `mant * 2^e` (e >= 0) or `mant * 5^k` (e < 0, scale = k) in base-1e9 limbs,
  obtains exact decimal digits without division, rounds to p+1 significant
  digits half-even, carry increments `edec`; sign from bit 63. `parse_float_pad_spec`
  / `parse_exp_spec` allow p up to 256; new FnCx helper `fmt_push_float_exp_hi`
  (151), `fmt_ph_push` (2671 -> 2679) routes `fhp && fhe && fprec > 15`.
  Hot frames unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941). 1139 tests, fixpoint `c2 == c3`
  33,120,697 B (c1 33,121,369; 97.2 s), selfhost `whole` 33,115,712 B, browser
  big ok (Chrome 159, gz 3.85 MB), J5 454 / 8,501 ms / 1,435 MiB, J1 1206
  tests / 24 suites, dashboard 1150 tests, audit 240/240 (540 skipped), dist
  33,121,369 B (SHA `793538e3…`), gate `--extended` ALL GREEN. Regression
  `float_format_exp_precision_high_rustc_parity` = 2047/2047/2047/2047/1023/1023
  (32 checks) + `.257e` negative check.
- **D3: float precision 17–256 and signed exponent literal helpers (v2.901):**
  `format!("{:.17}", x)` through `{:.256}` (tested 17/20/25/40/64/100) format
  f64/f32 with exact round-half-even semantics via `__wrs_fmt_prec` /
  `__wrs_fmt_prec_f32` (f32 passed as its exact f64 value). Covered: `0.1` ->
  `0.10000000000000000555`, `1/3` at 20/40 digits, f32 `0.1`/`1/3`, exact ties
  at `2^-18` for `.17`/`.18`/`.19`, `-0.0` sign bit, `1.5e-20`, `-1e-30`,
  `12345678901234567890.0`, `-2/3`, width/alignment `{:25.20}` /
  `{:<25.20}` / `{:^25.20}` / `{:>25.20`. `prepare_inner` also recognizes
  signed exponent float literals (`1e-5`, `2E+3`) for float helper injection
  (`format!("{}", 1e-5)` -> `0.00001`, `{:?}` -> `1e-5`, `{:.17}` ->
  `0.00001000000000000`). Negative: `{:.257}` and `{:.17e}` are rejected
  (exponent precision stays <= 15). Implementation: `__wrs_fmt_prec` splits
  `f64_bits` into mantissa * 2^e, builds `mant * 10^prec` in base-1e9 limbs,
  multiplies by 2^e or halves k = -e times with half-even rounding from the
  shifted-out bits, sign from bit 63; `parse_float_pad_spec`/`parse_float_spec`
  allow p up to 256 (non-exp); new FnCx helper `fmt_push_float_prec` (147),
  `fmt_ph_push` (2662 -> 2671) routes fprec > 16 from both float paths. Hot
  frames unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941). 1138 tests, fixpoint `c2 == c3`
  33,079,559 B (c1 33,080,226; 96.8 s), selfhost `whole` 33,074,569 B, browser
  big ok (Chrome 159, gz 3.84 MB), J5 454 / 8,011 ms / 1,433 MiB, J1 1205
  tests / 24 suites, dashboard 1149 tests, audit 240/240 (539 skipped), dist
  33,080,226 B (SHA `d368045f…`), gate `--extended` ALL GREEN. Regression
  `float_format_precision_high_rustc_parity` = 4095/4095/4095/4095/2047/2047
  (35 checks) + 2 negative checks.
- **D1/D4: string-match guards with side effects/pending expressions (v2.900):**
  guards in string-valued matches on enums, `Option<Enum>` locals and
  `MatchCall` scrutinees may run side effects and pending statements: block
  guard `E::A(v) if { c += 1; v == n } => format!("a{}", v)`, pending call and
  `format!` guard `E::B(s) if g(n).len() > 0 && s == format!("s{}", n) =>
  { c += 4; format!("b{}", s) }`, guard local `E::C if { let k: i32 =
  g(n).len() as i32; c += k; true } => format!("c{}", c)`, `Option<Enum>`
  local `Some(E::A(v)) if { c += 1; v == n } => format!("s{}", v)` and
  match-call `match mkopt(n + 1) { Some(E::A(v)) if { c += 1; v == n + 1 } =>
  format!("m{}", v), Some(E::B(s)) if { c += 2; s.len() > 0 } =>
  format!("mb{}", s), … }`. Rustc semantics: guards run only when the tag (and
  inner tag) matches; guard-false falls through with side effects applied; a
  missing fallthrough traps. Non-bool guards fail with `match-guard muss bool
  sein`. Implementation: `str_match_eval_arm` (133 -> 143, `out_guard_pre`),
  `str_match_arm_step` (159 -> 320, temp slot `gslot`:
  `Assign gslot=0; If tag_cond { guard_pre; If gv { gslot=1 } }; If gslot != 0
  { then } else { acc/Unreachable }`), `str_match_call_slots` (750 -> 930,
  match-call string arms). Hot frames unchanged (`infer_chain` 13,969,
  `infer_methodcall` 12,651, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941). 1137 tests,
  fixpoint `c2 == c3` 33,038,907 B (c1 33,039,570; 94.2 s), selfhost `whole`
  33,033,913 B, browser big ok (Chrome 159, gz 3.82 MB), J5 454 / 8,172 ms /
  1,430 MiB, J1 1204 tests / 24 suites, dashboard 1148 tests, audit 240/240
  (538 skipped), dist 33,039,570 B (SHA `664cb004…`), gate `--extended` ALL
  GREEN. Regression `string_match_guard_side_effects_rustc_parity` =
  63/63/63/63/126/1/1231/1102/1102 + 2 traps + 3 negative checks; existing
  guard tests updated from rejection to positive pending-guard checks.
- **D1: unannotated struct `if` expressions (v2.899):**
  `let p = if n > 0 { P { x: n, b: format!("a{}", n), d: Deep { b: String::from("d"), k: n as i64 } } } else { P { x: n + 1, b: String::from("b"), d: Deep { b: format!("e{}", n), k: 5 } } };`
  (String/i64/nested fields), `let mut p2 = if ...; p2.x = ...; p2.b = format!(...)`,
  prefix statements `let q = if n > 0 { c += 1; P {..} } else { c += 2; P {..} };`,
  variable branches, else-if with diverging branch, call-returning branches
  `let fc = if n > 0 { mkp(n + 2) } else { mkp(n + 3) };`. Negative: other struct
  `Q`, missing field, `if` without `else`, empty `else`, scalar annotation all
  rejected. Implementation: `struct_if_expr_name` (53), `struct_if_branch_name`
  (39), `struct_if_marker` (34); `check_let_unnannotated` (2975 -> 3030)
  synthesizes an annotated `let` for recognized `Expr::If`. Hot frames unchanged
  (`infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt`
  941). 1136 tests, fixpoint `c2 == c3` 33,028,393 B (c1 33,029,056; 102.0 s),
  selfhost `whole` 33,023,399 B, browser big ok (Chrome 159, gz 3.82 MB),
  J5 454 / 8,175 ms / 1,429 MiB, J1 1203 tests / 24 suites, dashboard 1147
  tests, audit 240/240 (537 skipped), dist 33,029,056 B (SHA `cd1b40df…`),
  gate `--extended` ALL GREEN. Regression `struct_if_unannotated_rustc_parity` =
  63/63/-1/126 + 2 traps + 5 negative checks.
- **C1: method privacy (v2.898):** private methods and associated functions
  without `pub` are rejected outside the defining module and its descendants
  (receiver call, qualified `a::S::hidden(&s)`, `a::S::secret()`, sibling
  modules); same/descendant modules and `pub`/`pub(crate)`/`pub(super)`/
  `pub(in crate::a)` inside `a` remain allowed. Methods in trait impls and
  materialized trait defaults are marked public so operator/Display helpers keep
  working across modules. Implementation: `priv_module_ok` (32),
  `fn_scope_ok_idx` (24, unchanged), `gen_method_call` (946 -> 956), fallback
  `fn_idx_qualified` checks `fn_scope_ok_idx`. Hot frames unchanged
  (`infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt`
  941). 1135 tests, fixpoint `c2 == c3` 33,009,724 B (c1 33,010,387; 94.8 s),
  selfhost `whole` 33,004,730 B, browser big ok (Chrome 159, gz 3.82 MB),
  J5 454 / 8,657 ms / 1,428 MiB, J1 1202 tests / 24 suites, dashboard 1146
  tests, audit 240/240 (536 skipped), dist 33,010,387 B (SHA `1b5d9bdf…`),
  gate `--extended` ALL GREEN. Regression `method_privacy_rustc_parity` =
  88/28/176 + 2 traps + 6 negative checks.
- **D1: struct `if` with diverging branches (v2.897):**
  `let a: P = if n > 0 { P { x: n, y: 2 } } else { return -1; };`,
  `else { return -2 }`, `else { panic!("sif2-panic"); }`, `else { unreachable!() }`,
  `else if n == 0 { P { x: n + 41, y: 7 } } else { return -3; }`, multi-statement
  `else { let k: i32 = n * 2; if k < 0 { return -4; } return k; }` and
  both-branches diverging `let d: P = if n > 0 { return -5; } else { return -6; };`.
  Negative: empty `else { }` -> `struct-if-zweig braucht wert`, `if` without
  `else` -> `if ohne else-zweig als struct-wert nicht unterstuetzt`, wrong
  struct `Q` -> `feld 'x' fehlt`, scalar `else { 5 }` ->
  `struct-literal oder struct-variable`. Implementation: `block_diverges_ast`
  (78 -> 99) recognizes `Stmt::Expr(Unreachable)`; `composite_if_slots`
  (420 -> 470) checks tail value + divergence and compiles diverging branches
  via `check_block` without slot assignments. Hot frames unchanged
  (`infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt`
  941). 1134 tests, fixpoint `c2 == c3` 33,004,357 B (c1 33,005,020; 84.5 s),
  selfhost `whole` 32,999,363 B, browser big ok (Chrome 159, gz 3.82 MB),
  J5 454 / 8,221 ms / 1,428 MiB, J1 1201 tests / 24 suites, dashboard 1145
  tests, audit 240/240 (535 skipped), dist 33,005,020 B (SHA `c18ed556…`),
  gate `--extended` ALL GREEN.
- **Parser token/source copy memory checkpoint (v2.896):** guest peak
  **1,594 → 1,428 MiB** (reserve 454 → 620 MiB, ratio ~48 → ~43 MiB/MB);
  `stage_parse` 360 → 202, `stage_check` 1,202 → 1,036 MiB. S1: token guards
  (`toks_has_ident`) skip full token-vector copies in `norm_dyn_params` /
  `norm_assoc_types` and 10 `Self::` calls in `typecheck.rs` use `FnCx::`
  (−115 MiB; native parse 10.10M→8.53M allocs / 615→477 MB, check
  3.962→3.823 GB and 7.08→5.18 s). S2: `src_bytes_str` exact capacity, no
  source copy in `expand_src_text_macros` when unchanged, `parse()` uses
  `&str` references, `prepare_inner` one combined format (−25 MiB). S3: lexer
  start capacity `src.len()/4+64` instead of `/3+64` (measured 1,368,994
  tokens x 48 B vs 2,410,672 slots; −26 MiB). Hot frames unchanged
  (`infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt`
  941); no new `FnCx` field. 1133 tests, fixpoint `c2 == c3` 32,996,143 B
  (c1 32,996,806; 92.1 s), selfhost `whole` 32,991,149 B, browser big ok
  (Chrome 159, gz 3.82 MB), J5 454 / 8,244 ms / 1,428 MiB, dashboard 1144
  tests, audit 240/240 (534 skipped), dist 32,996,806 B (SHA `eb4d0aee…`),
  gate `--full` and `--extended` ALL GREEN. The `prepare()` single-parse
  suspicion was measured as not applicable (0 MiB; reverted;
  `compile_concat` now calls `prepare` for check measurements).
- **C9: `addr_of!`/`addr_of_mut!` for `Vec<Struct>` element fields (v2.895):**
  `std::ptr::addr_of!(v[0].x)` (read `== n`), `addr_of!(v[1].y)` (`i64`, `== 2`),
  `addr_of_mut!(v[1].x)` with `unsafe { *mx = n + 10; }` -> `v[1].x == n + 10`
  and `*mx == n + 10`, `addr_of_mut!(v[0].y)` (`i64`, `n as i64 + 20`);
  field-Vec `h.ps[0].x` (read), `addr_of_mut!(h.ps[1].x)` (`n + 40`),
  `h.ps[0].y` (`i64`, `n as i64 + 50`); dynamic index
  `addr_of_mut!(v[ii as usize].x)` (`n + 60`) and `addr_of!(v[ii as usize].y)`
  (`== 2`); `ptr::write(w, n + 70)` on element-field pointer; `ptr::swap(a, b)`
  two `i32` element-field pointers (`v[0].x == n + 60 && v[1].x == n + 70`);
  `ptr::swap(c, d)` (`i64`, local/field-Vec: `v[0].y == 6 &&
  h.ps[1].y == n as i64 + 20`); `ptr::read(rd)` (`== n + 60`);
  `addr_of_mut!(h.ps[1].x)` write `n + 80` + read. OOB `addr_of!(v[5].x)`,
  `addr_of_mut!(v[5].x)`, `addr_of!(h.ps[5].x)` trap. Negative: wrong pointer
  type `*const i64 = addr_of!(v[0].x)` -> `rohzeiger-typ passt nicht ('i32'
  vs 'i64')`, unknown field `addr_of!(v[0].z)` -> `addr_of!: feld 'z' unbekannt
  oder nicht skalar`, String field `v[0].b` -> `addr_of!: feld 'b' unbekannt
  oder nicht skalar`, unknown field-Vec `h.zz[0].x` -> `addr_of!: unbekanntes
  feld 'zz'`, `i64` index `v[i].x` -> `addr_of!: index ist kein i32 ('as i32'
  cast nutzen)`. Implementation: parser `parse_addr_of_macro` (214 -> 305)
  encodes `Expr::ElemField`/`Expr::FieldElemField` as markers `addrEF:`/
  `addrEFm:` (`var:field:idx`) and `addrFF:`/`addrFFm:` (`var:field:idx:subfield`);
  typecheck `elem_addr_parts` parses markers, `elem_field_addr_layout` (149)
  resolves Vec base (local `VecNamed` or `field_vec_base`), element struct,
  `struct_path_off` for offset/type and stride via `struct_slots`/`elem_bytes`;
  `elem_field_addr_ty_only` (77) for pointer type checking;
  `addr_auto_elem_field` (163) checks index (`i32`) and bounds
  (`checked_store_idx`) and computes `ptr + ix * stride + off` directly;
  `addr_auto_method` (113 -> 144) dispatches; `ptr_source_elem` (189 -> 215)
  returns the element-field type; `infer_methodcall` 12639 -> 12651,
  `infer_chain` 13,969, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941,
  `infer_matche` 2,040. Boundaries: `addr_of!`/`addr_of_mut!` only variables,
  scalar struct fields, Vec/field-Vec indices and scalar element fields of
  `Vec<Struct>` (String/struct fields, `Vec<String>` rejected); `offset_of!`
  only `repr(C)` struct fields; inline asm outside the 1.0 subset; D4 host
  imports/lazy mount stay open. Browser `big ok` (Chrome 159, gz 3.82 MB); guest
  **1202/1594 MiB** (reserve 454). Regression
  `c9_addr_of_elem_field_rustc_parity` = 16383/16383/16383/32766 (15 checks) +
  3 trap parities + 5 negative checks.
- **C9: `addr_of!`/`addr_of_mut!` for Vec/field-Vec indices (v2.894):**
  `std::ptr::addr_of!(v[1])` (read `== 20`), `addr_of_mut!(v[2])` with
  `unsafe { *m = n + 50; }` -> `v[2] == n + 50` and `*m == n + 50`; field-Vec
  `addr_of!(p.arr[1])`/`addr_of_mut!(p.arr[0])` (`p.arr[0] == n + 20`), `f64`-Vec
  `addr_of!(p.fs[1])`/`addr_of_mut!(p.fs[0])` (`p.fs[0] == n as f64 + 3.5`),
  nested `addr_of!(p.inner.arr[1])`/`addr_of_mut!(p.inner.arr[0])` (`i64`),
  dynamic indices `addr_of_mut!(v[iv as usize])`/`addr_of_mut!(v[iv2 as usize])`,
  `ptr::write(q3, n + 70)`, `ptr::read(qr)`, `ptr::swap(qa, qb)` on Vec elements
  and `ptr::swap(sw1, sw2)` between field-Vec and local Vec elements. OOB indices
  trap like rustc (`addr_of!(v[5])`, `addr_of_mut!(v[5])`, `addr_of!(p.arr[5])`).
  Negative: wrong pointer type `*const i64 = addr_of!(v[0])` ->
  `rohzeiger-typ passt nicht ('i32' vs 'i64')`, `Vec<String>` ->
  `rohzeiger-typ passt nicht ('String' vs 'i32')`, literal place
  `addr_of!(1 + 2)` -> `nur variablen, struct-felder und vec-/feld-indizes unterstuetzt`,
  unknown field Vec `addr_of!(s.zz[0])` -> `unbekanntes feld 'zz'`. Implementation:
  parser `parse_addr_of_macro` (133 -> 214) encodes `Expr::Index`/
  `Expr::FieldIndex` as markers `addrI:`/`addrIm:`/`addrIF:`/`addrIFm:` with
  the index expression id; typecheck `addr_index_parts` parses markers
  (`parse_dec_str`), `addr_auto_index` (196) checks the index expression (`i32`)
  and bounds (`checked_store_idx`) and computes `ptr + ix * stride` directly;
  `addr_auto_method` (88 -> 113) dispatches index markers; `ptr_source_elem`
  (122 -> 189) returns the element type for pointer type checking;
  `infer_methodcall` 12633 -> 12639, `infer_chain` 13,969,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941, `infer_matche` 2,040. Boundaries:
  `addr_of!`/`addr_of_mut!` only variables, scalar struct fields and Vec/
  field-Vec indices (String/struct fields and `Vec<String>` rejected);
  `offset_of!` only `repr(C)` struct fields; inline asm outside the 1.0 subset;
  D4 host imports/lazy mount stay open. Browser `big ok` (Chrome 159, gz
  3.81 MB); guest **1200/1592 MiB** (reserve 456). Regression
  `c9_addr_of_index_rustc_parity` = 16383/16383/16383/32766 (14 checks) + 3
  trap parities + 4 negative checks.
- **C9: `addr_of!`/`addr_of_mut!` for struct field places (v2.893):**
  `let px: *const i32 = std::ptr::addr_of!(p.x);` (read `== n`),
  `let py: *const i64 = std::ptr::addr_of!(p.y);`, nested
  `std::ptr::addr_of!(p.inner.a)`, `addr_of_mut!(p.x)` with
  `unsafe { *pmx = n + 10; }` -> `p.x == n + 10` and `*pmx == n + 10`, nested
  `addr_of_mut!(p.inner.a)`, i64 fields `addr_of_mut!(p.y)`/`p.inner.b`, f64
  fields `addr_of!(p.f)` and `addr_of_mut!(p.f)` (write `n as f64 + 30.5`),
  `std::ptr::write(pm2, n + 60)`, `std::ptr::swap(q1, q2)` on field pointers
  (write-back to both fields), existing `&p.x` pointer lets and
  `&mut p.x as *mut i32` casts (previously misread as values). Negative:
  unknown field `addr_of!(p.z)` -> `addr_of!: feld 'p.z' unbekannt oder nicht skalar`,
  wrong pointer type `let q: *const i64 = std::ptr::addr_of!(p.x)` ->
  `rohzeiger-typ passt nicht ('i32' vs 'i64')`, String/struct fields
  (`p.name`/`p.inner`) rejected, index place `addr_of!(v[0])` ->
  `addr_of!/addr_of_mut!: derzeit nur variablen und struct-felder unterstuetzt`.
  Implementation: parser markers `\\u{1}addrF:var:field` /
  `\\u{1}addrFm:var:field` (nested `p.inner.a` via `var` path),
  `parse_addr_of_macro` (106 -> 133) accepts `FieldGet` and `Var`; `&` arm
  in `parse_unary_and_cast` handles `Cast(FieldGet)` as field address;
  typecheck `field_addr_parts` + `origin_slot_idx` (`@slot:` write-back),
  `field_addr_info` (78, resolves slot/type via `env_multi(var)` + `foff`),
  `addr_auto_field` (106) allocates cell and `StoreAtTy`, `addr_auto_method`
  (45 -> 88), `ptr_init_addr` (50 -> 62) converts `FieldGet` into `addrFm`,
  `ptr_source_elem` (101 -> 122) validates field type, `check_let_ptr`
  registers slot-orig; write-back in deref store, free `ptr::write` and
  `swap_origin_writeback` (68 -> 83). `infer_methodcall` 12621 -> 12633,
  `infer_chain` 13,969, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941,
  `infer_matche` 2,040. Boundaries: `addr_of!`/`addr_of_mut!` only variables
  and scalar struct fields (String/struct fields and index places rejected);
  `offset_of!` only `repr(C)` struct fields; inline asm outside the 1.0
  subset; D4 host imports/lazy mount stay open. Browser `big ok` (Chrome 159,
  gz 3.81 MB); guest **1199/1591 MiB** (reserve 457). Regression
  `c9_addr_of_field_rustc_parity` = 16383/16383/16383/32766 (14 checks) +
  3 trap parities + 4 negative checks.
- **C9 rest: nested `offset_of!`, `transmute` turbofish literals, `addr_of!`/`addr_of_mut!` (v2.892):**
  `std::mem::offset_of!(Outer, mid)`, `offset_of!(Outer, mid.inr)`,
  `offset_of!(Outer, mid.inr.b)` (nested `repr(C)` structs; field types in new
  `Parser.repr_fty`), `offset_of!(Outer, mid.z)`/`arr` plus
  `size_of::<Outer>() == 48`; `let x: i32 = unsafe { core::mem::transmute::<f32, i32>(1.0) };`
  (0x3F80_0000), `transmute::<f32, i32>(-0.0)` (sign bit), `transmute::<u64, i64>(1)`,
  `transmute::<f32, i32>(2.5f32)`; `let pq: *const i32 = std::ptr::addr_of!(q);`,
  `let pm: *mut i32 = std::ptr::addr_of_mut!(q); unsafe { *pm = n + 21; }`
  (write-back to `q`), `core::ptr::addr_of!(n)` on a parameter, struct address
  `let pp: *const PV = std::ptr::addr_of!(pv); unsafe { (*pp).y == n + 1 }`,
  bare `addr_of!`. Negative: `offset_of!(Outer, inner.z)` ->
  `offset_of!: struct nicht repr(C) oder feld unbekannt`, wrong pointer type
  `let p: *const i64 = std::ptr::addr_of!(x)` ->
  `rohzeiger-typ passt nicht ('i32' vs 'i64')`, field place `addr_of!(p.y)` ->
  `addr_of!/addr_of_mut!: derzeit nur einfache variablen unterstuetzt`,
  `transmute::<f64, i32>(1.0)` -> `transmute: groessen 8 != 4`. Implementation:
  parser `parse_offset_of_tail` (94 -> 113) parses dot paths and sums offsets
  via `repr_fty`; `parse_struct` fills `repr_fty` parallel to
  `repr_fnames`/`repr_foffs`; `first_generic_ty_name` (34) +
  `suffix_literal_expr` (82, incl. `Unary Neg`) set the default literal suffix
  to `T` for `transmute::<T, U>(literal)`; `parse_addr_of_macro` (106) creates
  `\\u{1}addrA:`/`\\u{1}addrMa:` markers; typecheck `addr_auto_method` (45) +
  `addr_of_auto_var` (203) resolve the variable type (scalar cell via
  `alloc`/`StoreAtTy`, struct/enum via `addr_of_multi_var`), `ptr_source_elem`
  (84 -> 101) checks the pointer type, `check_let_ptr` (188 -> 195) registers
  `orig` for mut write-back. `infer_methodcall` 12590 -> 12621, `infer_chain`
  13,969, `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941, `infer_matche` 2,040. Lexer builtin list
  extended by `addr_of`/`addr_of_mut`. Boundaries: `offset_of!` only `repr(C)`
  struct fields; `addr_of!`/`addr_of_mut!` only simple variables (field places
  rejected); inline asm stays outside the 1.0 subset; D4 host imports/lazy
  mount, unions/`repr` rest stay open. Browser `big ok` (Chrome 159, gz
  3.80 MB); guest **1198/1590 MiB** (reserve 458). Regression
  `c9_nested_offset_transmute_addr_rustc_parity` =
  16383/16383/16383/32766 (14 checks) + 3 trap parities + 4 negative checks.
- **Custom struct/enum + String in unannotated tuple `if` expressions (v2.891):**
  `let t = if n > 0 { (p1, "a") } else { (p2, "b") };` (struct + String
  literals), `let s2: String = t2.1;`, String first `("e", p5)` vs `("f", p6)`,
  String variables `(p7, s8a)` vs `(p8, s8b)`, `format!` branches, destructuring
  `let (p13, s6) = t6;`, enum + String `(e1, "o")` vs `(e2, "p")` with
  `matches!(t7.0, E::A(_))`, struct + String + mixed i64 suffix
  `(p14, String::from("q"), 1)` vs `(p15, String::from("r"), 2i64)`, scalar +
  String var `(p16, 7, s9a)` vs `(p17, 8i64, s9b)`, String first vars
  `(s10a, p18)` vs `(s10b, p19)` + `let s10: String = t10.0;`, `"w".to_string()`
  literals, String methods on `t12.1` (`len`/`starts_with`/`ends_with`/
  `contains`), assignment to marker String field `t13.1 = format!("z{}", n);`,
  `format!("{}:{}", t14.0.y, t14.1)`. Negative: String-vs-i32 mismatch
  `(p1, "a")`/`(p2, 5)` -> `tuple-literal ...`, P-vs-Q mismatch ->
  `tuple-literal ...`, String field as i32 `let z: i32 = t.1;` ->
  `string-feld ... noch nicht unterstuetzt`, destructuring arity
  `let (p3, s3, z) = t;` -> `let-tuple: 3 namen, aber 2 werte`. Implementation:
  `ensure_tup_marker_struct` (108 -> 123) handles element name `String` (custom
  `"String"`, `tys: Ty::Str`, width 2, slots `[I32, I32]`);
  `merge_tuple_if_markers` (117), `tup_marker_from_expr` (148),
  `if_tuple_marker` (125) and `let_tuple_var_parts` (397) unchanged. Top
  unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 / `check_for_iter` 4,663 /
  `str_slots` 7,973 / `check_stmt` 941 / `infer_matche` 2,040. Boundaries:
  target after double index, mixed custom types `P`/`Q` in tuple `if` rejected,
  `if` without `else` as struct value, guards with pending/side-effect format
  (rejected), D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.80 MB); guest **1196/1587 MiB** (reserve 461).
  Regression `tuple_if_custom_string_rustc_parity` =
  16383/16383/16383/32766 (14 checks) + 3 trap parities + 4 negative checks.
- **Tuple target assignments on `Vec<Struct/Enum>` elements (v2.890):**
  `(vs[0], vs[1]) = (Inner { a: n + 10, b: format!("q{}", n) }, Inner { a: n + 11, b: String::from("z") });`
  (local `Vec<Struct>`), `let x: Inner = ...; (vs[0], h2.ps[1]) = (x, Inner { ... });`
  (struct variable + literal), `let t = (Inner { .. }, Inner { .. }); (vs[0], vs[1]) = t;`
  (tuple-local source), `let mut ii = 1; (vs[ii as usize], ii) = (Inner { ... }, 2);`
  (dynamic index + var write with old `ii`), `(ou.mid.xs[0], ou.mid.xs[1]) = (...);`
  (nested field vec), Copy structs `#[derive(Clone, Copy)] struct Pair { x, y }`
  with `(vp[0], vp[1]) = (vp[1], vp[0]);` and `(hp.ps[0], hp.ps[1]) = (vp[1], vp[0]);`,
  Copy enums `#[derive(Clone, Copy)] enum E { A(i32), B }` with
  `(ve[0], ve[1]) = (E::A(n + 60), E::B);` + `if let`, enum swap, field-vec
  enums `(he.es[0], he.es[1]) = (E::A(n + 70), E::B);`, 4-target mix
  `(vs[0], ve[0], k, s) = (...)` (struct/enum/i32/String), wildcard
  `(vs[0], _, h2.ps[1]) = (...)`. Implementation:
  `assigntuple_vec_custom_name` (115) resolves the VecNamed element type
  locally/field-vec via `named_name` and `struct_pos_by_name`/`enum_pos_by_name`
  (`@` markers rejected); `assigntuple_target_ty` (445 -> 455) returns the unit
  sentinel for custom targets; `assigntuple_synths` (820 -> 834) creates custom
  temps with `ty_name: Some(cname)` instead of `ty`; existing
  `StoreIndex`/`StoreFieldIndex` paths write struct/enum values. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,973 /
  `check_stmt` 941 / `infer_matche` 2,040. Boundaries: target after double
  index, mixed custom types `P`/`Q` and custom+String in tuple `if` rejected,
  `if` without `else` as struct value, guards with pending/side-effect format
  (rejected), D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.80 MB); guest **1196/1587 MiB** (reserve 461).
  Regression `tuple_target_vec_custom_rustc_parity` =
  16383/16383/16383/32766 (14 checks) + 3 trap parities + 4 negative checks.
- **Deeper tuple target paths (multi-field chains after index and double indices) (v2.889):**
  `(h2.ps[0].d.b, md.inner.a) = (format!("q{}", n), n + 10);` (multi-field
  chain after index + String), `(h2.ps[0].d.k, h2.ps[1].d.k) = (n + 20, n + 21);`
  (two fields after index), local `Vec<Struct>` element fields
  `(vs[0].d.b, vs[0].d.k) = (format!("s{}", n), n + 30);` + `let sv: String = vs[0].d.b.clone();`,
  double indices `(vv[0][1], vv[1][0]) = (n + 40, n + 41);`, double index + var
  write `let mut a = 1; (vv[0][a as usize], a) = (n + 50, 2);` (old a value),
  mixed String+double index, swap
  `(h2.ps[0].d.k, h2.ps[1].d.k) = (h2.ps[1].d.k, h2.ps[0].d.k);`, wildcard
  `(h2.ps[0].d.k, _, h2.ps[1].d.k) = (n + 70, 999, n + 71);`, chain before
  index `(md.inner.d.b, md.inner.d.k) = (format!("m{}", n), n + 80);`. Negative:
  unknown deep subfield `h2.ps[0].d.z` -> `feld-ziel ... nicht gefunden`,
  target after double index `vv[0][1].x` -> `ziel ... nicht unterstuetzt`,
  immutable deep target -> `variable 'h2' ist nicht mutable`, `Vec<Struct>`
  index target without subfield still `vec-element-ziel ... braucht feld`.
  Implementation: `assigntuple_decode_segs` (34) decodes
  fields/idx1/idx2/trailing; `assigntuple_struct_path_ty` (179) resolves dotted
  paths via `struct_path_parent` (scalar/String); `assigntuple_target_ty`
  (409 -> 445) handles nidx 1/2, trailing paths and `Vec<Vec<scalar>>` inner
  types; `assigntuple_synths` (738 -> 820) synthesizes `AssignField` (dotted
  var), `StoreFieldIndex`, `StoreIndexField`, `StoreFieldElemField`,
  `StoreElemField`, `StoreIndex2`, `StoreIndex`. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,973 /
  `check_stmt` 941 / `infer_matche` 2,040. Boundaries: `Vec<Struct/Enum>` index
  targets without subfield, target after double index, mixed custom types
  `P`/`Q` and custom+String in tuple `if` rejected, `if` without `else` as
  struct value, guards with pending/side-effect format (rejected), D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz
  3.80 MB); guest **1196/1587 MiB** (reserve 461). Regression
  `tuple_target_deep_paths_rustc_parity` = 1023/1023/1023/2046 (10 checks) + 3
  trap parities + 3 negative checks.
- **Direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`) (v2.888):**
  `if h2.ps[0].b == format!("p{}", n) { ... }` (comparison, `!=`), dynamic
  index `h2.ps[(n * 0) as usize].b`, `let s = h2.ps[0].b.clone();`
  (unannotated String let), `let f: String = format!("[{}]", h2.ps[0].b);`,
  `starts_with("p")`/`ends_with("z")`/`contains("p")`, concatenation
  `h2.ps[0].b.clone() + "!"`, nested field vecs
  `ou.ps[0].b == format!("o{}", n)`, nested subfields
  `h2.ps[0].d.b == "d0"`/`ou.ps[0].d.b == format!("od{}", n)`, write+read
  `h2.ps[0].b = format!("qq{}", n); h2.ps[0].b == format!("qq{}", n)`,
  tuple-target String subfield
  `(h2.ps[1].b, ou.xs[0]) = (format!("w{}", n), n + 5); h2.ps[1].b == format!("w{}", n)`,
  annotated `let deep: String = h2.ps[0].d.b.clone();`. Negative: unknown
  subfield `h2.ps[0].z == "p"` -> `element-feld 'z' nicht gefunden`, scalar
  subfield as String `let s: String = h2.ps[0].a;` -> `feld 'a' ist kein string`,
  nested scalar subfield as String `h2.ps[0].d.k` -> `feld 'd.k' ist kein string`.
  Implementation: `str_slots` (7,939 -> 7,973) delegates the new
  `FieldElemField` arm to helper `field_elem_str_slots` (274) which resolves
  `field_vec_base` and `struct_path_parent`, checks the String type and index,
  and loads ptr/len via `checked_load_at`; `is_str_operand` (809 -> 815)
  recognizes `FieldElemField` strings via helper `field_elem_str_is` (147,
  `field_vec_base_loc` + `struct_path_parent`). Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `check_stmt` 941 /
  `infer_matche` 2,040. Boundaries: deeper tuple-target combinations (two
  indices/multi-field chain after index) -> `ziel ... nicht unterstuetzt`, no
  `Vec<Struct/Enum>` index targets without subfield, mixed custom types `P`/`Q`
  and custom+String in tuple `if` rejected, `if` without `else` as struct
  value, guards with pending/side-effect format (rejected), D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz
  3.79 MB); guest **1195/1586 MiB** (reserve 462). Regression
  `field_vec_struct_string_subfield_rustc_parity` =
  16383/16383/16383/32766 (14 checks) + 3 trap parities + 3 negative checks.
- **Tuple target assignments on nested field chains and field-vec indices (v2.887):**
  `(md.inner.a, md.inner.b) = (n + 10, format!("t{}", n));`,
  `(ou.mid.inner.a, ou.mid.xs[0]) = (n + 20, n + 21);`,
  `(md.xs[0], md.xs[1]) = (n + 30, n + 31);`, index plus variable write
  `let mut ii = 1; (md.xs[ii as usize], ii) = (n + 45, 2);` (old `ii` value for
  the index), `Vec<Struct>` element fields
  `(h2.ps[0].a, h2.ps[1].a) = (n + 50, n + 51);`, String subfield + field vec
  `(h2.ps[0].b, md.xs[2]) = (format!("qq{}", n), n + 60);`, field swap
  `(md.inner.a, ou.mid.inner.a) = (ou.mid.inner.a, md.inner.a);`, String chains
  `(ou.mid.inner.b, h2.ps[1].b) = (format!("vvv{}", n), format!("ppp{}", n));`,
  3-target mix `(a, md.inner.a, h2.ps[0].a) = (n + 70, n + 71, n + 72);`,
  wildcard `(md.inner.a, _, h2.ps[1].a) = (n + 80, 999, n + 81);`. Negative:
  immutable `md` -> `variable 'md.inner' ist nicht mutable ('let mut' nötig)`,
  unknown field `md.inner.z` -> `feld-ziel ... nicht gefunden`, index on
  non-vec `md.inner.a[0]` -> `feld 'a' ist kein Vec`. Implementation: parser
  `parse_tuple_assign_stmt` (210 -> 256) parses multi-segment targets (ident +
  loop over `.field`/`[expr]`) and encodes them as marker
  `\u{1}tp:base\u{2}f:field\u{2}i:id...`. Typecheck: `assigntuple_path_parts`
  (43) decodes, `assigntuple_parse_idx`, `assigntuple_struct_field_ty` (98),
  `assigntuple_owner_struct` (113), `assigntuple_target_ty` (162 -> 409)
  resolves field/index/element-field types, `assigntuple_synths` (486 -> 738)
  synthesizes `AssignField` (dotted var), `StoreFieldIndex`, `StoreIndexField`,
  `StoreElemField`, `StoreIndex`, `Assign`; the existing assignment paths
  enforce mutability, field existence and write access. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,939 /
  `check_stmt` 941 / `infer_matche` 2,040. Boundaries: deeper combinations (two
  indices, multi-field chain after an index) -> `ziel ... nicht unterstuetzt`,
  no `Vec<Struct/Enum>` index targets without a subfield, mixed custom types
  `P`/`Q` and custom+String in tuple `if` rejected, `if` without `else` as
  struct value, guards with pending/side-effect format (rejected), D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz
  3.79 MB); guest **1194/1584 MiB** (reserve 464). Regression
  `tuple_target_nested_fields_field_vecs_rustc_parity` =
  1023/1023/1023/2046 (10 checks) + 3 trap parities + 3 negative checks.
- **`split_at` Vec annotations `(&[T], &[T])` (v2.886):**
  `let (a, b): (&[i32], &[i32]) = v.split_at(n as usize);` (lengths and
  indexing of both halves), `let (mut c, d): (&[i32], &[i32]) = v2.split_at((n + 1) as usize);`,
  `Vec<String>` with `(&[String], &[String])` incl. `x[0] == "a"`/`y[0] == "c"`,
  `Vec<u8>` with `(&[u8], &[u8])` incl. `p[1] == 2u8 && q[0] == 3u8` (U8/I32
  normalization), field vec
  `let (f1, f2): (&[i32], &[i32]) = h.v.split_at(n as usize);`
  (`Holder { v: Vec<i32> }`), String `split_at` still with `(&str, &str)`,
  fixed index `v3.split_at(2)` with `g1[0] == 7 && g1[1] == 8 && g2[0] == 9 && g2[2] == 11`.
  Negative: wrong element type `(&[i64], &[i64])` on `Vec<i32>` ->
  `annotation erwartet 'Vec<i64>', aber wert ist 'Vec<i32>'`, scalar annotation
  `(i32, i32)`/`(String, String)` -> `annotation erwartet 'kein Vec'`, arity 3
  -> `annotation hat 3 elemente, 2 angegeben`. Implementation: parser
  `parse_tuple_type_struct` (122 -> 238) parses `Vec<...>` via
  `parse_vec_elem2` and `&[T]`/`&mut [T]` slice types; `synth_tret_struct`
  takes `isvec`/`vecelem`/`vecname` and creates marker fields with
  `field_vec`/`field_vec_name` (key e.g. `@tret(Vec<i32>,Vec<i32>)`).
  Typecheck: new helper `check_split_vec_ann_types` (126) checks two
  annotation elements for `field_vec == et` incl. U8/I32 normalization;
  `split_at_lettuple` (679 -> 678) calls it instead of rejecting. Top
  unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 / `check_for_iter` 4,663 /
  `str_slots` 7,939 / `check_stmt` 941 / `infer_matche` 2,040. Boundaries: no
  nested field chains (`s.a.b`), no field-vec indices (`s.v[i]`), no
  `Vec<Struct/Enum>` index targets/custom split (still only
  `Vec<scalar/String>`), mixed custom types `P`/`Q` and custom+String in tuple
  `if` rejected, `if` without `else` as struct value, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.78 MB); guest
  **1192/1582 MiB** (reserve 466). Regression
  `split_at_vec_annotation_rustc_parity` = 941/941/1023/2046 (10 checks) + 3
  trap parities + 3 negative checks.
- **Custom struct/enum elements in unannotated tuple `if` expressions (v2.885):**
  `let t = if n > 0 { (p1, e1) } else { (p2, e2) };` (struct + enum variables,
  then `t.0.x`/`t.1` and destructuring `let (p3, e3) = t;`),
  `if n > 0 { (p4a, E::B) } else { (p4b, E::A(n)) }` (enum literals), direct
  tuple literals `(P { x: n + 5, y: 1 }, E::A(n + 6))` vs
  `(P { x: n + 7, y: 2 }, E::B)`, custom + mixed default/suffix literals
  `(p6a, 1)` vs `(p6b, 2i64)` (default i32 -> i64), scalar-mixed first
  `(1, p7a)` vs `(2i64, p7b)`, custom + float mix `(p8a, 1.5)` vs
  `(p8b, 2.5f32)` (default f64 -> f32), `let p9c: P = t9.0; let e9c: E = t9.1;`,
  direct destructuring
  `let (p10, e10) = if n > 0 { (p10a, E::A(n)) } else { (p10b, E::B) };`,
  `t.0.x`/`t.0.y` field access, `F::Y(String)` payload with `if let F::Y(y)`,
  struct with String field `PN { name, k }` incl. `tn.0.name == format!(...)`,
  copy of the marker struct `let u13 = t13;`. Mismatches P/Q, E/F and
  scalar-vs-String are rejected. Implementation: `tup_marker_from_expr`
  (140 -> 148) carries custom names from `vec_hint_classify` into the marker
  (`@tret(P,E)`) instead of rejecting them; `merge_tuple_if_markers`
  (105 -> 117) passes equal custom names through and combines default
  int/float with the counterpart; `ensure_tup_marker_struct` (67 -> 108)
  parses element names, resolves struct/enum slots via `struct_slots_idx`/
  `enum_slots_idx` and builds `customs`/`tys`/`widths`/`allslots` for
  `ensure_tup_local_struct`. `if_tuple_marker` stays 125. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,939 /
  `check_stmt` 941 / `infer_matche` 2,040. Boundaries: no nested field chains
  (`s.a.b`), no field-vec indices (`s.v[i]`), no `Vec<Struct/Enum>` index
  targets, mixed custom types `P`/`Q` and custom+String in tuple `if`
  rejected, `if` without `else` as struct value, `split_at` Vec annotation,
  guards with pending/side-effect format (rejected), D4 host imports/lazy
  mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.78 MB);
  guest **1192/1581 MiB** (reserve 467). Regression
  `tuple_if_custom_elements_rustc_parity` = 4095/4095/4095/8190 (12 checks) +
  3 trap parities + 3 negative checks.
- **Custom struct/enum elements in tuple locals and destructuring (v2.884):**
  `let t = (p, e); let (p2, e2) = t;` (struct + enum payload, then
  `p2.x`/`p2.y` and `if let E::A(v) = e2`), `let t = (p, e);` with `E::B`
  (`e3 == E::B`), direct literals
  `let (p4, e4) = (P { x: n + 2, y: n + 3 }, E::A(n + 4));`, 4-target mix
  `let (p5, k5, e5, z5) = (p5a, 5, e5a, n + 7);`, mut bind
  `let (mut p6, e6) = t6; p6.x += 10;`, `t.0`/`t.1` field access (incl.
  `t.0.x`, `matches!(t.1, E::A(_))`, `if let E::A(v) = t.1`), wildcards
  `let (_, e8) = t8;` / `let (p9, _) = t9;`, annotated field reads
  `let p10: P = t10.0; let e10: E = t10.1;`, `F::Y(String)` payload
  destructuring, `let (mut p12, _) = t12; p12.y = n + 99;`, two structs
  `(P { .. }, P { .. })`. `let t = (p, e);` with `t.0`/`t.1` and
  `let p2: P = t.0;` already worked before. Implementation:
  `let_tuple_var_parts` (292 -> 397) handles custom elements: struct via
  `struct_pos_by_name` (slot copy into fresh locals, `env_define_multi` with
  `CompositeId::Struct`, values as `FieldGet`), enum via `enum_pos_by_name`
  (single-slot `VarEntry::Single` with `enum_hint = 1 + ei` respectively multi
  `CompositeId::Enum` with slot copies), unknown custom name as error.
  `check_stmt1_lettuple` (476 -> 642) detects custom elements in the
  `TupleLit` path (`StructLit`/`EnumLit` or `Var` with
  `CompositeId::Struct`/`Enum`), synthesizes `let \\u{1}tlitN = (..)`, checks
  it via `check_stmt1`, calls `let_tuple_var_parts` and pushes both statements
  into `pending`. Top unchanged: `infer_chain` 13,969 / `infer_methodcall`
  12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 / `check_for_iter`
  4,663 / `str_slots` 7,939 / `check_stmt` 941 / `infer_matche` 2,040.
  Boundaries: no nested field chains (`s.a.b`), no field-vec indices
  (`s.v[i]`), no `Vec<Struct/Enum>` index targets, custom struct/enum tuple
  elements in unannotated tuple `if` still rejected, `if` without `else` as
  struct value, `split_at` Vec annotation, guards with pending/side-effect
  format (rejected), D4 host imports/lazy mount, unions/repr/inline asm.
  Browser `big ok` (Chrome 159, gz 3.78 MB); guest **1192/1581 MiB** (reserve
  467). Regression `tuple_custom_elements_rustc_parity` =
  4095/4095/4095/8190 (12 checks) + 3 trap parities + 3 negative checks.
- **Tuple target assignments on struct fields and Vec indices (v2.883):**
  `(p.x, p.y) = (n, n + 1);`, field swap `(p.x, p.y) = (p.y, p.x);`,
  Vec index swap `(v[0], v[2]) = (v[2], v[0]);`, call into mixed targets
  `(v[1], p.x) = mkpair(n);`, String field + i32 `(p.name, k) = mks(n);`,
  `Vec<String>` index + String swap
  `(vs[0], q) = (q.clone(), vs[1].clone());`, 3-target mix
  `(a, v2[1], p.y) = (n + 5, n + 6, n + 7);`, dynamic indices
  `(v3[n as usize], v3[(n + 1) as usize]) = (100, 200);`, index plus variable
  write `(v3[i as usize], i) = (n + 9, 2);` (old i for the index), String field
  + String var `(p.name, q) = (format!("z{}", n), String::from("w"));`,
  wildcard `(x, _, y) = (n + 20, 99, n + 21);`, field-to-field
  `(p2.name, p2.x) = (p.name.clone(), p.y);`. Implementation: targets are
  encoded in `AssignTuple.names` as markers (`\u{1}tf:var:field` /
  `\u{1}ti:var:indexId`); parser `tuple_assign_ahead` (73 -> 67) scans balanced
  parentheses instead of an ident list only and `parse_tuple_assign_stmt`
  (117 -> 210) parses `var`, `var.field`, `var[expr]`. Typecheck:
  `assigntuple_field_parts` (38) / `assigntuple_index_parts` (46),
  `assigntuple_target_ty` (56 -> 162) resolves struct field types
  (scalar/String; Vec/Option fields rejected) and `Vec<scalar/String>` index
  elements, `assigntuple_synths` (398 -> 486) evaluates the RHS into temps
  first and emits `Stmt::AssignField`/`Stmt::StoreIndex`/`Stmt::Assign` in
  order; mutability and field existence are enforced through the existing
  statement paths. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 /
  `check_for_iter` 4,663 / `str_slots` 7,939 / `check_stmt` 941. Boundaries: no
  nested field chains (`s.a.b`), no field-vec indices (`s.v[i]`), no
  `Vec<Struct/Enum>` index targets, tuple elements custom struct/enum, `if`
  without `else` as struct value, `split_at` Vec annotation, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.78 MB); guest
  **1191/1580 MiB** (reserve 468). Regression
  `tuple_target_fields_indexes_rustc_parity` = 3967/3967/4095/8190 (12 checks)
  + 3 trap parities + 3 negative checks.
- **Literal `Some(..)`/`None` scrutinees in `match`/`if let` (v2.882):**
  `let v1: i32 = match Some(n + 1) { Some(x) => x * 2, None => -1 };`,
  `let s1: String = match Some(format!("a{}", n)) { Some(x) => format!("[{}]", x), None => String::from("n") };`,
  `if let Some(x) = Some(n + 3) { x } else { 0 }`,
  `match Some(E::A(n)) { Some(E::A(v)) => v + 10, Some(E::B) => -1, None => -2 }`
  (i32 and String), literal patterns
  `match Some(n) { Some(2) => 50, Some(5) => 60, Some(x) => x + 300, None => 0 }`,
  `match Some(7) { Some(7) => 70, Some(x) => x, None => 0 }`,
  `Some(String::from("lit"))`, `Some(E::B)`; statement match on `Some(n)` with
  assignment/literal arms; statement `if let Some(x) = Some(n + 10)`, String
  payload `Some(format!("q{}", n))`, nested `Some(E::A(v))` and else branch.
  `None`: `match None { Some(x) => x, None => 9 }`, wildcard, guards
  `match None { Some(x) if x > 0 => x, None if n > 1 => 4, _ => 5 }`,
  `if let Some(x) = None { x } else { 7 }` (expression and statement).
  Implementation: parser `parse_match_call_expr` takes `as_stmt` (257 -> 283);
  `desugar_mcall_optlit` (669) turns `Some(..)` into a block with synthetic
  `let \u{1}olN = Some(...)` + `MatchE` (or `Stmt::Match` in statement mode);
  `mcall_arms_to_marm` (501) maps
  `SomeBind`/`NonePat`/`SomeEnum`/`SomeLit` (the latter as synthetic bind +
  guard `synth == lit`) and wild, rejecting only `SomeEnumNested`/`ResOk`/
  `ResErr`; `build_none_selected` (337) selects None/wild arms for `None`
  incl. guard if chain and reports `match None: None- oder _-arm fehlt`;
  `match_call_ahead` routes `match None {`. Typecheck:
  `check_stmt_iflet_optlit` (371) handles statement `if let` with `Some(..)`
  (synthetic let + `Stmt::Match`) and `None` (selected then/else branch);
  `check_stmt` (1262 -> 941) and `check_stmt1_let` (1079 -> 778) shrank by
  extracting `check_let_block_init` (393). Block-init pending fix:
  pre-statements of a block initializer are taken out of `self.pending`
  before tail inference and sequenced in a true-if wrapper before the tail
  statement; previously `match_arm_body` (in `infer_matche`) stole these outer
  init statements into the arm body, so
  `{ let o = Some(n + 3); match o { Some(x) => x, None => 0 } }` returned 0
  instead of `n + 3`. Selfhost fixes: no `some: false` bool pattern, no
  `acc.clone()` on `Option<Expr>`, no `match &arm.guard`. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,939 /
  `infer_matche` 2,040. Boundaries: tuple target only plain variables (not
  fields/indexes), tuple elements custom struct/enum, `if` without `else` as
  struct value, `split_at` Vec annotation, guards with pending/side-effect
  format (rejected), D4 host imports/lazy mount, unions/repr/inline asm.
  Browser `big ok` (Chrome 159, gz 3.77 MB); guest **1190/1579 MiB** (reserve
  469). Regression `literal_option_scrutinee_rustc_parity` =
  131071/131071/131071/262142 (17 checks) + 3 trap parities + 3 negative checks.
- **Unannotated tuple `if` expressions with mixed default/suffix literals (v2.881):**
  `let t1 = if n > 0 { (n, 1) } else { (n, 2i64) };` (default i32 + suffix
  i64 -> marker `@tret(i32,i64)`, branch coercion), suffix first
  `if n > 0 { (n, 3i64) } else { (n, 4) }`, cast branch
  `(n as i64, 1)` vs `(n as i64, 2i64)`, float
  `if n > 0 { (n, 1.5) } else { (n, 2.5f32) }` (default f64 -> f32), float
  suffix first `(n, 3.5f32)` vs `(n, 4.5)`, negative default
  `(n, -1)` vs `(n, 2i64)`, multi-element mix
  `(1, 2.5, -3)` vs `(4i64, 5.5f32, 6i64)`, destructuring
  `let (a8, b8) = if n > 0 { (n, 7) } else { (n, 8i64) };`. Explicit
  mismatches are still rejected (`1i32` vs `2i64`, `1.5f64` vs `2.5f32`,
  `1` vs `String::from("x")`): branch checking against the merged marker
  enforces suffix/type matching. Implementation: `if_tuple_marker` (122 -> 125)
  calls `merge_tuple_if_markers` (105) on marker mismatch; it compares both
  `TupleLit` elements via `vec_hint_classify` and merges default int i32 + i64
  -> i64 respectively default float f64 + f32 -> f32, otherwise false. Helpers
  `tuple_default_int` (39) and `tuple_default_float` (39) recognize
  `IntLit`/`FloatLit` with `suffix Unit` incl. unary neg. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787
  / `parse_stmt` 4,305 / `check_for_iter` 4,663 / `str_slots` 7,939.
  Boundaries: tuple target only plain variables (not fields/indexes), tuple
  elements custom struct/enum, `if` without `else` as struct value, literal
  scrutinees `Some(..)`/`None`, `split_at` Vec annotation, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.76 MB); guest
  **1185/1573 MiB** (reserve 475). Regression
  `tuple_if_mixed_literals_rustc_parity` = 255/255/255/510 (8 checks) + 3 trap
  parities + 3 negative checks.
- **Guards and `panic!`/`unreachable!` arm values in string-valued matches (v2.880):**
  `match e { E::A(v) if v > 100 => format!("big{}", v), E::A(v) => format!("n{}", v), E::B => String::from("b") }`
  (false guard falls through to the next arm), `if v > -1` (true), MatchCall
  `match mkos(n) { Some(x) if x.len() > 1 => format!("[{}]", x), Some(x) => x.clone(), None => String::from("n") }`,
  guard fallthrough `Some(x) if x.len() > 5 => String::from("big")`, inner enum
  guards `match mke(n) { Some(E::A(v)) if v > 3 => format!("big{}", v), Some(E::A(v)) => format!("small{}", v), Some(E::B) => ..., None => ... }`,
  String payload `Some(F::Y(y)) if y.len() > 1`, `Option<Enum>` variable guard
  `match oe { Some(E::A(v)) if v > 3 => ..., Some(E::A(v)) => ..., Some(E::B) => ..., None => ... }`,
  guard comparison `Some(x) if x == "s5"`, statement/block guards with local
  pre-statements (`let q = side(1, &mut c0); format!(...)`) and guard side
  effect `E::A(v) if flag(v, &mut c2)` (exactly once, fallthrough). Guards with
  pending (e.g. `format!` in the guard) or non-bool are rejected. Diverging arm
  values: `E::B => panic!("...")`, `E::B => { panic!("..."); }`,
  `E::B => unreachable!("...")`, `=> { panic!("no"); }` (not selected) as well
  as in MatchCall option/enum arms; only the selected arm traps, non-selected
  panic/unreachable arms do not run. Outer-pending fix: `str_match_eval_val`
  isolates existing outer pending (`let outer_p = take_pending()` before the
  pre-statements, restore at the end); previously pre-statements in MatchCall
  arms stole the scrutinee `CallStore` from `self.pending`, so
  `match mkos(n) { Some(x) => { let q = 4; String::from("ab") } None => ... }`
  returned a wrong value; the new regression part `s15` with
  `side(4, &mut c1)` in the Some arm verifies this. Implementation:
  `str_match_eval_val` (206 -> 322) recognizes `Expr::Unreachable` as arm value
  and block panic (`Stmt::Expr Unreachable`) and restores outer pending;
  `str_match_eval_arm` (68 -> 133) infers the guard as bool, rejects pending
  guards and returns it via `out_guard`; new helper `str_match_arm_step` (159)
  builds per-arm condition (tag + inner enum + guard) and if/trap/else
  wrapping; `str_match_call_slots` (671 -> 750) combines guards with `&&`
  (incl. `unconditional` wildcard guard), starts `acc` with a trap fallback and
  uses `TExpr::BoolLit(true)` instead of `true_texpr()` (selfhost enum
  assignment rule). `str_slots` (8,002 -> 7,939) shrank by moving the per-arm
  logic into the helper. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 /
  `check_for_iter` 4,663. Boundaries: unannotated `let t = mkq(n)?;` is done
  since v2.879; tuple target only plain variables (not fields/indexes),
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, literal scrutinees
  `Some(..)`/`None`, `split_at` Vec annotation, guards with pending/side-effect
  format (rejected), D4 host imports/lazy mount, unions/repr/inline asm.
  Browser `big ok` (Chrome 159, gz 3.76 MB); guest **1184/1572 MiB** (reserve
  476). Regression `string_match_guards_panic_rustc_parity` =
  65535/65535/65535/131070 (16 checks) + 4 trap parities + 3 negative checks.
- **Unannotated tuple locals from `?` (v2.879):**
  `let t0 = mkq(n)?; let (a0, b0) = t0;`, wildcard
  `let t1 = mkq(n)?; let (a1, _) = t1;`, field access
  `let t2 = mkq(n)?; if t2.0 == n + 1 && t2.1 == n + 2`, mixed
  `let t3 = mkl(n)?; let (a3, b3): (i32, i64) = t3;`, String
  `let t4 = mkqs(n)?; let (s4, k4) = t4;`, annotated mutable String
  `let t5 = mkqs(n)?; let (mut s5, k5): (String, i32) = t5; s5.push_str("!");`,
  String field access
  `let t6 = mkqs(n)?; if t6.0 == format!("s{}", n) && t6.1 == n + 3`,
  `let mut t7 = mkq(n)?; let (mut a7, b7) = t7; a7 += 10;`, order via fields
  `let t9 = mkq(n)?; let (c9, d9): (i32, i32) = (t9.1, t9.0);`, copy
  `let t11 = mkq(n)?; let t12 = t11; let (a11, b11) = t12;`, `runmany` with
  String+i32 annotated `?` tuple; error propagation `entry(0) == -1`,
  `entry2(0) == -2`. Implementation: `let_tuple_var_parts` (286 -> 292) also
  accepts `@tuple` Result-tuple structs (besides `@tret(`/`@tup(`);
  `struct_field_pos_opt` (20 -> 32) allows `.0`/`.1` field access (`f0`/`f1`)
  on `@tuple` structs via `field_pos_of` index mapping (scalar and custom
  String). Annotations still go through `check_tuple_ann_types`. Top
  unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 / `check_for_iter` 4,663.
  Boundaries: tuple target only plain variables (not fields/indexes),
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, guards in string
  matches, `panic!`/`Unreachable` as string arm value, literal scrutinees
  `Some(..)`/`None`, `split_at` Vec annotation, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.76 MB); guest
  **1183/1572 MiB** (reserve 476). Regression
  `tuple_question_unannotated_local_rustc_parity` = -1/2047/2047/-2/2048/4096
  (11 checks) + 3 trap parities + negative check.
- **Tuple-pattern type annotations with `?`/`split_once`/`split_at` init (v2.878):**
  `let (a0, b0): (i32, i32) = mkq(n)?;`,
  `let (s1, k1): (String, i32) = mkqs(n)?;`, mixed
  `let (a2, b2): (i32, i64) = mkl(n)?;`,
  `let (mut a3, b3): (i32, i32) = mkq(n)?; a3 += 5;`, wildcard
  `let (a4, _): (i32, i32) = mkq(n)?;`,
  `let t5: (i32, i32) = mkq(n + 1)?; let (a5, b5): (i32, i32) = t5;`,
  `let (a6, b6) = mkq(n + 2)?; let (c6, d6): (i32, i32) = (a6 + 1, b6 + 2);`,
  swap via annotated tuple literal
  `let (a8, b8): (i32, i32) = (b7, a7);`; error propagation via
  `let r = run(n); r.unwrap_or(-1)` with `entry(0) == -1`;
  `let (key1, val1): (&str, &str) = text1.split_once(":").unwrap();`,
  `let (key2, val2): (&str, &str) = text2.split_once(":").unwrap();`
  (format! String), `let (l3, r3): (&str, &str) = text3.split_at(2);`.
  Validation: type match (`let (a, b): (i64, i64) = mkq(n)?` ->
  `let-tuple: annotation erwartet 'i64', aber wert hat typ 'i32'`), arity
  (`(i32, i32, i32)` -> `annotation hat 3 elemente, 2 angegeben`),
  String-vs-i32 both directions, wrong split_once annotation, `split_at` on
  Vec with annotation (`annotation fuer split_at auf Vec nicht unterstuetzt`).
  Implementation: `check_lettuple_question` (510 -> 600) validates `ty_ann`
  via `check_tuple_ann_types` with logical element types from the Result tuple
  struct (`rq_ok` `PayloadTy::Named`, custom String -> `Ty::Str`) or fallback to
  `vals` types; the v2.870 guard `typ-annotation mit '?'-init nicht
  unterstuetzt` is removed. `split_once_lettuple` (955 -> 976) validates
  `[Ty::Str, Ty::Str]`; `split_at_lettuple` (653 -> 679) validates the String
  branch `[Ty::Str, Ty::Str]` and rejects annotation in the Vec branch.
  Selfhost fix: local copy before `TExpr::ty_of` (custom argument must be a
  variable). Top unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,305 / `check_for_iter` 4,663.
  Boundaries: unannotated `let t = mkq(n)?;` (tuple local from `?` without
  annotation), tuple target only plain variables (not fields/indexes),
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, guards in string
  matches, `panic!`/`Unreachable` as string arm value, literal scrutinees
  `Some(..)`/`None`, `split_at` Vec annotation, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.76 MB); guest
  **1183/1572 MiB** (reserve 476). Regression
  `tuple_pattern_question_ann_rustc_parity` = -1/4095/4095/-2/4096/8192
  (12 checks) + 3 trap parities + 5 negative checks.
- **`match` on `Option<Enum>` variables with inner enum patterns and bindings (v2.877):**
  value match `let v1: i32 = match oe { Some(E::A(x)) => x * 2, Some(E::B) => -1, None => 0 };`,
  wildcard `_ => 7`, guards
  `Some(E::A(x)) if x > 3 => x * 10, Some(E::A(x)) => x, ...`; string arms
  `let s1: String = match oe { Some(E::A(x)) => format!("a{}", x), Some(E::B) => String::from("b"), None => String::from("n") };`;
  String payload enum
  `match of1 { Some(F::Y(y)) => format!("y{}", y), Some(F::X(x)) => format!("x{}", x), Some(F::Z) => String::from("z"), None => String::from("n") }`,
  wildcard after inner arms, `Some(F::Y(y)) => y.clone()`; two-field payload
  `Some(G::P(a, b)) => a + b`; value match with String bind
  `Some(F::Y(y)) => y.len() as i32`. Statement matches with bindings:
  `match oe { Some(E::A(x)) => { sv = x + 100; } Some(E::B) => { sv = 50; } None => { sv = -5; } }`,
  String bind in block
  `Some(F::Y(y)) => { if y == format!("y{}", n) { sf = y.len() as i32; } }`,
  wildcard statement match, arm with local lets and `format!` block;
  counter order (only the selected arm runs, c0 == 1);
  `if let Some(E::A(x)) = oe` stays unchanged. Exhaustiveness: complete inner
  coverage counts for the outer variant (`Some(E::A)` + `Some(E::B)` covers
  `Some`); missing inner patterns still report `nicht alle varianten von enum
  '__opt_E' abgedeckt: Some`. Implementation: parser `some_inner_ahead` (31)
  and `parse_some_inner_alt` (94) parse `Some(Enum::Variante(binds))`;
  `parse_match_common` 429 -> 450. Typecheck: `enum_inner_pei_ivv` (66,
  out-params pei/ivv) resolves payload enum and inner variant;
  `match_inner_cov` (58, parallel vecs for variant/inner/guard instead of
  tuples with `Option<String>` because of the selfhost subset) returns fully
  covered outer variants to `check_match_exhaustive`/`check_match_exhaustive_e`
  (`extra_cov`); `match_inner_binds_alias` (154) binds inner payloads in the
  value match (`infer_matche`: alias slots, String 2 slots, custom as copy),
  `match_inner_binds_copy` (178) in the statement match (`check_stmt1_match`:
  target slots + `binds_t` pairs, String/custom); `str_match_eval_arm`
  extended (inner pei/ivv -> `str_match_binds_define` on `base + pbase_outer`),
  inner tag condition in `str_slots` MatchE. Frames: `str_slots` (7,973 ->
  8,002), `infer_matche` (1,993 -> 2,040), `check_stmt1_match` (1,513 ->
  1,552); top unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `check_for_iter` 4,663. Boundaries: tuple target
  only plain variables (not fields/indexes), annotation with `?`/`split_at`/
  `split_once` init, unannotated tuple if with mixed default/suffix literals,
  tuple elements custom struct/enum, `if` without `else` as struct value,
  guards in string matches, `panic!`/`Unreachable` as string arm value, literal
  scrutinees `Some(..)`/`None`, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.76 MB); guest
  **1183/1572 MiB** (reserve 476). Regression
  `match_option_enum_inner_rustc_parity` = 32767/32767/65534 (15 checks) +
  3 trap parities + negative check.
- **Tuple target assignments `(a, b) = ...` (v2.876):**
  `(a, b) = (3, 4);`, swap `(a, b) = (b, a);`, chained swaps
  `(b, c1) = (c1, b);`, `(a, b) = mk(n);`, mixed `(a, b64) = mkl(n);`, String
  tuples `(s, k) = mks(n);` and `(s, k) = (format!("q{}", n), 7);`, String
  swap `(s, t) = (t.clone(), s.clone());`, f64 self-referential
  `(a, b) = (a + b, a - b);`, placeholders `(x, _) = (n + 5, 99);` and
  `(_, y) = (n + 6, n + 7);`, if-tuple
  `(a, b) = if n > 0 { (n, 1) } else { (n, 2) };`, tuple variable
  `(a, b) = tt;`, 3-tuple `(p, q, r) = (n + 1, n + 2, n + 3);`,
  `(flag, z) = (n == 5, n + 9);`, `&mut` call `(u, v) = mkc(n, &mut c);`
  (c == 1), tuple literal side effects
  `(u, v) = (mkv(1, &mut c), mkv(2, &mut c));` (c == 3, u == 101, v == 102),
  self-referential `(u, v) = (u + v, u * v);`, consecutive swaps
  `(si, sb) = (si + n, sb + n); (si, sb) = (sb, si);`. The RHS is fully
  evaluated into temps before targets (existing mutable variables, left to
  right) are assigned; `_` discards; arity and types are checked; a
  non-mutable target is rejected with `variable 'a' ist nicht mutable ('let
  mut' noetig)`. Implementation: new AST `Stmt::AssignTuple { names, value }`;
  parser lookahead `tuple_assign_ahead` (73) and `parse_tuple_assign_stmt`
  (117) parse `(name, ...) = expr;`; hook in `parse_stmt` (4,263 -> 4,305).
  Typecheck: `assigntuple_target_ty` (56) checks target env (scalar/String)
  and rejects enum/non-scalar/unknown; `assigntuple_synths` (398) creates
  fresh temp names and synthetic statements per RHS — for `TupleLit` typed
  element lets matching the target types (String for `format!`/literals, `_`
  with `is_str_operand` detection), otherwise unannotated
  `let __ta = <value>;` + `let (<temps>) = __ta;` via the Var path — then
  `target = temp` (skipping `_`); `check_stmt1_assigntuple` (57) as wrapper;
  `check_stmt` dispatches `AssignTuple` early via `check_block_core`.
  `Stmt::AssignTuple` arms in `note_stmt_expr_deep`, `clos_stmts_have_return`
  and `ab_free_stmts`. `fn_ret_tuple_at` (68 -> 71) subtracts extra mut slots
  from `fn_mut_slots_at`, so unannotated tuple lets from `&mut` calls
  (`let t = mkc(n, &mut c)`) work. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `check_for_iter`
  4,663. Boundaries: tuple target only plain variables (not fields/indexes),
  `match oe { Some(E::A(v)) => .. }` on an `Option<Enum>` variable (parser
  `parse_match_common` accepts only ident binds inside `Some(...)`; nested
  `match` works), annotation with `?`/`split_at`/`split_once` init,
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, remaining
  `Option<Enum>` string matches, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.75 MB); guest
  **1178/1565 MiB** (reserve 483). Regression
  `tuple_target_assign_rustc_parity` = 1048575/1048575/2097150 (20 checks)
  + 3 trap parities + negative check.
- **String-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings (v2.875):**
  `let s1: String = match e { E::A(v) => format!("a{}", v), E::B => String::from("b") };`,
  block arm with local lets `{ let k = v * 2; format!("a{}", k) }`, enum with
  String payload `match f { F::Y(y) => format!("y{}", y), F::X(v) => format!("x{}", v), F::Z => String::from("z") }`,
  `match mkf(n) { Some(F::Y(y)) => format!("[{}]", y), Some(F::X(v)) => format!("x{}", v), Some(F::Z) => ..., None => ... }`,
  `if let Some(F::Y(y)) = mkf(n)`, `match mke(n) { Some(E::A(v)) => format!("a{}", v), Some(E::B) => String::from("b"), None => String::from("n") }`,
  wildcard `_`, `if let Some(E::A(v)) = mke(n) { format!("a{}", v) } else { String::from("z") }`,
  `match mkos(n) { Some(x) => format!("[{}]", x), None => String::from("n") }`
  and `if let Some(x) = mkos(n)`, `Option<String>` variable
  `match os { Some(x) => { let k = x.len() as i32; format!("{}:{}", x, k) }, None => String::from("n") }`
  and `if let Some(x) = os`, nested
  `match oe { Some(x) => match x { E::A(v) => format!("a{}", v), E::B => String::from("b") }, None => String::from("n") }`
  and `if let Some(x) = mke(n) { match x { .. } } else { .. }`, `"b".to_string()`
  arm, nested `if` inside a match arm. The scrutinee is evaluated exactly once
  and only the selected arm runs (`match mkc(n, &mut c18)` + `mks(1, &mut c18)`
  in the Some arm or `mks(2, &mut c18)` in the None arm -> c18 == 2).
  Implementation: the `str_slots` MatchE arm now calls `str_match_eval_arm`
  (53); the rejection "string-match mit bindungen nicht unterstuetzt" is
  removed. New helpers: `str_match_eval_val` (206) checks all arm body
  pre-statements, collects pending statements and runs `str_if_assign`;
  `str_match_binds_define` (133) binds payload names via
  `enum_variant_payloads_at`/`enum_vw_row`/`enum_named_row`/`variant_field_width`/
  `define_payload_bind` (String -> Multi Str with 2 slots, custom ->
  `define_payload_bind`, scalars single); `str_match_call_slots` (671)
  evaluates `MatchCall` scrutinees via `opt_ad_eval` and builds a reverse If
  chain for `Wild`/`NonePat`/`SomeBind`/`SomeLit`/`SomeEnum`/`SomeEnumNested`
  with temp pair and `opt_ad_cleanup`; `str_mc_bind_some` (100) binds
  `SomeBind` payloads (String/Struct/Enum/scalar); `str_slots_matchcall_arm`
  (63). `opt_ad_eval` (530) is unchanged; new helper `opt_ad_call_eidx` (51)
  supports `Option<String>` returns (`__opt_String` via
  `fn_ret_opt_elem_at == Ty::Str`). `str_slots` (8,059 -> 7,973) shrank
  because the match-arm logic moved into the helpers. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,263 / `check_for_iter` 4,663. Boundaries:
  `match oe { Some(E::A(v)) => .. }` on an `Option<Enum>` variable (parser
  `parse_match_common` accepts only ident binds inside `Some(...)`; nested
  `match` works), guards in string matches (negative check),
  `panic!`/`Unreachable` as string arm value, `if` without `else`, literal
  scrutinees `Some(..)`/`None`, tuple/String restrictions, D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159,
  gz 3.75 MB); guest **1175/1562 MiB** (reserve 486). Regression
  `string_match_option_enum_rustc_parity` = 983039/1023999/2047998 (19 checks)
  + 3 trap parities + negative check.
- **Tuple `if` expressions in lets, destructuring and field access (v2.874):**
  `let t0: (i32, i32) = if n > 0 { (n, 1) } else { (n, 2) };`,
  `let t1: (i32, i32) = if n > 0 { mk(n) } else { mk(n + 1) };`, unannotated
  `let t2 = if n > 0 { mk(n) } else { mk(n + 1) };` and
  `let t3 = if n > 0 { (n, 10) } else { (n, 20) };`; destructuring
  `let (a4, b4) = if n > 0 { (n, 1) } else { (n, 2) };`,
  `let (a5, b5) = if n > 0 { mk(n) } else { mk(n + 1) };`,
  `let (mut a18, b18): (i32, i32) = if ...`, 3-tuple
  `let (a19, b19, c19) = if ...`; field access
  `let a6 = if n > 0 { (n, 1) } else { (n, 2) }.0;` and
  `let a7 = (if n > 0 { mk(n) } else { mk(n + 1) }).1;`; mixed `(i32, i64)`
  calls, suffixed tuple literals, String tuple calls `mks(n)` annotated/
  unannotated, String tuple literals `(format!(..), n)`/`(String::from("z"), 0)`,
  struct `if` (`P { .. }`/`mkp(n)`), branch pre-statements with counter
  (`c15 += 1/2`) and locals `let k = n * 2`, nested annotated `if`.
  Implementation: `composite_values` gained an If arm via `composite_if_slots`
  (420): temp slots per struct slot, condition pending, branch pre-statements
  via `str_branch_pre` (with env mark), branch `composite_values`, assigns into
  the temp slots, void If, returns temp `FieldGet`s. Marker helpers:
  `tup_marker_from_expr` (140) detects calls (`fn_ret_tuple_at`/
  `fn_ret_name_at` with `@tret(`), tuple literals (via `vec_hint_classify`,
  String as `String`) and var structs; `ensure_tup_marker_struct` (67) creates
  scalar `@tret` structs (String tuple structs exist from the parser);
  `if_tuple_marker` (122) compares both branch markers. Hook in
  `check_let_unnannotated` (2,913 -> 2,975) synthesises an annotated let for
  unannotated tuple ifs; `check_stmt1_lettuple` (325 -> 484) handles If init
  with temp let + `let_tuple_var_parts` (incl. `ty_ann` check) via `pending`.
  Top unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,263 / `check_for_iter` 4,663.
  Boundaries: unannotated tuple if with mixed default/suffix literals
  (explicit suffix required), tuple elements custom struct/enum, `if` without
  `else` as struct value, tuple if in match/closure branches, annotation with
  `?`/`match`/`split_at`/`split_once` init, tuple target, custom elements other
  than String in tuple locals, `Option<Enum>` string matches, D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159,
  gz 3.73 MB); guest **1172/1557 MiB** (reserve 491). Regression
  `tuple_if_expr_rustc_parity` = 2090163/2064383/4128766 (19 checks) +
  3 trap parities.
- **Unannotated empty Vec::new()/vec![] with element-type inference from later push (v2.873):**
  `let mut v1 = Vec::new(); v1.push(7); v1.push(n + 1);` (i32),
  `let mut v2 = vec![]; v2.push(String::from("a")); v2.push(format!("b{}", n));`
  + `join("-")`, `v3.push(s.clone())`/`s.to_string()` (String vars),
  `1.5`/`n as f64` (f64), `10i64`/`n2` (i64), `true`/`n == 5` (bool),
  `P { x: n }`/`mkp(n)`/`p.clone()` (Struct), `E::A(n)`/`mke(n)` (Enum),
  conditional `if n > 0 { v9.push(3); }`,
  `while v10.len() < 3 { v10.push(5); }`, block init
  `{ let mut v = Vec::new(); v.push(n); v.push(n + 2); ... }`, `(n + 1) * 2`,
  `format!("k{}", n).len() as i32`, `for _i in 0..3 { v14.push(7); }`; `vec![]`
  likewise inside an if block. Without a push hint `let v = Vec::new();
  v.len()` still fails (`Vec<()>::with_cap`). Implementation: lazy expansion
  per statement in `check_block_inner` (189 -> 225) and `block_stmts`
  (177 -> 213): `expand_empty_vec_let` (103) scans the remaining stmts with
  `vec_hint_scan_stmts` (361, incl. while/for/loop/match/iflet/letelse/block),
  `vec_hint_scan_expr` (293) and `vec_hint_classify` (138: literals/suffixes,
  bool, String/format!, StructLit/EnumLit, calls, vars, clone/to_string,
  Cast/Binary/Unary/len) and rewrites the let into an annotated
  `vec_elem`/`vec_name` let that goes through the normal `check_let_vec`
  check. Because expansion runs when the statement is checked, previously
  defined variables (e.g. `s.clone()`, `n2`) are already in the env. Top
  unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,263 / `check_for_iter` 4,663.
  Boundaries: push hint inside closures/method bodies or with an unknown
  expression, annotation with `?`/`match`/`split_at`/`split_once` init, tuple
  if expressions, tuple target, custom elements other than String in tuple
  locals, `Option<Enum>` string matches, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.73 MB); guest
  **1170/1554 MiB** (reserve 494). Regression
  `unannotated_empty_vec_hint_rustc_parity` = 65535/65535/131070 (16 checks)
  + 3 trap parities + negative check.
- **String concatenation with `+` and `+=` on variables, fields and Vec elements (v2.872):**
  `let c0: String = a.clone() + "x"`, `a.clone() + &b`, `a.clone() + &b + "!"`,
  `a + &b + &c`, `format!(..) + &b`, nested `format!("[{}]", a.clone() + "-" + &b)`,
  comparisons `a.clone() + "x" == "abx"` and `"abcd" == a.clone() + &b`,
  unannotated `let c4 = format!("{}", a.clone()) + &b`, `s = s.clone() + &b`;
  `+=` with `"x"`/`&b` on a String variable, `p.name += "y"`/`&c` on a struct
  field, `v[1] += "z"`/`v[0] += "?"` on a Vec element, empty string
  `e += "q"`, assignments `p.name = p.name.clone() + &b` and
  `v[0] = a.clone() + &b`. Operands are evaluated left-to-right and once
  (`mk(1, &mut cc) + &mk(2, &mut cc)` -> `k1k2`, cc == 2;
  `z2 += &mk(4, &mut cc)` increments cc to 3). Implementation: new helper
  `str_binary_add_slots` (183) checks both sides with `is_str_operand`,
  obtains `str_slots` for left/right and calls `str_concat_slots` (169), which
  does `alloc(len1+len2)` plus two `MemCopy` and returns a new `(ptr, len)`.
  `str_slots` (8,021 -> 8,059) only got the binary-add dispatch (the initial
  inline expansion with 8,220 locals blew the browser stack in the big smoke
  and was extracted into the helpers). `is_str_operand` (768 -> 809)
  recognises String `Add` as a string operand; `is_int_format_arg`
  (132 -> 133) returns false for String `Add` so `format!` uses the
  `str_slots` path. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,263 /
  `check_for_iter` 4,663. Boundaries: annotation with `?`/`match`/`split_at`/
  `split_once` init, tuple if expressions, tuple target, custom elements other
  than String in tuple locals, empty `vec![]`/`Vec::new()`, `Option<Enum>`
  string matches, D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.72 MB); guest **1167/1551 MiB** (reserve 497).
  Regression `string_plus_concat_rustc_parity` = 524287/524287/1048574
  (19 checks) + 3 trap parities.
- **String operations and comparisons on field results of chains (v2.871):**
  `mks(n).0.len() as i32`, `mks(n).0.is_empty()`,
  `if mks(n).0 == format!("s{}", n)`, `mks(n).0 != String::from("sX")`,
  `mks(n).0 == "s0"`, `mks(n).0.starts_with("s")`, `.ends_with(..)`,
  `.contains(..)`, `mkp(n).name.len() as i32`,
  `mkp(n).name == format!("p{}", n)`, `mkp(n).name.starts_with("p")`, block
  tail `{ let z = mks(n); z.0 }.len()`, reversed comparison
  `format!("s{}", n) == mks(n).0`, ordering comparison
  `mks(n).0 <= format!(..) && mks(n).0 >= format!(..)`; `t.0.len()` and
  `mks(n).1` remain unchanged. Side effects stay single and ordered
  (`mks_c(n, &mut c).0.len()`/`==`/`starts_with` each increment the counter
  once: c == 1/2/3). Implementation: `is_str_operand` (765 -> 768) recognises
  `Expr::Block` via new helper `block_tail_is_str` (74);
  `is_str_operand_scoped` (146) resolves block-local let temps of the
  `.field`/`.0` desugar (FieldGet, Var, nested blocks), `str_field_of_expr`
  (34) determines the struct type from call returns (`@tret(...)`/struct via
  `fn_ret_name_at`) or Var structs, `struct_field_is_str` (65) checks the field
  name for custom String or `field_tys == Str`. Chain `len`/`is_empty` thus
  work via `str_slots(Block)` (real execution: single evaluation, order), as do
  `str_chain_m` (`starts_with`/`ends_with`/`contains`/`eq_ignore_ascii_case`/
  `byte_at`) and string comparisons in `infer_binary`. Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,263 / `check_for_iter` 4,663. Boundaries: annotation with
  `?`/`match`/`split_at`/`split_once` init, tuple if expressions, tuple target,
  custom elements other than String in tuple locals, empty `vec![]`/
  `Vec::new()`, `Option<Enum>` string matches, String field/index assignments,
  D4 host imports/lazy mount, unions/repr/inline asm. Browser `big ok`
  (Chrome 159, gz 3.72 MB); guest **1166/1550 MiB** (reserve 498). Regression
  `chain_field_string_ops_rustc_parity` = 8388607/8388607/16777214 (23 checks)
  + 3 trap parities.
- **Tuple-pattern type annotations `let (a, b): (i32, i32) = ...` (v2.870):**
  `let (a, b): (i32, i32) = mk(n);`, `let t = mk(n); let (a, b): (i32, i32) = t;`,
  `let (a, b): (i32, i32) = (n + 5, n + 6);`,
  `let (mut a3, b3): (i32, i32) = t3; a3 += 10;`,
  `let t4 = mks(n); let (s4, k4): (String, i32) = t4;`,
  `let (mut s5, k5): (String, i32) = t5; s5.push_str("!");`, mixed
  `(i32, i64)` annotation, wildcard `let (a7, _): (i32, i32) = t7;`,
  annotated tuple literal `(i32, i64)`, block tuple local, nested annotated
  destructuring, `t` reusable after destructuring. Checks: type match
  (`let (a, b): (i64, i64) = mk(n)` -> "let-tuple: annotation erwartet 'i64',
  aber wert hat typ 'i32'"), arity (`(i32, i32, i32)` -> "let-tuple:
  annotation hat 3 elemente, 2 angegeben"), non-tuple annotation (parser:
  "tuple-muster-annotation braucht tuple-typ '(T1, T2)'"). Implementation:
  `Stmt::LetTuple` carries `ty_ann: Option<String>` (marker `@tret(...)` from
  `parse_tuple_type_struct`); new parser helper `parse_tuple_let_ann` (38)
  parses the optional `: (T1, T2)` annotation; new typecheck helper
  `check_tuple_ann_types` (143) compares expected field types (incl. String
  custom fields) with actual types and checks arity; wired into
  `let_tuple_var_parts` (265 -> 286), `check_stmt1_lettuple` (313 -> 325) and
  `check_lettuple_call` (154 -> 162). `Parser::parse_stmt` 4,247 -> 4,263. Top
  unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `check_for_iter` 4,663. Boundaries: annotation
  with `?`/`match`/`split_at`/`split_once` init, `mks(n).0.len()`, tuple if
  expressions, tuple target, custom elements other than String in tuple
  locals, empty `vec![]`/`Vec::new()`, `Option<Enum>` string matches, String
  field/index assignments, D4 host imports/lazy mount, unions/repr/inline asm.
  Browser `big ok` (Chrome 159, gz 3.71 MB); guest **1165/1549 MiB** (reserve
  499). Regression `tuple_pattern_annotation_rustc_parity` =
  16383/16383/32766 (14 checks) + 3 trap parities + 2 negative checks.
- **Tuple-local destructuring `let (a, b) = t` (v2.869):**
  `let t = mk(n); let (a, b) = t;`, `let t = (n + 5, n + 6); let (a, b) = t;`,
  `let (a3, _) = t3;`, `let (mut a9, b9) = t9; a9 += 10;`, mixed `(i32, i64)`
  and `(i64, i64)` tuples, `(String, i32)` with `let (mut s12, k12) = t12;`
  `s12.push_str("!");`, multiple destructuring of the same `t`,
  `let (_, _) = t16;`, nested construction `let (c8, d8) = (a8 + 1, b8 + 2);`
  and `let t15 = (x14 + y14, y14 - x14); let (p15, q15) = t15;`, block tuple
  local `let u11 = { let z = mk(n); z }; let (a11, b11) = u11;`,
  `let (mut p13, q13) = (1, 2); p13 = p13 + n;`. Implementation: new helper
  `let_tuple_var_parts` (265) checks the env variable for `CompositeId::Struct`
  with marker `@tret(`/`@tup(` and copies fields by `foff`: scalar via
  `FieldGet` into a fresh slot, String as a 3-slot String local (ptr/len/cap 0,
  `str_three`) via `InitGroup`, `_` skips slots, duplicate check per name; hook
  in `check_stmt1_lettuple` (296 -> 313) in the Var branch after the VecPair
  path. No new `FnCx` fields (self-boxing threshold `PARAM_BOX_SLOTS = 320`
  stays safe). Top unchanged: `infer_chain` 13,969 / `infer_methodcall` 12,590 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 / `check_for_iter` 4,663.
  Boundaries: annotated tuple pattern `let (a, b): (i32, i32) = t` (parser),
  `mks(n).0.len()`, tuple if expressions, tuple target, custom elements other
  than String in tuple locals, empty `vec![]`/`Vec::new()`, `Option<Enum>`
  string matches, String field/index assignments, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.71 MB); guest
  **1164/1547 MiB** (reserve 501). Regression
  `tuple_local_destructure_rustc_parity` = 131071/131071/262142 (19 checks) +
  4 trap parities.
- **Tuple field .0/.1 on chain expressions and unannotated tuple lets from calls (v2.868):**
  `let t = mk(n); t.0 == n + 1 && t.1 == n + 2`, `let a = mk(n).0;`,
  `mk(n).0 + mk(n + 1).1`, `let u = (n * 2, n * 3).0;`, `let v = (n * 2, n * 3).1;`,
  `let q = { let z = mk(n); z.1 };`, `let r = { let z = mk(n); z }; r.0`,
  mixed `(i32, i64)` tuples (`mkl(n).1 as i32`), `(String, i32)` tuples
  (`mks(n).0`, `st.0 == format!(..)`, `st3.0.len()` on a variable), mutable
  tuple field assignment `tm.0 = n`. Implementation: parser
  `parse_unary_and_cast` (1,427 -> 1,440) accepts int fields (`.0`/`.1`) on
  non-var primaries and desugars them like `.field` to
  `Block { let tmp = <primary>; tmp.f0 }`; new typecheck helper
  `fn_ret_tuple_at` (68) detects tuple returns from `sigs.rets.len() >= 2`
  with metadata exclusions (async, `ret_name`, Vec/Option/String/Result,
  `&mut` slots); deliberately no new `FnCx` fields because FnCx sits just below
  `PARAM_BOX_SLOTS = 320` and two fields crossed the self-boxing threshold
  (67 MB module bloat). Hook in `check_let_unnannotated` (2,799 -> 2,913)
  synthesises `@tret(...)` `ty_name`, calls `ensure_tup_local_struct` and
  delegates to `check_let_tyname`. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 /
  `check_for_iter` 4,663. Boundaries: `let (a, b) = t;` tuple-local
  destructuring, `mks(n).0.len()`, tuple if expressions, tuple target, empty
  `vec![]`/`Vec::new()`, `Option<Enum>` string matches, String field/index
  assignments, D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.71 MB); guest **1163/1546 MiB** (reserve 502).
  Regression `tuple_field_chains_rustc_parity` = 16383/16383/32766 (14 checks)
  + 3 trap parities.
- **Unannotated vec! lets and Vec clone() aliases (v2.867):**
  `let v = vec![1, 2, 3];`, `let v = vec!["ab", "cd"];`, `let v = vec![1; 4];`,
  `let v = vec!["x"; 3];`, `let v = vec![1.5, 2.5];`,
  `let v = vec![true, false];`, `let v = vec![10i64, 20, 30];`,
  `let v = vec![1, 2i64, 3];` (explicit suffix wins), `let v = vec![-3, 4];`,
  `let v = vec![1 as i64, 2];`, `let v = vec![n + 1, n + 2];`,
  `let v = vec![format!("a{}", n), "b".to_string()];`, `let v = vec![n; 2];`,
  `let v = vec![n * 2, n * 3];`, `let u = v.clone();`
  (Vec<scalar>/Vec<String>/Vec<Struct>); `mut`/`push`/index read+write/
  `sort`/`join`/`for` iteration. Implementation: new helpers
  `vec_lit_explicit_ty` (41), `vec_lit_item_ty` (105: int/float/bool/String/
  Unary/Cast/Binary/Var/Call) and `vec_lit_items_ty` (59: explicit suffixes
  before default type); hook in `check_let_unnannotated` (2,696 -> 2,799)
  synthesises `check_let_vec` calls for VecLit/VecRepeat and Vec
  clone()/to_owned()/as_ref() aliases. Top unchanged: `infer_chain` 13,969 /
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 /
  `check_for_iter` 4,663. Boundaries: empty `vec![]`/`Vec::new()` without
  annotation, `vec![StructLit]`/nested `vec!`, `clone()` of `@vvec` markers,
  String field/index assignments unchanged, `Option<Enum>` string bodies with
  string-match bindings, tuple field `.0` on chains, tuple target, D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159,
  gz 3.71 MB); guest **1163/1546 MiB** (reserve 502). Regression
  `vec_lit_unannotated_rustc_parity` = 2097151/2097151/4194302 (21 checks) +
  3 trap parities.
- **String assignment s = <map_or/unwrap_or/String methods> and clone() chains (v2.866):**
  `s = os.unwrap_or(String::from("d"));`,
  `s = os.unwrap_or_else(|| String::from("e"));`,
  `s = os.map_or(String::from("d"), |x| format!("<{}>", x));`,
  `s = os.map_or_else(|| String::from("e"), |x| x);`,
  `s = op.map_or(String::from("f"), |p| format!("{}-{}", p.x, p.y));`,
  `s = op.map_or_else(..)`, `s = mkp(n).map_or(..)`, `s = mkp(n).map_or_else(..)`,
  `s = mks(n).map_or(..)`, `s = mks(n).map_or_else(..)`,
  `s = op.clone().clone().map_or(..)`, `s = t.trim().to_string()`,
  `s = t.trim_start().to_string()`, `s = t.trim_end().to_string()`,
  `s = t.to_uppercase()`, `s = t.to_lowercase()`, `s = t.replace("a", "x")`,
  `s = t.replacen(" ", "_", 1)`, eager/lazy default/closure counters; multiple
  reassignments in sequence. Implementation: new predicate helper
  `str_assign_uses_slots` (109) recognises String option adapters
  (map_or/map_or_else/unwrap_or/unwrap_or_else/unwrap/expect/unwrap_or_default
  on Option<String>/custom option sources), String methods
  (`trim*`/case/`replace*`/`repeat`/`join`/`with_extension`/`with_file_name`)
  and Option<String> variables; `check_stmt1_assign` (1,619 -> 1,620) skips
  the `call_store_from_call` shortcut on a match and reaches `str_slots`;
  `str_opt_chain_src` (403 -> 407) and `opt_str_chain_parts` (6,060 -> 6,113)
  treat `clone()`/`to_owned()` transparently. Top unchanged: `infer_chain`
  13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 / `check_for_iter` 4,663. Boundaries: String field/index
  assignments unchanged, `Option<Enum>` string bodies with string-match
  bindings, tuple field `.0` on chains, unannotated Vec let, tuple target, D4
  host imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome
  159, gz 3.71 MB); guest **1162/1544 MiB** (reserve 504). Regression
  `string_assign_adapters_rustc_parity` = 8388607/8388607/16777214 (23 checks)
  + 3 trap parities.
- **String-returning Option<Struct>/Option<String> map_or/map_or_else (v2.865):**
  `let s: String = op.map_or(String::from("d"), |p| format!("{}-{}", p.x, p.y));`,
  `op.map_or_else(|| String::from("e"), |p| format!("a{}", p.x * 2))`,
  `mkp(n).map_or(String::from("f"), |p| ...)`, `mkp(n).map_or_else(|| ..., |p| ...)`,
  `op.clone().map(|p| P { .. }).map_or(..)`, `op.clone().filter(..).map_or_else(..)`,
  `os.map_or(String::from("j"), |x| format!("<{}>", x))`,
  `os.clone().map_or_else(|| String::from("l"), |x| x)`, `mks(n).map_or(..)`,
  `mks(n).map_or_else(..)`, `os.filter(..).map_or(..)`. Semantics: `map_or`
  evaluates the default eagerly once (Some/None) and the closure only in the
  Some branch; `map_or_else` evaluates the default only in the None branch and
  the closure only in the Some branch; closure blocks with local variables and
  `if` expressions, default blocks with counters, `format!` arguments and `==`
  comparisons. Implementation: new helper `opt_str_map_or_slots` (962)
  classifies the receiver (Option<String> var/chain, custom option var,
  Option<String> call with 4-slot CallStore, call/chain adapters via
  `opt_ad_eval`), binds the payload (Str/Struct/Enum), infers default and
  closure separately via `str_slots` and builds a void If on the tag into
  result temps; new predicate helper `opt_str_map_or_src_ok` (33);
  `is_str_operand` 717 -> 765 (map_or/map_or_else recognition for comparisons);
  `check_let_str_fill` 3,189 -> 3,193 (MethodCall whitelist). Top unchanged:
  `infer_chain` 13,969 / `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 / `check_for_iter` 4,663. Boundaries: String assignment
  `s = <map_or>` (pre-existing Option<String> boundary), `Option<Enum>` string
  bodies with string-match bindings, tuple field `.0` on chains, unannotated
  Vec let, tuple target, D4 host imports/lazy mount, unions/repr/inline asm.
  Browser `big ok` (Chrome 159, gz 3.70 MB); guest **1162/1544 MiB** (reserve
  504). Regression `option_map_or_string_rustc_parity` = 65535/65535/131070
  (16 checks) + 3 trap parities.
- **Call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains (v2.864):**
  `mkp(n).map_or(10, |p| p.x + p.y)`, `mkp(n).map_or_else(|| 20, |p| p.x * 2)`,
  `mkp(n).map(|p| P { .. }).map_or(30, |p| p.x + p.y)`,
  `mkp(n).filter(|p| p.x > 1).map_or_else(|| 40, |p| p.y)`,
  `mkp(n).clone().map_or(50, |p| p.x * 3)`,
  `mke(n).map_or_else(|| 60, |e| match e { E::A(a) => a + 2, E::B => 7 })`,
  `mkp(n).and_then(|p| Some(P { .. })).map_or(90, |p| p.x + p.y)`, eager/lazy
  default counters (`c1`/`c2`). Implementation: new helper
  `opt_chain_map_or_extra` (139) materialises the receiver via `opt_ad_eval`
  into a temp option and delegates to `MethodCall` `map_or`/`map_or_else` on
  the temp variable; new helper `opt_map_or_chain_src_ok` (88) recognises
  call/chain/method-call option sources incl. `clone`/adapters; hook before
  `ptr_chain_extra` in `infer_chain` (13,949 -> 13,969). Unchanged:
  `infer_methodcall` 12,590 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 /
  `check_for_iter` 4,663. Boundaries: String results for custom `map_or`,
  tuple field `.0` on chains, unannotated Vec let, tuple target, D4 host
  imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz
  3.70 MB); guest **1159/1540 MiB** (reserve 508). Regression
  `option_call_map_or_rustc_parity` = 511/511/1022 (9 checks) + 3 trap
  parities.
- **Option<Struct>/Option<Enum> map_or/map_or_else (v2.863):**
  `op.map_or(10, |p| p.x + p.y)`, `op.map_or_else(|| 20, |p| p.x * 2)`,
  `oe.map_or(99, |e| match e { E::A(v) => v + 1, E::B => 7 })`, call results in
  variables, clone receivers (`op.clone().map_or(..)`), default blocks with
  counters (`{ c += 1; 10 }`), closure blocks with captures; scalar/bool
  results. Semantics: `map_or` evaluates the default eagerly and exactly once
  (Some and None); `map_or_else` evaluates the default only in the None branch
  and the closure only in the Some branch. Implementation: new helper
  `option_custom_map_or_make` (352) binds struct/enum payloads, infers
  default/closure separately and builds the tag If; new helper `opt_map_or_make`
  (528) holds the scalar code extracted from `infer_methodcall` plus custom
  dispatch, lowering `infer_methodcall` from 13,045 to 12,590. Unchanged:
  `infer_chain` 13,949 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 /
  `opt_chain_finish_map_or` 379 / `check_for_iter` 4,663. Boundaries:
  call-rooted chains (`mkp(n).map_or(..)`/`map_or_else(..)`), String results
  for custom `map_or`, tuple field `.0` on chains, unannotated Vec let, tuple
  target, D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.69 MB); guest **1158/1540 MiB** (reserve 508).
  Regression `option_custom_map_or_rustc_parity` = 511/511/1533 (9 checks) +
  3 trap parities.
- **Field access on chain expressions (v2.862):**
  `op.map(|p| P { x: p.x + 1, y: p.y * 2 }).unwrap_or(P { x: 0, y: 0 }).x`,
  `op.unwrap_or(P { x: 3 + n, y: 4 }).x + op.unwrap_or(P { x: 1, y: 2 + n }).y`,
  `mkp(n).map(..).unwrap_or(P { .. }).x`, `mk(n).x`,
  `mk(n).x * 2 + mk(n + 1).y`, `if mk(n).x > 5 { .. }`, `mk(n).x as i64` —
  also multiple times in one expression and with `Option<Struct>::clone`
  chains. Implementation: `parse_unary_and_cast` 1,308 -> 1,427 desugars
  postfix `.field` on arbitrary expressions to
  `Expr::Block { let \u{1}fcN = <primary>; \u{1}fcN.field }`; assignment
  targets followed by `=`/compound operator are excluded and passed to
  `parse_stmt` as before (`o.xs[0].a = n` stays `StoreIndexField`). Unchanged:
  `infer_chain` 13,949 / `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 / `parse_primary_ident` 3,161 / `check_for_iter` 4,663.
  Boundaries: tuple field `.0` on chains, unannotated Vec let, tuple target,
  `SystemTime::checked_duration_since` (not a rustc API), D4 host imports/lazy
  mount, unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.69 MB);
  guest **1157/1538 MiB** (reserve 510). Regression
  `chain_field_access_rustc_parity` = 251/251/502 (8 checks) + 3 trap parities.
- **Raw pointer methods on chain receivers (v2.861):**
  `v.as_ptr().is_null()`, `v.as_ptr().add(3).is_null()`, `p.add(1).is_null()`,
  `p.add(1).addr()`, `v.as_ptr().addr()`,
  `v.as_mut_ptr().wrapping_offset(1).addr()`, `v.as_ptr().read()` /
  `p.add(1).read()` / `read_unaligned` / `read_volatile`,
  `v.as_mut_ptr().write(x)` / `v.as_mut_ptr().add(1).write(x)` /
  `write_unaligned` / `write_volatile`, `p.add(2).offset_from(p)` /
  `p.add(2).offset_from(v.as_ptr())`, including dynamic `usize` offset
  (`add(idx)`). Implementation: new helper `ptr_chain_extra` (208) materialises
  the chain receiver into a temp slot, defines synthetic pointer markers and
  delegates to existing `ptr_method_extra`; new helper `ptr_expr_kind` (88)
  determines pointee type/name for variables, `as_ptr()`/`as_mut_ptr()` on
  `Vec<scalar>`/`VecNamed` and pointer arithmetic chains. The existing string
  chain block in `infer_chain` was extracted into `str_chain_method_extra`
  (221), lowering `infer_chain` from 14,114 to 13,949. Unchanged:
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 /
  `check_for_iter` 4,663 / `match_checked_duration_since` 739. Boundaries:
  `SystemTime::checked_duration_since` is not a rustc API, field access on
  chains (`...unwrap_or(P { .. }).x`), unannotated Vec let, tuple target, D4
  host imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome
  159, gz 3.69 MB); guest **1157/1538 MiB** (reserve 510). Regression
  `ptr_chain_methods_rustc_parity` = 65519/65519/131038 (16 checks) + 3 trap
  parities.
- **Instant::checked_duration_since match guards and Option<Duration> lets
  (v2.860):**
  `match t.checked_duration_since(z)` with `Some(d) if d.as_secs() == 10 => ...`,
  several `Some`/`None` arms in order, guards on bound/outer variables and
  side-effect helpers (`chk(&mut k, ..)`), `None if ...` guards, `_` fallback,
  value and statement arms, annotated
  `let d: Option<Duration> = t.checked_duration_since(z);` and unannotated
  lets. Implementation: new helper `match_checked_duration_since` (739)
  converts `Some`/`None` patterns into the existing `duration_since_arm_chain`
  chain (tag `rv >= av`, diff `rv - av`); new helper
  `checked_duration_since_let_init` (305) fills annotated `Option<Duration>`
  lets; dispatch in `infer_matchcall` 2,599 -> 2,644 (MethodCall + Chain) and
  hook in `check_let_opt` 3,217 -> 3,223. `match_duration_since` 594 unchanged;
  top `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter` 4,663. Boundaries:
  `SystemTime::checked_duration_since` is not a rustc API, field access on
  chains (`...unwrap_or(P { .. }).x`), unannotated Vec let, tuple target, D4
  host imports/lazy mount, unions/repr/inline asm. Browser `big ok` (Chrome
  159, gz 3.69 MB); guest **1156/1536 MiB** (reserve 512). Regression
  `instant_checked_duration_since_match_guards_rustc_parity` =
  8358673/8360721/25082163 (12 checks) + 3 trap parities.
- **matches! guards on SystemTime::duration_since/elapsed (v2.859):**
  `matches!(t.duration_since(zero), Ok(d) if d.as_secs() == 10)`,
  `matches!(earlier.duration_since(zero), Err(e) if e.duration().as_secs() == 4)`,
  `Ok(_)`/`Err(_)` without guards, combined `&&` guards, guards with
  side-effect helpers (`bump(&mut k, ..)`),
  `matches!(now.elapsed(), Ok(d) if d.as_secs() >= 0)`; as bool let / if
  condition and under `!matches!(...)`. Implementation: `parse_matches_macro`
  1,709 -> 1,981 recognises `Ok(...)`/`Err(...)` with optional `if` guard and
  builds `Expr::MatchCall` with `MatchPat::ResOk`/`ResErr` plus bool wild
  fallback; typecheck runs through unchanged `match_duration_since` 594. Top
  `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 unchanged; `check_for_iter` 4,663. Boundaries: field access
  on chains (`...unwrap_or(P { .. }).x`), `checked_duration_since` on
  SystemTime, unannotated Vec let, tuple target, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.68 MB); guest
  **1154/1534 MiB** (reserve 514). Regression
  `duration_since_matches_guards_rustc_parity` = 15231/15743/31486 (16 checks)
  + 3 trap parities.
- **Match guards on SystemTime::duration_since/elapsed (v2.858):**
  `match t.duration_since(u)` with `Ok(d) if d.as_secs() == 10 => ...`, several
  `Ok(d) if ...` arms in order, `Ok(_)` fallback, `Err(e) if ...` arms and
  `Err(_)`/`_` fallbacks; value and statement arms, guards on bound/outer
  variables and side-effect helpers (guard pending statements run only on the
  matching Ok/Err path), `now.elapsed()` guards, panic traps in guards/bodies.
  Implementation: `match_duration_since` 1,179 -> 594, new
  `duration_since_arm_chain` (361: Ok/Err binding incl. `stime_err`, bool guard
  check, pending isolation, nested If chain with type/value checks) and
  `duration_since_unit_chain_stmts` (153: statement chains into Void-If
  statements); `iflet_duration_since` 404 unchanged. Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,663. Boundaries: `matches!` guards on
  duration_since (parser), `checked_duration_since` on SystemTime,
  unannotated Vec let, tuple target, D4 host imports/lazy mount,
  unions/repr/inline asm. Browser `big ok` (Chrome 159, gz 3.68 MB); guest
  **1154/1533 MiB** (reserve 515). Regression
  `duration_since_match_guards_rustc_parity` = 1058161697/1058161697/
  -1120482205 (12 checks) + 3 trap parities.
- **Custom Option<Struct>/<Enum> adapter chains and clone() receivers
  (v2.857):**
  `o.map(|p| P { x: p.x + 1, y: p.y }).map(|z| z.x + z.y).unwrap_or(0)`,
  `o.map(..).filter(..).map(..)`, `o.and_then(|p| Some(P { .. })).map(|z| z.x)`,
  `o.map(..).and_then(|z| Some(P { .. })).map(|w| w.x)`; also `Option<E>` with
  payload/unit variants and `match` in adapters; annotated
  `let q: Option<P> = o.map(..).filter(..)`; `o.clone()`/`to_owned()` as adapter
  receiver (`o.clone().map/filter/and_then(..).map(..)`,
  `let q: Option<P> = o.clone().map(..)`). Implementation: new helper
  `opt_ad_is_custom_root` (76), `opt_ad_terminal_chain` 221 unchanged accepts
  custom-rooted chains besides call roots, `opt_ad_eval` 515 -> 530 treats
  `clone`/`to_owned` transparently, `check_let_opt` interception adds
  `is_named && opt_ad_is_custom_root`. Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,663. Boundaries: field access on chains such as
  `...unwrap_or(P { .. }).x`, unannotated Vec let, tuple target, duration_since
  guards, D4 host imports/lazy mount, unions/repr/inline asm. Browser
  `big ok` (Chrome 159, gz 3.68 MB); guest **1153/1532 MiB** (reserve 516).
  Regression `option_custom_chained_adapters_rustc_parity` = 8191/8191/16382
  (13 checks) + 3 trap parities.
- **Raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq
  (v2.856):**
  `p.addr()`/`p.expose_provenance()` on `*const`/`*mut` variables return the
  i32 address; `std::ptr::eq`/`ptr::eq`/`core::ptr::eq` and
  `std::ptr::addr_eq`/`ptr::addr_eq`/`core::ptr::addr_eq` compare pointer
  variables, pointer copies, `ptr::null::<T>()` arguments and `as_ptr()`
  results; `p == q`/`!=` and casts stay; non-pointer args error.
  Implementation: `ptr_method_extra` 341 -> 360, new `ptr_eq_extra` (151),
  `is_ptr_like_expr` 77 -> 91 (`ptr::null`/`null_mut` calls). Top `infer_chain`
  14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 unchanged; `check_for_iter` 4,663. Boundaries: repeated
  `&x` borrows still create separate address cells; unions/`repr`/`#[link]`/
  C variadics, inline asm, unannotated Vec let, tuple target, custom-payload
  option adapters, duration_since guards. Browser `big ok` (Chrome 159, gz
  3.67 MB); guest **1153/1532 MiB** (reserve 516). Regression
  `ptr_addr_and_eq_rustc_parity` = 2047 (11 checks) + 2 trap parities.
- **for loops over filter+rev+enumerate/step_by (v2.855):**
  `for (i, x) in v.iter().filter(|y| **y > 0).rev().enumerate()` (descending
  filter order, indices 0.. in traversal order), `rev().filter(..).enumerate()`,
  `filter(..).rev().skip(1).enumerate().take(2)`, `filter(..).rev().enumerate().take(2)`,
  `rev().filter(..).enumerate().skip(1)`, `filter(even).rev().step_by(2)` = 62,
  `rev().filter(>2).step_by(2)` = 64. Implementation: `check_for_iter`
  4,658 -> 4,663 replaces the general `rev && (enumerate || has_step)` error
  with a position scan in `peel_seq` (reject only `enumerate`/`step_by` inside
  `rev`), runtime stages unchanged + descending loop head; compile_fail
  `for_filter_enumerate_rev_lehnt_ab` replaces the old boundary (157
  unchanged). Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged. Boundaries:
  unannotated Vec let, tuple target, custom-payload option adapters,
  duration_since guards. Browser `big ok` (Chrome 159, gz 3.67 MB); guest
  **1152/1531 MiB** (reserve 517). Regression
  `for_filter_rev_enumerate_step_rustc_parity` = 127 (7 checks) + 2 trap
  parities.
- **Inline/unannotated Option<Struct>::and_then with conditional bodies
  (v2.854):**
  `let r = o.and_then(|p| if p.x > 2 { Some(P { x: p.x + 3, y: p.y }) } else { None });`,
  block body with pre-statement/counter, nested `match` body,
  `if let Some(q) = o.and_then(..)` inline, `None` receiver lazy. Implementation:
  new helper `opt_and_then_cond_make` (47; allocates `__opt_<sfx>` slots and
  calls `opt_and_then_cond_body` 270 unchanged), `option_custom_closure_make`
  1,475 -> 1,484 detects `If`/`MatchE`/`Block` in the `and_then` branch before
  the literal path, unbinds the closure param and delegates. Top `infer_chain`
  14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 unchanged; `check_for_iter` 4,658. Boundaries: rev with
  filter and enumerate/step_by, unannotated Vec let, tuple target,
  custom-payload option adapters, duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.67 MB); guest **1152/1531 MiB** (reserve 517).
  Regression `option_and_then_cond_bodies_rustc_parity` = 255 (8 checks) + 2
  trap parities.
- **for loops over filter+rev+take/skip bounds (v2.853):**
  `for x in v.iter().filter(|y| **y > 0).rev().take(2)` (descending iteration,
  reverse filter, take counter + loop-top break), `filter(..).rev().take(3)`,
  `filter(..).rev().skip(2)`, `filter(..).rev().skip(1).take(2)`,
  `rev().filter(..).take(2)`, `filter(..).rev().take(0)`. Implementation:
  `check_for_iter` 4,658 unchanged (general `use_rt && rev` error removed, only
  `rev`+`filter`+`enumerate`/`step_by` rejected), runtime stages
  `for_runtime_stages_build` 58/`for_runtime_wrap` 302/
  `for_runtime_take_checks` 72 unchanged + descending loop head; compile_fail
  `for_filter_rev_enumerate_lehnt_ab` replaces the old filter+rev+take
  boundary (157 unchanged). Top `infer_chain` 14,114 / `infer_methodcall`
  13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged. Boundaries:
  rev+filter+enumerate/step_by, inline `o.and_then(|p| if ..)` on
  Option<Struct>, unannotated Vec let, tuple target, custom-payload option
  adapters, duration_since guards. Browser `big ok` (Chrome 159, gz 3.67 MB);
  guest **1152/1531 MiB** (reserve 517). Regression
  `for_filter_rev_bounds_rustc_parity` = 63 (6 checks) + 2 trap parities.
- **Option<E>::map with match over payload enum literals + enum value
  matches (v2.852):**
  `let y: E = match e { E::A(v) => E::A(v + 1), E::B => E::B };`,
  `o.map(|e| match e { E::A(v) => E::A(v + 1), E::B => E::B })` for
  `Some(E::A(n))`/`Some(E::B)`/`None` (lazy), unannotated, nested `if` arms
  and wildcard `_ => E::B`. Implementation: new helper `enum_match_assign`
  (697; arm binds scalar/string/custom like `option_match_assign`, pre
  assignments, `env_restore`/`unbind`, tag `If` chain backwards, wild as else,
  arm values via `enum_if_assign`/`enum_assign`), `enum_if_assign` 343 -> 350
  (`MatchE` dispatch), `check_let_tyname` enum branch accepts `MatchE` init,
  `option_custom_closure_make` 1,237 -> 1,475 (`MatchE` body: enum target from
  arm literals, temp enum slots + `enum_match_assign` pending, field gets to
  `opt_custom_lit_some_res`, `opt_closure_env_done`). Top `infer_chain`
  14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 /
  `parse_stmt` 4,247 unchanged; `check_for_iter` 4,658. Boundaries: for
  filter+rev+bounds, inline `o.and_then(|p| if ..)` on Option<Struct>,
  unannotated Vec let, tuple target, custom-payload option adapters,
  duration_since guards. Browser `big ok` (Chrome 159, gz 3.67 MB); guest
  **1152/1531 MiB** (reserve 517). Regression
  `option_enum_match_literals_rustc_parity` run(0)=14/run(5)=31 + 2 trap
  parities.
- **Inline if-let on var-rooted Option map/filter->map chains (v2.851):**
  `if let Some(q) = o.map(|p| P { x: p.x + 1, y: p.y })`, block body with
  counter `o.map(|p| { cnt += 1; P { .. } })`, inline
  `o.filter(|p| p.x > 2).map(|p| { let k = 2; P { x: p.x + k, y: p.y + k } })`,
  `Option<E>` `oe.map(|_| E::A(7))` with match, `None` receiver lazy (closure
  not executed). Implementation: `opt_ad_has_adapter` 36 -> 41 accepts
  `Expr::MethodCall` adapters, new `opt_ad_root_var` (46), `iflet_opt_adapter`
  228 -> 236 var-rooted only for custom payloads (`opt_custom_opt_suffix`),
  `opt_ad_eval` method-call adapter conversion. Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,658. Boundaries: inline
  `o.and_then(|p| if ..)`, `Option<E>` match enum payload literal, for
  filter+rev+bounds, unannotated Vec let, tuple target, custom-payload option
  adapters, duration_since guards. Browser `big ok` (Chrome 159, gz 3.67 MB);
  guest **1150/1528 MiB** (reserve 520). Regression
  `option_inline_iflet_map_rustc_parity` = 31 (5 checks) + 2 trap parities.
- **Option<String>::zip with clone/some-literal arguments (v2.850):**
  `let r: Option<(String, String)> = a.zip(b);` and
  `a.clone().zip(b)` annotated/unannotated, `a.clone().zip(d.clone())`,
  `a.clone().zip(Some(String::from("zz")))`/string literal arguments, `None`
  receiver/variable, `if let Some((x, y)) = r` with content/lengths/None paths.
  Implementation: `option_zip_make` 800 -> 863 (String branch `b_elem=Ty::Str`/
  `pname=""`, `rpayload`/`bpayload` 2 slots ptr/len, marker
  `@tup(String,String)` 5 slots, `bsfx` var clone/string operand, `barg` clone
  via `bv_name`), `check_let_opt` 3,109 -> 3,217 and `try_let_option`
  492 -> 551 chain clone `zip` normalization, `check_let_unnannotated` chain
  `zip` hook. Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter`
  4,658. Boundaries: inline `if let Some((x, y)) = a.clone().zip(b)`,
  `Option<E>` match enum payload literal, for filter+rev+bounds, unannotated
  Vec let, tuple target, custom-payload option adapters, duration_since
  guards. Browser `big ok` (Chrome 159, gz 3.67 MB); guest **1150/1528 MiB**
  (reserve 520). Regression `option_string_zip_rustc_parity` = 255 (8 checks)
  + 2 trap parities.
- **Option<Struct>/<Enum> block-body closures, chain unwrap lets and
  is_some_and/is_none_or (v2.849):**
  `o.map(|p| { cnt += 1; P { x: p.x + cnt, y: p.y } })`, `let y = p.y + 1; P { x: p.x + y, y }`,
  `and_then(|p| { cnt += 1; Some(P { .. }) })`,
  `filter(..).map(|p| { let k = 1; P { .. } })` (2-field P),
  `Option<String>::map` block (`let t = format!(..); t`), `Option<Q>`
  String-field block, `Option<E>` block enum literal; struct/enum lets with
  call/var/clone chain receivers (`let p: P = mkp(1).filter(..).unwrap_or(P { .. })`,
  `mkp(2).unwrap()`, `mkp(0).unwrap_or(P { .. })`,
  `o.filter(..).unwrap_or(P { .. })`,
  `o.clone().filter(..).unwrap_or(P { .. })`, `mke(2).filter(|_| true).unwrap_or(E::B)`,
  `mke(0).unwrap_or(E::B)`, `mke(4).unwrap()`), unannotated via literal default
  (`let p = o.unwrap_or(P { .. })`, `let e = mke(0).unwrap_or(E::B)`);
  `is_some_and`/`is_none_or` on `Option<P>`/`Option<Q>`/`Option<E>` match/
  `Option<U>` matches!, clone chains on `Option<P>`/`Option<E>`/`Option<String>`/
  `Option<i32>`/`Option<Q>` and call chains `mk(n).is_some_and/is_none_or`/
  `filter(..).is_some_and` (lazy). Implementation: `opt_closure_tail_block`
  (122) + `opt_closure_env_done` + `expr_clone_of`, `opt_ad_src_ok`,
  `opt_chain_term_prep` (244), `try_let_opt_lit_default` (198),
  `opt_custom_pred_slots` (271), `closure_tail_ast`; `is_option_chain_terminal`
  extended; `opt_ad_terminal_chain` 216 -> 221, `opt_pred_slots` 499 -> 538,
  `check_let_opt` 3,090 -> 3,109, `option_custom_closure_make` 1,211 -> 1,237.
  Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter`
  4,658. Boundaries: inline `if let Some(q)` on var map/filter-map struct
  literal, `Option<E>` match enum payload literal, `Option<String>::zip`, for
  filter+rev+bounds, unannotated Vec let, tuple target, custom-payload option
  adapters, duration_since guards. Browser `big ok` (Chrome 159, gz 3.66 MB);
  guest **1149/1527 MiB** (reserve 521). Regression
  `option_block_chains_predicates_rustc_parity` = 67108863 (26 checks) + 2
  trap parities.
- **Option<Struct>/<Enum> map/and_then literals + clone() terminal chains
  (v2.848):**
  `o.map(|p| P { x: p.x+1, y: 9 })` annotated/unannotated for `Option<P>`/
  `Option<Q>` (String field `format!`), `and_then Some(P{..})` incl. `None`,
  `filter(..).map(|p| P{..})` with full field slots (2-field P), `Option<E>`
  with unit/payload enum literals (`map`/`and_then`), None paths;
  `o.clone().is_some()/.is_none()/.unwrap_or(d)` on `Option<P>`/
  `Option<String>`/`Option<E>`/`Option<i32>` (original stays usable).
  Implementation: `opt_custom_lit_some_res` (156; `composite_values`/
  `enum_return_values` -> `Option<__opt_name>` slots, pending in then
  branch, zeros else), `option_custom_closure_make` 1,089 -> 1,211
  (StructLit/EnumLit in map/and_then), `check_let_opt` 2,945 -> 3,090
  (var filter->map literal, all target slots), `opt_ad_terminal_chain`
  135 -> 216 (clone terminal via original var). Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,658. Boundaries: block-body struct literal,
  struct let call chain, clone is_some_and, enum match payload literals,
  `Option<String>::zip`, for filter+rev+bounds, unannotated Vec let, tuple
  target, custom-payload option adapters, duration_since guards. Browser
  `big ok` (Chrome 159, gz 3.66 MB); guest **1146/1523 MiB** (reserve 525).
  Regression `option_literal_adapters_rustc_parity` = 2097151 + 2 trap
  parities.
- **Option-returning call adapters: map/filter/unwrap/comparison (v2.847):**
  `mk(...).map/filter` directly on functions returning
  `Option<Struct>/<Enum>` (also chained `filter->map`), annotated/unannotated
  let (`Option<i32>/Option<P>/Option<String>/Option<Q>/Option<E>`), if-let
  Some with then/else, terminal chains
  unwrap/expect/unwrap_or/unwrap_or_else/is_some/is_none, comparisons
  `== Some/None` with adapter left or right, `Option<P>` map with String
  (`format!`), `Option<Q>` String-field filter+map, `Option<E>` enum-match
  map, laziness (None: map/filter not run, counter 0; filter-false predicate
  once; Some map once). Implementation: `opt_ad_eval` (412; CallStore +
  temp var `\u{1}opta<base>`, adapters via
  `option_or_and_xor_make`/`option_closure_make`, pending isolation),
  `opt_ad_terminal_chain` (135) called from `checked_duration_since_chain`
  722 -> 726 (keeps `infer_chain` 14,114), `check_let_opt` 2,858 -> 2,945,
  `try_let_option` 425 -> 492, `iflet_opt_adapter` (228; in `check_stmt`
  888 -> 896), `infer_binary` 3,194 -> 3,462, `check_let_unnannotated`
  2,660 -> 2,666. Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter`
  4,658. Boundaries: `let p: P = mk(...).filter(..).unwrap_or(P{..})`,
  `and_then` if body on custom, `o.clone().is_some()`, `Option<P>`
  map/and_then struct literal, `Option<String>::zip`,
  `split_once.map.filter` on scalar, `unwrap()` on `Option<(&str,&str)>`
  with tuple let, for filter+rev+bounds, unannotated Vec let, tuple target,
  custom-payload option adapters, duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.65 MB); guest **1144/1520 MiB** (reserve 528).
  Regression `option_call_adapter_rustc_parity` = 8388607 + 2 trap parities.
- **Option<T>::clone and Option<Struct>/<Enum>::zip (v2.846):**
  `Option<P>`/`Option<Q>` (String field, non-Copy original stays usable)/
  `Option<String>`/`Option<E>`/`Option<i32>` clone annotated/unannotated/
  call argument `f(o.clone())`/`None` clone; `Option<P>/Option<Q>/Option<E>`
  zip as annotated/unannotated let with option variable/`Some(P{..})`/`None`/
  `None` receiver, `if let Some((p,q))` with field/String/enum payloads,
  marker `@tup(enum:P,...)`. Implementation: `check_let_opt` 2,776 -> 2,858
  (MethodCall clone like Chain clone), `try_let_option` 364 -> 425 (slot
  copy unannotated), `infer_call` 9,433 -> 9,451 (arg `var.clone()` via
  `opt_arg_from_var`), `option_zip_make` 422 -> 800 (custom branch: b suffix
  from variable/`Some(StructLit/EnumLit/Var)`, `option_field_values`/
  `option_slot_types`, marker `@tup(enum:..,enum:..)`, temp slots b option +
  result, `tx_ifelse_void` copies receiver payload + b payload/zero). Top
  `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter` 4,658. Boundaries:
  `o.clone().is_some()`, `mk(...).map/filter/unwrap_or` directly on an
  option-returning call, `Option<P>` map/and_then struct literal,
  `if let Some((x,y)) = a.zip(b)` inline, `Option<String>::zip`,
  `split_once.map.filter` on scalar, `unwrap()` on `Option<(&str,&str)>`
  with tuple let, for filter+rev+bounds, unannotated Vec let, tuple target,
  custom-payload option adapters, duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.64 MB); guest **1141/1515 MiB** (reserve 533).
  Regression `opt_clone_zip_rustc_parity` = 2047/1023 + 2 trap parities.
- **Option<Struct> parameters: free functions, methods, mut params, call
  arguments (v2.845):**
  `Option<P>`/`Option<Q>` (String field)/`Option<E>`/`Option<U>` as free
  function and method (`&self`) parameters, multiple option parameters,
  `mut o: Option<P>`, call arguments `Some(P{..})`/`None`/option
  variable/field `h.o`/call `mk(5)`/pass-through `passp(op)`; inside body
  if-let/match/adapters `is_some`/`map`/`unwrap_or`/`or_else`; variable
  argument fix for `Option<E>`/`Option<P>` (`ensure_opt_named` + exact
  `enum_slots_idx` instead of extra tag). Signature builder recognizes
  struct options (`struct_pos_in`/`struct_slots_at`, `[I32]+struct_slots`),
  `arg_kind_slots` 73 -> 116, `sig_arg_width` 38 -> 41, `check_inner`
  6,031 -> 6,050; `check_fn` (763)/`opt_arg_from_var` (80) unchanged. Top
  `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter` 4,658. Boundaries:
  `o.clone()` on `Option<P>`, `mk(...).map(|p|...)` on an option-returning
  call, `Option<P>` map struct literal, `Option<P>::zip`,
  `split_once.map.filter` on scalar, `unwrap()` on `Option<(&str,&str)>`
  with tuple let, for filter+rev+bounds, unannotated Vec let, tuple target,
  step_by+skip/take, custom-payload option adapters, duration_since guards.
  Browser `big ok` (Chrome 159, gz 3.64 MB); guest **1139/1513 MiB**
  (reserve 535). Regression `opt_struct_param_rustc_parity` = 524287 + 2
  trap parities.
- **Option<Struct>/Option<Enum> logical adapters: or, or_else, and, xor
  (v2.844):**
  or (variable/literal/call argument, Some wins, None takes argument
  eagerly), and (self Some -> argument else None), xor (exactly one Some ->
  payload else None), or_else zero-param closure (Some(P{..})/None/option
  variable/block+capture+if; lazy on Some incl. panic/counter 0, panic on
  None traps); `Option<P>`, `Option<Q>` with String field, `Option<E>` with
  payload, `Option<ES>` String payload, `Option<U>` unit enum; annotated and
  unannotated lets; inline `or_else().is_some()`. Implementation:
  `option_custom_and_or_xor_make` (349; `option_field_values` eager, temp
  slots, `tx_ifelse_void` copies, xor nested tag Ifs), `or_else` in
  `option_custom_closure_make` 902 -> 1,089 (`saved_outer` pending
  isolation, default only in else branch), `option_and_or_make`
  408 -> 415, `option_xor_make` 472 -> 473, `check_let_opt` 2,776
  unchanged, `try_let_option` unannotated. Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,658. Boundaries: inline
  `de.and(oe).is_none()`/or_else in if-let needs a local intermediate,
  Option<P>/Option<Enum> parameter/return, split_once.map.filter on scalar,
  unwrap on Option<tuple> with let-tuple, for filter+rev+bounds, unannotated
  Vec let, tuple target, step_by+skip/take, custom-payload option adapters,
  duration_since guards. Browser `big ok` (Chrome 159, gz 3.64 MB); guest
  **1139/1513 MiB** (reserve 535). Regression
  `opt_struct_logic_rustc_parity` = 134217727 + 2 trap parities.
- **split_once/rsplit_once with map/filter chains (v2.843):**
  map as `Option<scalar>`/`Option<String>` let annotated/unannotated
  (Bool/i64, `format!`, field receiver `bs.s`, wildcards `|(k,_)|`/`|(_,v)|`/
  `|_|`, rsplit_once), inline `.unwrap()`/`.expect`/`.unwrap_or`/comparison
  `== Some/None`/`.is_some()`/`.is_none()`/if-let; filter as
  `Option<(&str,&str)>` let annotated/unannotated (if-let, inline
  is_some/is_none, None on missing separator); filter->map annotated, inline
  and rsplit_once.filter.map; laziness (map/filter closure not called on
  None, counter 0, panic unreached; filter-false predicate once, map not;
  expect on None traps). Implementation: `split_once_closure_parts` (102),
  `split_once_map_temp` (598; 5-slot temp, map body in then branch, 2-slot
  scalar/3-slot String option, pending isolation), `split_once_filter_emit`
  (323; predicate only in tag==1 branch, keep/zeros in 5 destination slots),
  `try_let_split_once_map_opt` (309; unannotated locals scalar/String/
  tuple-filter), `opt_method_temp` 1,774 -> 1,779, `split_once_opt_chain`
  352 -> 472, `check_let_opt` 2,618 -> 2,776, `check_let_unnannotated`
  2,654 -> 2,660. Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter`
  4,658; `for_map_stage_prep` 346. Boundaries: Option<P>/Option<Enum>
  parameter/return, map->filter on scalar, unwrap on Option<tuple> with
  let-tuple destructuring, for filter+rev+bounds, unannotated Vec let,
  tuple target, step_by+skip/take, custom-payload option adapters,
  duration_since guards. Browser `big ok` (Chrome 159, gz 3.63 MB); guest
  **1138/1512 MiB** (reserve 536). Regression
  `split_once_map_filter_rustc_parity` = 1073741823 + 2 trap parities.
- **For pipeline map/filter over Vec<Named> (struct/enum elements) (v2.842):**
  map/filter closures bind the element param as struct/enum
  (`env_define_multi`, `CompositeId::Struct`/`Enum`), filter keeps the named
  element (body reads fields), map yields scalar (following
  filter/map/enumerate/skip/take on it): `filter->map`, `map->filter`,
  `map->map`; field vec sources, enum vec with `match` in map/filter
  (`E::A(v)=>*v`, filter `*v > 3`), String-field struct (`p.name.len()`);
  combos with take/skip/enumerate/rev (`filter.take(2)`,
  `filter.map.take(2)`, `filter.enumerate()`, `filter.enumerate().take(2)`,
  `map.enumerate().skip(1)`, `filter.rev()`, `skip(1).map(..).take(2)`,
  `take(3).filter(..)`), laziness (map closure counter 2 on take(2)).
  Implementation: `for_map_stage_prep` 303 -> 346 (named slots via `LoadAt`/
  `named_elem_slots`/`named_offs_ok`/stride, `cur_named` state, closure
  param multi via `composite_of_named_id`, map clears/filter keeps named,
  final `bname` multi). Top `infer_chain` 14,114 / `infer_methodcall`
  13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged;
  `check_for_iter` 4,658. Boundaries: filter+rev+bounds, Option<P>/
  Option<Enum> parameter/return, split_once().map/filter, unannotated Vec
  let, tuple target, step_by+skip/take, custom-payload option adapters,
  duration_since guards. Browser `big ok` (Chrome 159, gz 3.62 MB); guest
  **1134/1505 MiB** (reserve 543). Regression
  `for_iter_named_pipeline_rustc_parity` = 2097151 + 2 trap parities.
- **Option<Struct>/Option<Enum> rest: unwrap_or_else, Option<Enum>::unwrap_or/
  unwrap_or_default, and_then with if/match/block (v2.841):**
  `Option<Struct>::unwrap_or_else` zero-param lazy closure (expression/var/
  helper call/block with locals+side effects+panic; `Some` leaves closure
  unreached), `Option<Enum>::unwrap_or` (var/literal/String-payload enum),
  `unwrap_or_default` (`#[derive(Default)]`+`#[default]`, else German
  diagnostic), `unwrap_or_else` lazy (expr/var/block); `and_then`
  if/match/block bodies (also `Option<String>`, enum match, int match, block
  with `let`, panic laziness on None, counters). Implementation:
  `opt_closure_body_prep` (200), `opt_unwrap_else_struct_vals` (217),
  `opt_unwrap_else_enum_vals` (217) with temp option + `tx_ifelse_void`
  (default pending only in else branch), `opt_enum_unwrap_vals` 132 -> 300,
  `opt_struct_unwrap_vals` 207 -> 265, `opt_and_then_cond_body` (270; param
  bind + `option_if_assign` in then branch + `zero_texpr` in else branch),
  `check_let_opt` 2,602 -> 2,618. Top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged; `check_for_iter` 4,658. Boundaries: Option<P>/Option<Enum>
  parameter/return, split_once().map/filter, for filter+rev+bounds,
  unannotated Vec let, tuple target, for map/filter on Vec<Named>,
  custom-payload option adapters, duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.62 MB); guest **1134/1505 MiB** (reserve 543).
  Regression `opt_struct_adapters3_rustc_parity` = 511/8191/32767 + 2 trap
  parities.
- **Option<Struct> adapter rest: inline filter().map(), and_then String/None,
  Option<Enum>::unwrap/expect (v2.840):**
  inline `filter().map()` chains in one expression (`unwrap`/`unwrap_or`/
  comparison `== Some/None`/`is_some`/`is_none`, also `Option<Enum>` with
  match in filter/map; map closure not run on filter-false, filter
  closure/panic not run on None), `option_filter_then_map` (78) keeps filter
  pre-statements before the filter If and map post-statements after it
  (otherwise filter If would move into map then-branch); wired at three
  sites `option_scalar_parts` 989 -> 1,050, `opt_method_temp` 1,716 -> 1,774,
  `infer_opt_map_terminal` 119 -> 234; `and_then(|p| Some(String))` with
  `format!`/clone and String-None (`option_custom_closure_make` 715 -> 902),
  `and_then(|_| None)`/`|p| None` in annotated let (zero assigns in
  `check_let_opt` 2,524 -> 2,602), `Option<Enum>::unwrap`/`expect` in let
  init (`opt_enum_unwrap_vals` 132 in `check_let_tyname` 2,020 -> 2,047,
  None traps per slot). Top `infer_chain` 14,114 / `infer_methodcall`
  13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged;
  `check_for_iter` 4,658. Boundaries: `and_then` block body and match body
  stay rejected (only `Some(expr)`), `unwrap_or_else`/struct-literal
  argument, `Option<P>` parameter/return, `Option<Enum>::unwrap_or_default`,
  `split_once().map/filter`, for filter+rev+bounds, unannotated Vec let,
  tuple target, match bodies in option adapters, custom-payload option
  adapters, duration_since guards. Browser `big ok` (Chrome 159, gz
  3.61 MB); guest **1131/1502 MiB** (reserve 546). Regression
  `opt_struct_adapters2_rustc_parity` = 4095/127 + 2 trap parities.
- **Option<Struct>/Option<Enum> adapters: unwrap/expect/unwrap_or/
  unwrap_or_default, map, filter, and_then (v2.839):**
  unwrap family in let init (`opt_struct_unwrap_vals` 207; None traps per
  If-Unreachable, `unwrap_or` default variable, `unwrap_or_default` centered
  fields, String fields preserved); `map` (scalar i32/i64/bool/f64/String,
  field methods, `format!`/`clone`, `match` on Option<Enum>, unannotated let,
  inline unwrap, comparison `== Some/None`); `filter` (Option<P>/Option<Enum>
  keeps payload incl. String fields, unannotated let, inline
  `is_some()`/`is_none()`, local intermediate `filter` -> `map` -> `unwrap`,
  filter -> match, closure runs only on Some, side effects also on false once);
  `and_then(|p| Some(scalar))` (None short-circuited).
  Implementation: `option_custom_closure_make` (715),
  `option_closure_make` 935 -> 947, `option_filter_make` 396 -> 677,
  `opt_custom_filter_terminal` (175) in `split_once_opt_chain` 332 -> 352
  (not in `infer_chain`, keeping frame 14,114), `opt_local_adapter_temp`
  109 -> 151, `opt_method_temp` 1,653 -> 1,716, `check_let_tyname`
  1,991 -> 2,020. Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged; `check_for_iter`
  4,658. Boundaries: inline `filter().map()` chain needs local intermediate,
  `and_then` None/String result, `unwrap_or_else`/struct-literal argument,
  `Option<P>` parameter/return, `Option<Enum>::unwrap` in let,
  `split_once().map/filter`, for filter+rev+bounds, unannotated Vec let,
  tuple target, match bodies in option adapters, custom-payload option
  adapters, duration_since guards. Browser `big ok` (Chrome 159, gz
  3.61 MB); guest **1129/1499 MiB** (reserve 549). Regression
  `opt_struct_adapters_rustc_parity` = 4095/16383/1023 + 2 trap parities.
- **For pipeline: filter with take/skip/enumerate/step_by (v2.838):**
  filter+take/skip in any order (`filter.take`, `take.filter`,
  `skip.filter`, `filter.skip`, `filter.skip.take`, multiple bounds, edges),
  filter+enumerate (labels 0.. of matches, skip/take combos,
  `filter.map.enumerate.take`, `take.filter.enumerate`), filter+step_by
  semantics fix (step counts matches instead of source index; 135 -> 15),
  `step_by.filter`, map+filter+skip+map stage order, laziness/side effects
  (loop-top break: `filter.take` cnt==3, map closure cnt2==4, panic behind
  limit unreached, map+filter+skip cnt3==6), chain/String/field Vec+filter,
  break/continue, filter+rev unchanged; filter+rev+bounds/enumerate/step
  rejected (compile_fail `for_filter_rev_take_lehnt_ab`). Implementation:
  runtime stage model `use_rt = has_filt && (has_bounds || enumerate ||
  has_step)`, `peel_ctrs`, `ForRuntimeStage`, `for_runtime_stages_build`
  (58), `for_runtime_wrap` (302), `for_runtime_take_checks` (72),
  `ec_lbl`/`ec_ctr` init in `pre_loop`, `check_for_iter` 4,547 -> 4,658
  (+111). Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged. Boundaries:
  filter+rev+bounds/enumerate/step, enumerate inside filter/map (tuple
  closure), step_by+skip/take, enumerate before step_by, rev after step_by,
  map/filter on Vec<Named>, Option<Struct> adapters, split_once().map/filter,
  unannotated Vec let, tuple target, match bodies in option adapters,
  custom-payload option adapters, duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.59 MB); guest **1125/1494 MiB** (reserve 554).
  Regression `for_iter_filter_bounds_rustc_parity` =
  1048575/65535/8191 + 2 trap parities.
- **For iterator pipeline: multiple skip/take and map with skip/take/enumerate (v2.837):**
  multiple skip/take per chain arbitrarily nested (`skip(1).skip(2)`,
  `take(5).skip(1).take(3)`, `take(4).take(2)`, `skip(1).rev().skip(2)`,
  `enumerate().skip(1).skip(2)`, `rev().skip(1).take(2)`); map with
  skip/take/rev/enumerate in any order for map-only chains (`map.take`,
  `take.map`, `map.skip.take`, `map.skip.rev`, `map.rev.take`,
  `take.map.rev`, `skip.rev.map.take`, `map.enumerate`+skip/take/rev, double
  map, Chain/String/field Vecs); filter+take/skip, enumerate+filter and
  enumerate inside map/filter stay rejected (compile_fail message
  `for_filter_mit_take_lehnt_ab` updated); implementation: merged peel loop
  in `check_for_iter` with parallel `peel_slots`, `for_iter_plan` 405 -> 412
  (`fslots` per occurrence), new helpers `for_map_enum_setup` (168),
  `for_map_loop_head` (66), `for_peel_map_closure` (79),
  `for_map_stage_prep` (303) against browser stack, `check_for_iter`
  4,752 -> 4,547 (-205) (interim 4,966 caused browser `big` stack overflow);
  top `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged. Boundaries: filter+take/skip,
  enumerate+filter, enumerate inside map/filter, step_by+skip/take, rev
  after step_by, map/filter on Vec<Named>, Option<Struct> adapters,
  split_once().map/filter, unannotated Vec let, tuple target, match bodies
  in option adapters, custom-payload option adapters, duration_since guards.
  Browser `big ok` (Chrome 159, gz 3.59 MB); guest **1123/1492 MiB**
  (reserve 556). Regression `for_iter_multi_bounds_map_rustc_parity` =
  1048575/1048575/8191 + 2 trap parities.
- **if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied() (v2.836):**
  `if let Some(c) = s.chars().next()`/`last()`/`next_back()`/`rev().next()`/
  `bytes().next()`/`last()` as statement and value expression (else branch,
  payload binding); `match s.chars().next()`/`bytes().next()` and match on
  scalar option adapter chains (`map`/`filter`/`is_some_and`/`or`, Option
  local adapters) with Some/None/guard/SomeLit/wild/block arms/value
  expressions (MatchCall scalar path via `opt_method_temp` +
  `scalar_opt_match_build`); `split_once`/`rsplit_once` with
  `cloned()`/`copied()` wrapper (subset identity; rustc rejects cloned on
  value option) in `split_once_expr_parts` and parser tuple if-let rewrite
  for `Option<(&str, &str)>` locals/inline if-let/comparisons/is_some_and.
  Implementation: new helper `iflet_chars_opt` (128) in `check_stmt`,
  `scalar_opt_match_build` (737) + `infer_matchcall_scalar_opt` (77),
  `infer_matchcall` 3,261 -> 2,599 (-662), `check_stmt` 880 -> 888,
  `split_once_expr_parts` 283 -> 351, `Parser::parse_if_let` 2,147 -> 2,196.
  Top `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged. Boundaries: `cloned`/`copied` on
  value options are subset identities (rustc-invalid), Option<Struct>
  adapters, `split_once().map/filter`, for with map/filter+enumerate/skip/
  take, multiple skip/take, MatchCall statement arms must diverge or yield a
  value, unannotated Vec let, tuple target, match bodies in option adapters,
  custom-payload option adapters, duration_since guards, D4 host imports/lazy
  mount. Browser `big ok` (Chrome 159, gz 3.58 MB); guest **1122/1490 MiB**
  (reserve 558). Regression `char_match_iflet_split_once_rustc_parity` =
  2047/262143/1023 + 2 trap parities.
- **Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain (v2.835):**
  Option locals (`let c: Option<char> = s.chars().next()`, last/
  next_back/rev-next/bytes), `== Some/None`, `!=`, `if let Some(ch) = c`,
  `match c`; adapters `is_some_and`/`is_none_or` (lazy, side-effect parity),
  `map`, `filter`, `or`, `and`, `xor`, `or_else`, `and_then`, `map_or`,
  `map_or_else`, `unwrap_or_else`, `unwrap`/`expect` (trap on None),
  `cloned`/`copied` identity (rustc rejects `.cloned()` on value
  `Option<char>`). Implementation: `check_let_opt` branch for
  `str_chars_next_expr` (copies tag/payload), `option_scalar_parts`/
  `opt_method_temp`/`is_scalar_opt_lookup_expr` recognize chars/bytes-next,
  `str_chars_opt_chain` 238 -> 429 (adds is_some_and/is_none_or closure on
  payload slot), `split_once_opt_chain` 328 -> 332 delegates to chars chain
  on miss, `str_chars_next_expr` 127 -> 150 and `str_chars_next_parts`
  227 -> 257 unwrap cloned/copied; `check_let_opt` 2,458 -> 2,524,
  `opt_method_temp` 1,645 -> 1,653, `option_scalar_parts` 983 -> 989.
  `infer_chain` 14,114 / `infer_methodcall` 13,045 / `check_stmt1_expr`
  2,787 / `parse_stmt` 4,247 unchanged. Boundaries: `if let`/`match` directly
  on the chain stay rejected; Option<Struct> adapters; split_once().map/
  cloned; for with map/filter+enumerate/skip/take; multiple skip/take;
  unannotated Vec let; tuple target; match bodies in option adapters;
  custom-payload option adapters; duration_since guards. Browser `big ok`
  (Chrome 159, gz 3.58 MB); guest **1121/1488 MiB** (reserve 560).
  Regression `char_option_adapters_rustc_parity` =
  2097151/2147483647/1048575 + 2 trap parities.
- **For iterator pipeline with enumerate/rev/skip/take in correct order (v2.834):**
  semantics fix `enumerate().rev()` (original indices backwards instead of
  counter 0..n), `rev().enumerate()` stays 0..n; `step_by(k).enumerate()`
  counter fix and `rev().step_by(2).enumerate()`; `enumerate` + `skip`/`take`
  in all orders; `skip`/`take` before and after `rev`; `enumerate`+`rev`+
  bounds combos; chain sources; String/field Vecs; edges. `step_by(k).rev()`
  rejected (`rev_nach_step_by_lehnt_ab`). Implementation: new helper
  `for_iter_plan` (405 locals) builds `fseq` inner->outer, validates rev
  after step_by, simulates bounds intervals `lo`/`hi` with `If` assignments
  in `bound_pre`, enumerate snapshots `e_lo`/`e_hi`/`e_dir_rev`, affine label
  `ib - e_lo` or `e_hi - 1 - ib`, counter for step_by+enumerate.
  `check_for_iter` 4,806 -> 4,752 (-54) after extracting the plan helper
  (interim 5,108 caused a browser `big` stack overflow in
  `infer_methodcall`). Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged. Boundaries: one
  skip/take per chain, map/filter+enumerate/skip/take, step_by+skip/take,
  enumerate before step_by, rev after step_by, chain take/enumerate+rev
  rustc-invalid, unannotated Vec let, tuple target, match bodies in option
  adapters, custom-payload option adapters, duration_since guards,
  copied/cloned on str::find/chars/Path/split_once. Browser `big ok`
  (Chrome 159, gz 3.58 MB); guest **1120/1487 MiB** (reserve 561).
  Regression `for_iter_enumerate_bounds_rev_rustc_parity` =
  2097151/2097151/63 + 2 trap parities.
- **String::trim_end_matches with String patterns (v2.833):**
  `s.trim_end_matches("ab")` (literal/String variable/`as_str()`/
  `format!(..).as_str()`/field/mutated pattern), repeated suffix stripping
  (`abhellocdab` -> `abhellocd`, `hello::` -> `hello`, `abab` -> `""`,
  `ababab` -> `""`, `aaa` with `"aa"` -> `"a"`, `aabb` unchanged, `Xab` ->
  `X`, `ab` with `"abab"` -> `ab`), empty pattern/receivers, chains
  (`len`/`starts_with`/`ends_with`/`contains`/`trim_start_matches`),
  `let`/`mut`/format!/push/String comparison/helper return/`&str` param/
  `split().map().collect()`/field/Vec index. Implementation: new helper
  `str_trim_end_matches_str_from` (352 locals: `e0 = len`, `While pls > 0 &&
  e0 >= plen`, `start = e0 - pls`, `BUILTIN_STR_EQ_IDX`, `Break` on mismatch,
  `e0 = start`, returns `(base.ptr, e0)`), `str_trim_matches_from` 528 -> 562
  (+34) dispatches mode 1/2; char/closure paths unchanged. `trim_matches`
  String pattern stays rejected (rustc 1.100 requires `DoubleEndedSearcher`,
  E0277). Top `infer_chain` 14,114 / `infer_methodcall` 13,045 /
  `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged. Boundaries:
  String reassignment `t = trim(..)` limited like `trim_start_matches`,
  multi-byte UTF-8 partial patterns unchanged, `for` over `rev().take()` with
  enumerate/map/filter, take/skip before rev in for, unannotated Vec let,
  tuple target, match bodies in option adapters, custom-payload option
  adapters, duration_since guards, copied/cloned on str::find/chars/Path/
  split_once. Browser `big ok` (Chrome 159, gz 3.58 MB); guest **1119/1486
  MiB** (reserve 562). Regression `str_trim_end_matches_pattern_rustc_parity`
  = 491519/28671/639 + 2 trap parities.
- **for loops over rev().take()/skip() (v2.832):** `for x in v.iter().rev().take(2)`,
  `rev().skip(2)`, `rev().skip(1).take(2)`, `rev().take(4).skip(1)`,
  take0/take10/skip9, continue/break, nested loops, String/field-Vec/i64/f64,
  chain sources incl. combos/edges, empty chains. Implementation:
  `check_for_iter` reject for rev+take/skip removed; bounds `[st, en)`
  unchanged, for `rev && has_bounds` loop start `len - 1 - st`, condition
  `ib >= len - en`, step `Sub`; bound-less rev unchanged. `check_for_iter`
  4,792 -> 4,806 (+14); `lower_iter_collect_chain` 1,707 /
  `infer_iter_enumerate_agg` 1,587 / `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged. Obsolete compile_fail `chain_rev_mit_take_lehnt_ab` removed
  (compile_fail 156, regressions 711). Boundaries: enumerate+take/skip and
  map/filter+take/skip in for rejected, take/skip before rev in for open,
  unannotated Vec let, tuple target, match bodies in option adapters,
  custom-payload option adapters, duration_since guards, String patterns
  trim_matches/trim_end_matches, copied/cloned on str::find/chars/Path/
  split_once. Browser `big ok` (Chrome 159, gz 3.57 MB); guest **1118/1485
  MiB** (reserve 563). Regression `for_iter_rev_skip_take_rustc_parity` =
  131071/131071/127 + 2 trap parities.
- **skip()/take() inside rev() in collect and sum/count (v2.831):**
  skip/take/skip+take/take4-skip1 rev collect/sum/count, map/enumerate/
  filter combos (original indices), String/field Vec/into_iter, empty/single,
  rev-outside baselines; polling/side-effect parity like rustc (skip prefix
  not polled by inner map, take polls suffix but suppresses outer stages;
  logs 5432/54321/432, panic in take suffix traps). Implementation: stages
  kind5 (skip_rev)/kind6 (take_rev) in the peel loops of
  `lower_iter_collect_chain` (1,529 -> 1,707, +178) and
  `infer_iter_enumerate_agg` (1,393 -> 1,587, +194); limit slots and bounds
  lo/hi pipeline-ordered in `pre_loop` (skip `lo += limit`; take `hi =
  min(hi, lo + limit)` via `If`), backward loop `j = len - 1 .. lo`,
  take gate `j < hi` at pipeline position in the wrapper, kind5
  transparent, `base_pre` before `pre_loop`. `lower_map_collect` 427 /
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged. Boundaries: `for` over `rev().take(..)` rejected, `filter`
  before skip/take under rev is rustc-invalid, unannotated Vec let, tuple
  target, match bodies in option adapters, custom-payload option adapters,
  duration_since guards, String patterns trim_matches/trim_end_matches,
  copied/cloned on str::find/chars/Path/split_once. Browser `big ok`
  (Chrome 159, gz 3.57 MB); guest **1118/1485 MiB** (reserve 563).
  Regression `vec_iter_rev_inner_skip_take_rustc_parity` =
  131071/8388607/127 + 2 trap parities.
- **skip()/take() at arbitrary positions in Vec iterator chains (v2.830):**
  Collect map/filter/enumerate with skip/take anywhere (map.skip, map.take,
  filter.skip/take, enumerate.skip preserving original indices, skip+take
  combos, take before map/filter, String/field Vec/into_iter, take(0),
  closure laziness); sum/count with skip/take after 3 adapters, chain
  sources (filter.map.skip.count, map.filter.take.sum), enumerate skip/take,
  numeric sums without map (rev.skip.sum, skip.sum, take.sum), chain rev
  take/skip sum, String/field Vec/multiple stages; side-effect laziness.
  Implementation: skip/take as stages kind=3/4 in the adapter peel loops of
  `lower_iter_collect_chain` (1,281 -> 1,529, +248) and
  `infer_iter_enumerate_agg` (1,125 -> 1,393, +268), limit slot once in
  `pre_loop`, counter increment in `adm_pre`, guard Gt/Le, wrapper `ad_ks
  >= 2`, take limit `counter < limit` in while condition; agg `base_pre`
  capture for `for_chain_src` pending, non-enumerate skip/take/rev/chain
  restriction removed, numeric sum without map allowed; skip/take inside
  rev breaks out to legacy/st_mode (e.g. `take(2).rev().collect` stays);
  obsolete compile_fail `chain_rev_sum_mit_take_lehnt_ab` removed (now
  supported), compile_fail 157, regressions 709. `lower_map_collect` 427 /
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged. Boundaries: skip/take inside rev legacy, for over rev.take
  rejected, unannotated Vec let, tuple target, match bodies in option
  adapters, custom-payload option adapters, duration_since guards, String
  patterns trim_matches/trim_end_matches, copied/cloned on str::find/chars/
  Path/split_once. Browser `big ok` (Chrome 159, gz 3.57 MB); guest
  **1116/1484 MiB** (reserve 564). Regression
  `vec_iter_skip_take_stages_rustc_parity` = 65535/4194303/1023 + 2 trap
  parities.
- **Vec iterator adapter chains with more than 2 adapters (v2.829):**
  3/4-adapter `map.filter.map`/`map.filter.map.filter` (non-enumerate and
  enumerate), map-before-filter 2 adapters, String targets, field Vecs,
  skip/take/rev combinations, shadowing, empty/single; sum/count with 3/4
  adapters including non-enumerate `map.filter`/`map.filter.map`, enumerate
  skip/take/rev, String sum/count, field Vec, i64/f64; side-effect counts and
  backward order under rev. Implementation: 2-adapter limit removed in
  `lower_iter_collect_chain` (1,285 -> 1,281, -4) and
  `infer_iter_enumerate_agg` (1,116 -> 1,125, +9), generic adapter metadata
  (flat pre-statements `adm_pre` with `adm_st`/`adm_ln`, predicates `ad_ps`,
  kinds `ad_ks`; selfhost-compatible without `Vec<Vec<TStmt>>` indexing),
  wrapper loop builds arbitrary nesting depth. Collect routes non-enumerate
  adapter chains into the chain path (diagnostic `filter-collect mit anderem
  elementtyp` preserved); agg additionally handles non-enumerate plain-base
  chains (skip/take/rev/chain sources stay legacy). `lower_map_collect` 427 /
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged. Boundaries: non-enumerate sum/count with skip/take/rev/chain
  legacy, unannotated Vec let, tuple target, match bodies in option adapters,
  custom-payload option adapters, duration_since guards, String patterns
  trim_matches/trim_end_matches, copied/cloned on str::find/chars/Path/
  split_once. Browser `big ok` (Chrome 159, gz 3.56 MB); guest **1115/1482
  MiB** (reserve 566). Regression `vec_iter_many_adapters_rustc_parity` =
  32767/131071/1023 + 2 trap parities.
- **rev() between Vec iterator adapters in collect and sum/count (v2.828):**
  `enumerate().filter().rev().map().collect()`, `map().rev().filter().
  collect()`, non-enumerate `filter().rev().map().collect()`, String targets
  (`format`/`to_uppercase`), field Vecs, skip/take with filter/rev/map,
  double rev parity, empty/single; sum/count with filter-rev-map and
  map-rev-filter, String sum/count, skip/take, i64/f64; side-effect order
  backwards under rev, map closure also executed under count. Implementation:
  rev peel inside adapter loop of `lower_iter_collect_chain` (1,292 -> 1,285,
  -7) and `infer_iter_enumerate_agg` (1,122 -> 1,116, -6) with `outer_rev =
  !outer_rev`, separate mid-rev blocks removed. `lower_map_collect` 427 /
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247
  unchanged. Boundaries: >2 adapters open, unannotated Vec let, tuple target,
  match bodies in option adapters, custom-payload option adapters,
  duration_since guards, String patterns trim_matches/trim_end_matches,
  copied/cloned on str::find/chars/Path/split_once; sum over filter without
  map is not a valid rustc case (tuple item), `format!("{}", char)` numeric.
  Browser `big ok` (Chrome 159, gz 3.56 MB); guest **1115/1482 MiB** (reserve
  566). Regression `iter_rev_between_adapters_rustc_parity` =
  131071/32767/2047 + 2 trap parities.
- **Vec<String> enumerate().map(..).collect() with String target (v2.827):**
  String elements bound as Str slots in map/filter closures of the collect
  path (`format!`, `to_uppercase`, `as_str().to_string()`, `clone`), filter+map
  and map+filter, `Vec<i32>` target, `Vec<i32>`-map-format-filter to
  `Vec<String>`, `rev`/`rev().enumerate()`/skip/take, field-Vec String+i32+
  format, wildcard/shadowing, empty/single Vecs. Implementation in
  `lower_iter_collect_chain` 1,257 -> 1,292 (+35): `src_str` reject removed
  in `has_map`/map/filter arms, `env_define_multi(pn, val_slot, [I32, I32],
  false, CompositeId::Str)` for `val_is_str` in map/filter closures (unbind
  only if bound), `val_is_str=false` after map, field-Vec `iter` accepted in
  `base_ok`. `infer_iter_enumerate_agg` 1,122 / `lower_map_collect` 427 /
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 / `infer_methodcall`
  13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged.
  Boundaries: `enumerate().filter().rev().map()` open, >2 adapters open,
  sum/count over filter without map, unannotated Vec let, tuple target,
  match bodies in option adapters, custom-payload option adapters,
  duration_since guards, String patterns trim_matches/trim_end_matches,
  copied/cloned on str::find/chars/Path/split_once; note `format!("{}", c)`
  for char yields numeric value in the subset (oracle uses `*c as i32`).
  Browser `big ok` (Chrome 159, gz 3.56 MB); guest **1115/1482 MiB** (reserve
  566). Regression `vec_string_enumerate_collect_rustc_parity` =
  32767/1023/511 + 2 trap parities.
- **Vec<String> enumerate().sum/count with String elements (v2.826):**
  `Vec<String>::iter().enumerate()` in sum/count with `x.len()`,
  `x.starts_with(..)`, `x.as_str()` in tuple closures; i32/i64/f64 sums,
  filter+map and map+filter, wildcard, shadowing, empty/single Vecs,
  struct-field Vec<String>, `enumerate().rev()`/`rev().enumerate()`,
  skip/take, count with map/filter, side-effect counters. Implementation in
  `infer_iter_enumerate_agg` 1,056 -> 1,122 (+66): `src_str` accepts
  `VecElem::Scalar(Ty::Str)`, two-slot loads off 0/4 (`Ty::Str`),
  `val_is_str`, `env_define_multi(pn, val_slot, [I32, I32], false,
  CompositeId::Str)` in map/filter closures, `val_is_str=false` after map.
  `infer_iter_flat_map_term` 958 / `infer_chain` 14,114 / `infer_methodcall`
  13,045 / `check_stmt1_expr` 2,787 / `parse_stmt` 4,247 unchanged.
  Boundaries: `enumerate().filter().rev().map()` open, >2 adapters open,
  Vec<String> map-format-collect open, sum over filter without map,
  unannotated Vec let, tuple target, match bodies in option adapters, D4
  host imports/lazy mount. Browser `big ok` (Chrome 159, gz 3.56 MB); guest
  **1115/1482 MiB** (reserve 566). Regression
  `vec_string_enumerate_sum_count_rustc_parity` = 65535/511/127 + 2 trap
  parities.
- **Vec iterator enumerate().map/filter().sum/count (v2.825):**
  `v.iter().enumerate().map(|(i, x)| *x + i as i32).sum()` (i32/i64/f64),
  `enumerate().filter().map().sum()`, `enumerate().map().filter().sum()`,
  wildcard, shadowing, `count()` (usize/cast, with/without filter, map/filter
  closure side effects matching rustc), empty/single Vecs, rev/skip/take
  combinations; new helper `infer_iter_enumerate_agg` (1,056) with out
  parameter `eag_out` wired as first hook in `infer_iter_flat_map_term`
  (953 -> 958, +5; only sum/count callers), keeping `infer_chain` at exactly
  14,114. Selfhost fixes: ast_of assignments via local Expr variables,
  kexpr via k0e, no locals.pop. Boundaries: >2 adapters,
  `enumerate().filter().rev().map()`, Vec<String> enumerate sum/count,
  sum on filter without map, unannotated Vec let, tuple target, match bodies
  in option adapters, D4 host imports/lazy mount. Top frames unchanged
  (infer_chain 14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,787 /
  parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.56 MB); guest
  **1115/1482 MiB** (reserve 566). Regression
  `vec_iter_enumerate_sum_count_rustc_parity` = 8191/1023/255 + 2 trap
  parities.
- **Vec iterator enumerate().rev() collect (v2.824):**
  `v.iter().enumerate().rev().map(|(i, x)| ..).collect()` (order reversed,
  indices stay original), `enumerate().rev().filter().map()`,
  `enumerate().rev().map().filter()`, wildcard, i64, shadowing, skip/take
  before `enumerate().rev()`, `rev().enumerate().rev()`, empty/single Vecs.
  Implementation in `lower_iter_collect_chain` 1,231 -> 1,257 (+26):
  `mid_rev_out` peel after adapter peel (rev over enumerate -> outer_rev =
  true) then existing enumerate/skip/take/rev logic; `lower_map_collect`
  427 / `lower_iter_collect_step` 822 unchanged. Boundaries:
  `enumerate().filter().rev().map()` open, >2 adapters open, sum()/count()
  after enumerate().map open, unannotated Vec let, tuple target collect,
  match bodies in option adapters, D4 host imports/lazy mount. Top frames
  unchanged (infer_chain 14,114 / infer_methodcall 13,045 / check_stmt1_expr
  2,787 / parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.55 MB);
  guest **1112/1478 MiB** (reserve 570). Regression
  `vec_iter_enumerate_rev_collect_rustc_parity` = 255/91/3 + 2 trap
  parities.
- **Vec iterator enumerate() with map/filter().collect() (v2.823):**
  `v.iter().enumerate().map(|(i, x)| *x + i as i32).collect()` in
  Vec<i32/i64/bool/String>, `|(_, x)|`, closure shadowing,
  `enumerate().filter().map()` and `enumerate().map().filter()` (single
  parameter after map), skip/take before enumerate (index restarts at 0),
  inner `rev().enumerate()`, outer `enumerate().map().rev().collect()`.
  Implementation in `lower_iter_collect_chain` 1,147 -> 1,231 (+84):
  enumerate detection after adapter peel, `item_is_tuple` flag,
  `enum_idx_slot` (j or j-kslot for skip), extended `loads`;
  `lower_map_collect` 427 / `lower_iter_collect_step` 822 unchanged.
  Boundaries: >2 adapters open, rev between enumerate and adapter open,
  sum() after enumerate().map open, unannotated Vec let, enumerate().collect()
  tuple target, match bodies in option adapters open, D4 host imports/lazy
  mount open. Top frames unchanged (infer_chain 14,114 / infer_methodcall
  13,045 / check_stmt1_expr 2,787 / parse_stmt 4,247); browser `big ok`
  (Chrome 159, gz 3.55 MB); guest **1112/1478 MiB** (reserve 570).
  Regression `vec_iter_enumerate_collect_rustc_parity` = 4095/255/7 + 2 trap
  parities.
- **Option copied/cloned on Vec/field/map lookups (v2.822):** `copied()`/
  `cloned()` on Vec/VecDeque/LinkedList/field-Vec/HashMap lookups and
  Option<&T> locals as identity/copy for scalar and String options:
  `== Some/None`, `if let Some`, annotated/unannotated lets, map/filter/or/
  and_then/is_some_and/unwrap/terminals, chains, Option<&String> cloned.
  Helpers: `is_scalar_opt_lookup_expr` (132), `is_scalar_opt_adapter_expr`
  103 -> 98 (-5), `opt_method_temp` 1,597 -> 1,645 (+48), `str_opt_chain_src`
  399 -> 403 (+4), `opt_str_chain_parts` 6,007 -> 6,060 (+53),
  `try_let_scalar_opt_temp` 161 -> 234 (+73), `check_let_opt` 2,445 -> 2,457
  (+12), `check_let_unnannotated` 2,638 -> 2,654 (+16), `check_stmt` 876 ->
  880 (+4). Superset note: `pop().copied()` accepted (rustc rejects owned
  Option<T>). Boundaries: copied/cloned on str::find/chars/Path/split_once
  open, match bodies in adapters open, custom/struct/enum payload adapters
  open, or_else cannot change payload type (Rust), duration_since guards,
  String patterns trim_matches/trim_end_matches. Top frames unchanged
  (infer_chain 14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,787 /
  parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.55 MB); guest
  **1112/1478 MiB** (reserve 570). Regression
  `vec_option_copied_cloned_rustc_parity` = 33554431/1048575/16777215 +
  2 trap parities.
- **Option-valued if bodies in option adapters (v2.821):** `and_then`/
  `or_else` closure bodies and arguments as `if` expressions (`o.and_then(|x|
  if cond { Some(x.len() as i32) } else { None })`, `or_else(|| if cond {
  Some(..) } else { Some(..) })`) on Option<String>/Option<&str> and scalar
  option locals and string lookups; string and scalar branches, nested if,
  leading statements per branch, lazy semantics, closure shadowing, follow-up
  filter/map/unwrap/is_some_and/if-let/let. Helpers: `opt_if_temp` (475),
  `opt_materialize_scalar` 408 -> 426 (+18), `option_field_values` 1,008 ->
  1,069 (+61), `str_opt_if_parts` (644), `str_opt_arg_parts` 225 -> 290
  (+65), `str_opt_body_is_str_option` 159 -> 320 (+161). Boundaries: match
  bodies in adapters open, custom/struct/enum payload adapters open, or_else
  cannot change payload type (Rust), duration_since guards, String patterns
  trim_matches/trim_end_matches. Top frames unchanged (infer_chain 14,114 /
  infer_methodcall 13,045 / check_stmt1_expr 2,787 / parse_stmt 4,247);
  browser `big ok` (Chrome 159, gz 3.55 MB); guest **1111/1477 MiB** (reserve
  571). Regression `option_if_closure_bodies_rustc_parity` =
  524287/2097151/131071 (n=0), 49151/2097151/120831 (n=5) + 2 trap parities.
- **String-option and_then with Option<scalar> results (v2.820):**
  `o.and_then(|x| Some(x.len() as i32)) == Some(2)` on Option<String>/
  Option<&str> locals, `strip_prefix/suffix/get`, Vec<String>/field-Vec/
  HashMap::get lookups; result types i32/i64/f64/bool; `== Some/None`, `!=`,
  `if let Some`, annotated/unannotated lets, `is_some/is_none/unwrap/
  unwrap_or/is_some_and`, follow-up `filter.map`/`map+1`, chained
  `v.first().and_then(strip_prefix).and_then(len)`; lazy block closures and
  shadowing; string-returning and_then and Path and_then preserved. Helpers:
  `str_opt_body_is_str_option` (159), `str_opt_and_then_scalar_result` (146),
  `opt_str_and_then_scalar_temp` (384); `opt_method_temp` 1,568 -> 1,597
  (+29), `str_opt_chain_src` 377 -> 399 (+22), `check_let_opt` skip/target
  and `tr_hit`, `try_let_scalar_opt_temp` 159 -> 161 (+2), `infer_binary`
  3,194 and `opt_str_chain_parts` 6,007 unchanged. Boundaries: and_then body
  as `if` expression with Option<scalar> open, `or_else` cannot change
  payload type (Rust), custom/struct/enum payload adapters open,
  duration_since guards, String patterns trim_matches/trim_end_matches. Top
  frames unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,787 / parse_stmt 4,247); browser `big ok` (Chrome 159,
  gz 3.54 MB); guest **1108/1473 MiB** (reserve 575). Regression
  `str_opt_and_then_scalar_rustc_parity` = 4193791/8388607/8191 + 2 trap
  parities.
- **String-option map with scalar results (v2.819):** `o.map(|x| x.len()
  as i32) == Some(2)` on Option<String>/Option<&str> locals, `strip_prefix/
  suffix/get`, Vec<String>/field-Vec/VecDeque/LinkedList and
  HashMap<String,String>::get lookups; result types i32/i64/f64/bool/usize;
  `== Some(..)`/None, `if let Some`, annotated/unannotated lets,
  `is_some/is_none/unwrap/unwrap_or/unwrap_or_default/expect/is_some_and/
  is_none_or`, follow-up `filter.map`/`map+1`; lazy block closures and
  closure shadowing; String->String map preserved. Helpers:
  `str_opt_body_is_str` (172), `opt_str_map_scalar_temp` (418);
  `opt_method_temp` 1,539 -> 1,568 (+29), `str_opt_chain_src` 355 -> 377
  (+22; map only String bodies), `check_let_opt` 2,404 -> 2,445 (+41),
  `try_let_scalar_opt_temp` 138 -> 159 (+21); `opt_str_chain_parts` 6,007
  unchanged. Boundaries: `and_then`/`or_else` on string options with
  Option<scalar> results (e.g. `o.and_then(|x| Some(x.len() as i32))`) open,
  custom/struct/enum payload adapters open, `map` with Vec/Struct result
  rejected, duration_since guards, String patterns trim_matches/
  trim_end_matches. Top frames unchanged (infer_chain 14,114 /
  infer_methodcall 13,045 / check_stmt1_expr 2,787 / parse_stmt 4,247);
  browser `big ok` (Chrome 159, gz 3.53 MB); guest **1106/1471 MiB**
  (reserve 577). Regression `str_opt_map_scalar_rustc_parity` =
  2097151/16777215/65535 + 2 trap parities.
- **Option<String>/Option<&str> locals as source for string-option adapters
  (v2.818):** `Option<String>`/`Option<&str>` locals (`__opt_String`, 4
  slots) now act as source for the full string-option chain machinery:
  inline/let/if-let `map`/`filter`/`or`/`and`/`xor`/`or_else`/`and_then`,
  `== Some(String::from(..))`/`None`, `.is_some()/.unwrap()/.is_some_and`,
  nested chains (`filter.map`, `or.map`, `or_else.filter`), lazy block
  closures, closure shadowing, Option<String> locals as or/and/xor argument,
  reusable Option<&str> locals (Copy); baseline compare/None/unwrap*/copy/
  variable-let-map preserved. Helpers `is_opt_str_var_expr`,
  `str_opt_source_ok`; `str_opt_chain_src` uses `str_opt_source_ok` in map
  and adapter detection; `opt_str_chain_parts` 5,954 -> 6,007 (+53) with a
  Var `__opt_String` branch (FieldGet base+0/+1/+2 as tag/ptr/len) and
  source_ok dispatch, `str_opt_chain_src` unchanged at 355. Boundaries:
  map with non-String result (`o.map(|x| x.len() as i32)`) open
  (`let-option: string-operand nötig`), custom/struct/enum payload adapters
  open, duration_since guards, String patterns trim_matches/trim_end_matches.
  Top frames unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,787 / parse_stmt 4,247); browser `big ok` (Chrome 159,
  gz 3.53 MB); guest **1105/1469 MiB** (reserve 579). Regression
  `option_string_local_adapters_rustc_parity` = 134217727/33554431/1048559
  + 2 trap parities.
- **Option<&str> lookup adapters filter/or/and/xor/or_else/and_then
  (v2.817):** on `s.strip_prefix/strip_suffix`, `s.get(range)`,
  `Vec<String>`/field-Vec/VecDeque/LinkedList lookups and
  `HashMap<String,String>::get`: `filter` (lazy predicate),
  `or`/`and`/`xor` (eager args: Some/None, Option<&str> local, String-Option
  chain), `or_else`/`and_then` (lazy closures, may return chains; Path
  special path unchanged), block closures with statements/tail, combinations
  with map/unwrap/is_some/is_none/is_some_and, `== Some/None`, `if let
  Some`, annotated/unannotated lets, closure shadowing. Helpers:
  `str_opt_arg_parts` (225), `str_opt_value_parts` (303),
  `str_opt_filter_parts` (482), `str_opt_or_and_xor_parts` (495),
  `str_opt_closure_parts` (611); `str_opt_chain_src` 242 -> 355 (+113),
  `opt_str_chain_parts` 5,748 -> 5,954 (+206). Selfhost fix: OptLit match
  via local `a0e` + matches!. Boundaries: Option<String> locals with inline
  MethodCall adapters (`o.filter`/`o.map(..) == Some(String::from(..))`)
  open, only Option<&str>/Option<String> results, duration_since guards,
  String patterns trim_matches/trim_end_matches. Top frames unchanged
  (infer_chain 14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,787 /
  parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.53 MB); guest
  **1104/1468 MiB** (reserve 580). Regression
  `str_opt_lookup_adapters_rustc_parity` = 8388607/33554431/1023 + 2 trap
  parities.
- **Option local adapters in expression position and closure shadowing
  (v2.816):** `o.map/filter/or/and/xor/or_else/and_then(..)` on scalar
  Option locals in `== Some(..)`/`== None`, `if let Some(y)`, nested chains
  (filter.map, and_then.filter, or.filter, is_some_and, unwrap), block
  closures (lazy; and_then/or_else with tail Option/let), eager or/and/xor
  with Option-local arguments; closure parameter shadowing (outer variable
  unchanged; env_define/env_unbind restore, env_has guards removed in
  adapter/predicate helpers). New helper `opt_local_adapter_temp` (109) at
  the start of `opt_method_temp`'s MethodCall branch (1,534 -> 1,539, +5);
  `is_scalar_opt_adapter_expr` 81 -> 103 (+22); `check_stmt` 880 -> 876
  (`is_tp` via `is_scalar_opt_adapter_method`); `option_field_values`
  855 -> 1,008 (+153) with block-closure support (block_stmts + env_restore
  + tail recursion); non-closure `and_then` argument returns Ok(false) for
  the `iflet_opt_take_pop` special path. Boundaries: Option-local
  map/and_then require the same payload type in option_closure_make,
  Option<String>/String lookup adapters inline open, nested Option
  comparison Path-map open, duration_since guards rejected, String patterns
  trim_matches/trim_end_matches. Top frames unchanged (infer_chain 14,114 /
  infer_methodcall 13,045 / check_stmt1_expr 2,787 / parse_stmt 4,247);
  browser `big ok` (Chrome 159, gz 3.51 MB); guest **1099/1462 MiB**
  (reserve 586). Regression
  `option_local_adapters_inline_and_closure_shadowing_rustc_parity` =
  134217727/268435455/32767 + 2 trap parities.
- **Option adapters filter/or/and/xor/or_else/and_then on Vec lookups
  (v2.815):** on `v.first/last/get(i)/pop()` and field lookups
  (`s.xs.*`, `VecDeque`/`LinkedList` fields `front/back`): `filter`
  (lazy predicate), `or`/`and`/`xor` (eager, equal payload types),
  `or_else`/`and_then` (lazy, including block closures with side-effect
  statements and tail Option, and_then may change payload type); combine
  with `map`/`map_or`/`map_or_else`, `== Some(..)`/`None`, `if let Some`,
  `is_some`/`unwrap`, annotated/unannotated lets. Helpers:
  `opt_materialize_scalar` (408), `opt_filter_temp` (326),
  `opt_or_and_xor_temp` (334), `opt_closure_opt_temp` (360);
  `opt_method_temp` 1,450 -> 1,534 (+84); free helpers
  `is_scalar_opt_adapter_method`/`scalar_opt_ty`;
  `is_scalar_opt_adapter_expr` protects Path/String `and_then`; `check_stmt`
  880, `check_let_opt`/`try_let_scalar_opt_temp`/`check_let_unnannotated`
  recognise adapter chains. Selfhost subset fixes (enum_slots_idx via ty_at,
  owned Block-tail Match, annotated Result let). Boundaries:
  custom/struct/enum adapters open, or/and/xor same type, map_or scalar-only,
  inline local adapter comparisons unchanged, duration_since guards,
  String patterns trim_matches/trim_end_matches. Top frames unchanged
  (infer_chain 14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,787 /
  parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.51 MB); guest
  **1099/1461 MiB** (reserve 587). Regression
  `option_scalar_adapters_on_vec_lookups_rustc_parity` =
  1048575/4194303/127 + 2 trap parities.
- **Scalar Option map/map_or/map_or_else and unannotated Option lets (v2.814):**
  `.map(|x| ..)` on `v.first/last/get(i)/pop()` and struct-field lookups
  (`s.xs.first/last/get/pop`, `VecDeque`/`LinkedList` field
  `front/back/pop_front/pop_back`), with `== Some(..)`/`None`, `if let
  Some`, annotated/unannotated lets, `is_some/is_none/unwrap`, nested maps,
  scalar results (i32/i64/f32/f64/bool); `map_or` (eager default) and
  `map_or_else` (lazy default/f closure); unannotated Option lets
  `let o = v.first()`, `let fo = s.xs.first()`, `let m = ...map(..)`.
  Helpers: `opt_map_temp` (275), `opt_chain_finish_map_or` (389),
  `try_let_scalar_opt_temp` (140), free `is_option_chain_terminal` keeps
  `infer_chain` at 14,114; `opt_method_temp` 1,424 -> 1,450 (+26),
  `vec_opt_chain` 124 -> 128 (+4), `opt_chain_finish` 628 -> 638 (+10),
  `check_let_opt` 2,402 -> 2,404 (+2), `try_let_option` +5,
  `check_let_unnannotated` +16, `check_stmt` 875 -> 882 (+7). Boundaries:
  custom/struct/enum payload maps open, `map_or` scalar-only, unannotated
  Option lets only for scalar Vec/field/map, duration_since guards
  rejected, String patterns trim_matches/trim_end_matches. Top frames
  unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,787 / parse_stmt 4,247); browser `big ok` (Chrome 159,
  gz 3.50 MB); guest **1095/1456 MiB** (reserve 592). Regression
  `scalar_option_map_map_or_lookups_rustc_parity` = 32767/33554431/511
  + 2 trap parities.
- **String::push diagnostic and SystemTime::elapsed Result forms (v2.813):**
  `String::push(String/&str)` on a normal String variable is rejected with
  `push auf 's': zeichen (char) erwartet (fuer strings 'push_str' nutzen)`
  (previously misrouted to path-push); `PathBuf::from/new` push with String
  segments and `push(char)/push(char var)` remain; compile-fail test
  `string_push_rejects_non_char`. `SystemTime::elapsed()` Result forms:
  `if let Ok(d)`/`if let Err(e)`, `SystemTime::now().elapsed()`/
  `UNIX_EPOCH.elapsed()`, `match now.elapsed() { Ok/Err }` with value arms,
  `_` fallback, arbitrary order (frozen mock Ok(0)); implemented in
  `iflet_duration_since` (391 -> 404) and `match_duration_since`
  (1,157 -> 1,179); `infer_matchcall` 3,240 -> 3,261 (+21),
  `check_str_target` 1,822 -> 1,838 (+16); direct elapsed chains unchanged.
  Boundaries: other Result-match methods open, frozen-clock elapsed always
  Ok(0), unannotated field lets/first().map open, String patterns
  trim_matches/trim_end_matches. Frames: infer_chain 14,114 /
  infer_methodcall 13,045 / check_stmt1_expr 2,787 / check_stmt 875 /
  parse_stmt 4,247 unchanged; browser `big ok` (Chrome 159, gz 3.49 MB);
  guest **1092/1452 MiB** (reserve 596). Regression
  `elapsed_result_forms_and_string_push_rustc_parity` = 511/63 + 2 trap
  parities.
- **Scalar field Vec lookups/pop and push_back/push_front (v2.812):**
  `s.xs.first()/last()/get(i)/pop()` on `Vec<i32>` fields and
  `front()/back()/pop_front()/pop_back()` on `VecDeque<i32>`/`LinkedList<i32>`
  fields (if-let Some with `*x`, annotated `Option<&i32>`/`Option<i32>`
  lets, `== Some(&5)`/`== Some(6)`/`!=`/`== None`, `is_some_and`/`is_none_or`,
  `unwrap`/`expect`, discard), plus `push_back`/`push_front` for scalar
  fields (`VecDeque`/`LinkedList` fields, `Vec` field as subset alias,
  i64 8 bytes; `push` unchanged, named Vec fields push-only).
  `field_vec_scalar_alias` unique alias `\\u{1}rvf<base>x<idx>` (62 -> 72),
  `field_is_scalar_vec_lookup` (47), `opt_field_method_temp` scalar branch
  (33 -> 84, +51, mut precheck), `infer_binary` option comparison uses it
  (3,192 -> 3,194, +2), `check_let_opt` `tr_hit` (2,393 -> 2,402, +9),
  if-let field alias block extracted into `iflet_field_alias_dispatch`
  (201) + `iflet_vec_field_alias`, scalar field push block extracted into
  `stmt_field_vec_push` (275) + `emit_field_scalar_push_front`;
  `check_stmt1_expr` 2,975 -> 2,787 (-188), `check_stmt` 1,019 -> 875
  (-144), `infer_fieldmethodcall` 1,883 -> 1,891 (+8). Boundaries:
  unannotated `let o = s.xs.first()`/`first().map` open (same as variable
  baseline), named Vec fields push-only, match duration_since guards
  rejected, String patterns trim_matches/trim_end_matches. Top frames
  unchanged (infer_chain 14,114 / infer_methodcall 13,045 / parse_stmt
  4,247); browser `big ok` (Chrome 159, gz 3.49 MB); guest **1092/1452 MiB**
  (reserve 596). Regression
  `field_scalar_vec_queue_lookups_push_rustc_parity` = 32767/16383/2047
  + 2 trap parities.
- **Result match for SystemTime::duration_since Ok/Err (v2.811):**
  `match t.duration_since(earlier) { Ok(d) => .., Err(e) => .. }` works as
  statement and value expression, with Ok d as Duration, Err e as
  SystemTimeError with e.duration(), `_` binds/fallback arms, both
  directions and arbitrary arm order. New helper `match_duration_since`
  (1,157 locals) in the infer_matchcall dispatch; condition rv>=av, then
  oks=rv-av + Ok body, else ers=av-rv + Err body, Single(I64) bindings
  (Err with stime_err marker), value arms type-checked; guards and
  duplicate Ok/Err arms rejected. `infer_matchcall` 3,219 -> 3,240 (+21).
  Boundaries: guard arms rejected, bare unsuffixed literals in value arms
  not coerced, other Result-match methods open, String patterns
  trim_matches/trim_end_matches. Top frames unchanged (infer_chain 14,114
  / infer_methodcall 13,045 / check_stmt1_expr 2,975 / check_stmt 1,019 /
  parse_stmt 4,247); browser `big ok` (Chrome 159, gz 3.49 MB); guest
  **1091/1450 MiB** (reserve 598). Regression
  `duration_since_result_match_rustc_parity` = 255/4095 + 2 trap parities.
- **Field Vec<String> push_back/push_front (v2.810):** `s.xs.push_back(String)`
  and `s.xs.push_front(String)` work on `VecDeque<String>`,
  `LinkedList<String>` and `Vec<String>` struct fields (mixed sequences,
  empty start, len, indexing, pop, front/back, map/predicates).
  `stmt_str_target` recognises push_back/push_front on `is_str_field_vec`
  (87 locals unchanged); new helper `emit_str_vec_push` (307 locals)
  encapsulates str_slots + alloc_scratch2 + pending + VecPushStr + the
  push_front shift (temps/loads/MemCopy 12 bytes/StoreIndex off 0/4/8).
  The String variable and field push branches in `check_str_target` call it
  (2,206 -> 1,822, -384; push_back/push_front on CompositeId::Str rejected).
  Non-mutable struct variables yield the usual mutability message.
  Boundaries: Vec<String> field push_back/push_front only subset alias,
  scalar-field push_back/push_front open, match duration_since { Ok/Err }
  boundary, String patterns trim_matches/trim_end_matches. Top frames
  unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,975 / check_stmt 1,019 / parse_stmt 4,247); browser
  `big ok` (Chrome 159, gz 3.48 MB); guest **1089/1448 MiB** (reserve 600).
  Regression `field_queue_string_push_front_back_rustc_parity` = 8191/4095
  + run3 63 + 2 trap parities.
- **Field Vec<String> lookups first/last/get/pop (v2.809):**
  `s.xs.first()`, `s.xs.last()`, `s.xs.get(i)`, `s.xs.pop()` on a
  `Vec<String>` struct field work with if-let Some/else, annotated and
  unannotated lets, `== Some(String::from(..))`/`== None`, `.map(|x| ..)`,
  `is_some_and`/`is_none_or`, `unwrap`/`expect`/`unwrap_or`, and
  statement/`let _ =` discard. `field_vec_str_alias` (77 locals) sets an
  env alias on `base+foff` as `CompositeId::Vec(Ty::Str)` with inherited
  mutability; `is_fsv_lookup_expr` detects field lookups;
  `str_opt_chain_src` delegates (242 unchanged); `opt_str_chain_parts` ->
  `opt_str_chain_parts_fsv` (187; `opt_str_chain_parts` 5,699 -> 5,748,
  +49); `infer_fieldmethodcall` hook for discard/bare statements (1,832 ->
  1,883, +51; an inline block in check_stmt1_expr +104 had broken browser
  big via `FnCx::str_slots`; moved out, check_stmt1_expr stays 2,975 and
  browser `big ok`). `stmt_vec_pop_discard` 96 -> 167. Boundaries:
  field-Vec push_back/push_front open, match duration_since Ok/Err
  boundary, String patterns trim_matches/trim_end_matches. Top frames
  unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,975 / check_stmt 1,019 / parse_stmt 4,247); browser
  `big ok` (Chrome 159, gz 3.48 MB); guest **1089/1448 MiB** (reserve
  600). Regression `field_vec_string_lookups_map_predicates_rustc_parity`
  = 3967/8191 + 2 trap parities.
- **Option<String> lookup map and predicates (v2.808):**
  `.map(|s| ...)` on `Vec<String>::pop/first/last` and `VecDeque`/`LinkedList`
  `<String>::front/back/pop` (String->String, lazy closures, let/if let
  Some/`== Some(..)`/`== None`/is_none), plus `is_some_and`/`is_none_or` on
  `Vec<String>` lookups. `str_opt_chain_src` recognises Chain map with a
  one-parameter closure on String-option sources (215 -> 242);
  `opt_str_chain_parts` has a map branch (5,289 -> 5,699, +410: source parts
  in temps, closure only in tg==1 branch via str_slots with a 2-slot
  CompositeId::Str binding, result slots tag/pp/pl, None=0);
  `vec_opt_chain`/`opt_method_temp` skip `Vec(Ty::Str)` (opt_method_temp
  1,419 -> 1,424). Boundaries: field-Vec lookups open, match duration_since
  Ok/Err boundary, String patterns trim_matches/trim_end_matches. Top
  frames unchanged (infer_chain 14,114 / infer_methodcall 13,045 /
  check_stmt1_expr 2,975 / check_stmt 1,019 / parse_stmt 4,247); browser
  `big ok` (Chrome 159, gz 3.48 MB); guest **1088/1447 MiB** (reserve 601).
  Regression `string_option_lookup_map_predicates_rustc_parity` =
  16363/8191 + 2 trap parities.
- **VecDeque/LinkedList<String> push_back/push_front and front/back
  (v2.807):** `VecDeque<String>`/`LinkedList<String>` support
  `push_back`/`push_front` with String elements and `front`/`back` as
  `Option<String>` (`if let Some`, `== Some(String::from(..))`,
  `is_some`/`is_none`, `unwrap`/`expect`/`unwrap_or`). `stmt_str_target`
  recognises push_back/push_front on `CompositeId::Vec(Ty::Str)`;
  `check_str_target` adds the String branch (`push_back` via `VecPushStr`,
  `push_front` via `VecPushStr` + String slot loads + 12-byte `MemCopy`
  shift + StoreIndex off 0/4/8; 2,005 -> 2,206 locals). `str_opt_chain_src`
  recognises front/back (211 -> 215) and `opt_str_chain_parts` normalises
  front->first, back->last (5,283 -> 5,289). Boundaries: Vec<String>
  push_back only subset alias, pop().map/is_some_and open, match
  duration_since { Ok/Err } boundary. Top frames unchanged (infer_chain
  14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,975 / check_stmt
  1,019 / parse_stmt 4,247); browser `big ok` (Chrome 159); guest
  **1087/1446 MiB** (reserve 602). Regression
  `vec_string_queue_push_front_back_rustc_parity` = 65535/2047 + 2 trap
  parities.
- **Vec<String>::pop for all Option<String> forms (v2.806):**
  `if let Some(s) = v.pop()` (else/repetition/state), annotated and
  unannotated `let o = v.pop()`, comparisons `== Some(String::from(..))`/
  `== None`, chains `is_some`/`is_none`/`unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_default`/`unwrap_or_else`, statement `v.pop();` and
  `let _ = v.pop();` (push afterwards). New helper `str_vec_pop_parts`
  (356 locals) checks `CompositeId::Vec(Ty::Str)` + mutability, guards
  `len > 0`, loads Str element slots off 0/4, sets tag=1 and decrements
  len; `pop_front` shifts with MemCopy by 12 bytes only when len > 1.
  `str_opt_chain_src` 200 -> 211, `opt_str_chain_parts` 5,222 -> 5,283
  (+61), `stmt_vec_pop_discard` 45 -> 96 (+51). Boundaries:
  `VecDeque/LinkedList<String>` no String push_back/push_front;
  `pop().map`/`is_some_and` on Vec<String> pop open; `match
  duration_since { Ok/Err }` boundary. Top frames unchanged (infer_chain
  14,114 / infer_methodcall 13,045 / check_stmt1_expr 2,975 /
  check_stmt 1,019 / parse_stmt 4,247); browser `big ok` (Chrome 159);
  guest **1087/1445 MiB** (reserve 603). Regression
  `vec_string_pop_rustc_parity` = 8191/65535 + 2 trap parities.
- **SystemTime duration_since Err path and expect chain (v2.805):**
  `if let Err(e) = t.duration_since(earlier)` binds `e` with
  `e.duration()` supporting all Duration methods; both directions, else
  and `_` work. `iflet_duration_since` recognises `Err` (condition rv < av,
  binding av - rv, marker `\u{1}stime_err:<name>`), new helper
  `is_stime_err_var`, `.duration()` identity in `infer_methodcall`
  (13,039 -> 13,045, +6 locals); `duration_since().expect("..")` traps
  like unwrap. Boundaries: `match duration_since { Ok/Err }`,
  `Vec<String>::pop`. Frames: infer_chain 14,114 / check_stmt1_expr 2,975
  / check_stmt 1,019 / Parser::parse_stmt 4,247 unchanged;
  iflet_duration_since 356 -> 391; browser `big ok` (Chrome 159).
  Regression `systemtime_duration_since_err_and_expect_rustc_parity` =
  2047/127 + 2 trap parities.
- **Option discard peek/front/back/first/last (v2.804):** `let _ = h.peek();`/
  `h.peek();` (BinaryHeap), `let _ = q.front();`/`q.back();`
  (VecDeque/LinkedList) and `let _ = v.first();`/`v.last();`
  (Vec<scalar>) work. `stmt_vec_pop_discard` checks peek/front/back/first/
  last plus empty args and delegates to `vec_opt_method_temp`; the call in
  `check_stmt1_expr` is unconditional for MethodCall statements (method
  check in helper), so `check_stmt1_expr` stays at 2,975 locals while the
  helper grows 29 -> 45. Parser discard list includes peek/front/back/first/
  last. Boundaries: `Vec<String>::pop`; `Duration::MIN` does not exist in
  rustc 1.100; `SystemTime::duration_since` before UNIX_EPOCH via
  `if let Err`/`match` remains a Result-pattern boundary. Frames:
  infer_chain 14,114 / infer_methodcall 13,039 / check_stmt 1,019 /
  Parser::parse_stmt 4,247 unchanged; browser `big ok` (Chrome 159).
  Regression `vec_option_discard_rustc_parity` = 4095/127 + 3 trap parities.
- **Vec pop discard statements / `let _ =` (v2.803):** `v.pop();`,
  `let _ = v.pop();`, `v.pop_back();`, `let _ = v.pop_back();`,
  `v.pop_front();`, `let _ = v.pop_front();` work for `Vec<scalar>`,
  `VecDeque`, `LinkedList` and `BinaryHeap`. Parser discard list includes
  pop_back/pop_front (desugars `let _ = ...` to Stmt::Expr); new helper
  `stmt_vec_pop_discard(var, method, args)` in `check_stmt1_expr` detects
  `CompositeId::Vec` and calls `vec_opt_method_temp`, discarding the Option.
  Empty pops are trap-free, `let _ = v.pop().unwrap()` on an empty Vec traps
  like rustc. Existing Option chains/if-let/annotated lets unchanged.
  Boundaries: `Vec<String>::pop`, `let _ = v.peek()`. Frames: infer_chain
  14,114 / infer_methodcall 13,039 / check_stmt 1,019 / Parser::parse_stmt
  4,247 unchanged; check_stmt1_expr 2,969 -> 2,975 (+6; an inline branch with
  +13 broke browser `big` in `FnCx::str_slots`, moved into helper with 29
  locals), browser `big ok` (Chrome 159). Regression
  `vec_pop_discard_rustc_parity` = 255/1023 + 2 trap parities.
- **Wildcard `let _ =` for mutating methods / String pop (v2.802):** the
  parser recognises unannotated `let _ = <MethodCall|FieldMethodCall>;` with
  a mutating method (`parser_is_discard_method`: pop, clear, push, push_str,
  push_back, push_front, truncate, insert, insert_str, remove, retain,
  replace_range, make_ascii_uppercase/lowercase, append, extend,
  extend_from_slice, sort, sort_by, sort_by_key, sort_unstable, reverse,
  dedup, swap, swap_remove, fill, resize, set_extension) and desugars to
  `Stmt::Expr`. Works for String variables and struct fields (pop, clear,
  push, push_str, truncate, insert, insert_str, remove, retain,
  replace_range, make_ascii_*), Vec sort/dedup; empty pops are trap-free,
  `let _ = pop().unwrap()` on empty String/field traps like rustc.
  Non-mutating forms (`let _ = s.trim()`, `let _ = "abc"`, `let _ = n + 1`,
  `let _ = format!(..)`) stay on the old let path. Frames: infer_chain
  14,114 / infer_methodcall 13,039 / check_stmt 1,019 unchanged,
  Parser::parse_stmt 4,188 -> 4,247 (+59), browser `big ok` (Chrome 159).
  Boundaries: `let _ = v.pop()` Vec, string patterns for trim_matches/
  trim_end_matches, push(String). Regression `wildcard_let_discard_rustc_parity`
  = 2047/4095 + 2 trap parities.
- **Pop closure adapters on String vars/fields (v2.801):**
  `s.pop().is_some_and(|c| ..)`/`is_none_or(|c| ..)`/`unwrap_or_default()`/
  `unwrap_or_else(|| ..)` work on String variables and struct fields, with
  lazy closures (is_some_and only on Some, is_none_or/unwrap_or_else only on
  None, side-effect checks in the oracle) and `'\0'` default. Implemented
  as `!hit` fallback in `vec_opt_chain` -> `opt_method_temp` ->
  `opt_chain_finish`; `infer_chain` 14,114 and `infer_methodcall` 13,039
  unchanged, `vec_opt_chain` 115 -> 124 locals (+9), browser `big ok`
  (Chrome 159). Boundaries: `let _ = s.pop()`, string patterns for
  trim_matches/trim_end_matches (rustc limitation), push(String).
  Regression `string_pop_adapters_rustc_parity` = 523775/523775 + 2 trap
  parities.
- **Field pop chain methods without frame growth (v2.800):**
  `f.name.pop().is_some()`/`.is_none()`/`.unwrap()`/`.expect(..)`/
  `.unwrap_or(..)` work on String fields via a binding-free
  `matches!(e, Expr::FieldMethodCall { .. })` hook at the top of
  `opt_method_temp` delegating to `opt_field_method_temp` ->
  `opt_field_pop_temp`. `FnCx::infer_chain` stays at 14,114 locals,
  `infer_methodcall` at 13,039; `opt_method_temp` grows by 5 locals
  (1,414 -> 1,419), helper 33 locals, browser `big ok`. (A direct pattern
  hook in `infer_chain` had failed browser big in v2.799 with +16 locals.)
  Boundaries: closure/default adapters on pop (`is_some_and`/`is_none_or`/
  `unwrap_or_default`/`unwrap_or_else`), `let _ = s.pop()`, string patterns
  for trim_matches/trim_end_matches (rustc 1.100 limitation), push(String).
  Regression `string_field_pop_chains_rustc_parity` = 262143/2047 + 2 trap
  parities.
- **trim_start_matches string patterns, clear, pop statements/field options
  (v2.799):** `trim_start_matches` accepts string patterns (literal,
  String variable/`&var`, field receivers and chains; empty pattern no-op,
  partial prefix/full match/non-match like rustc) via
  `str_trim_start_matches_str_from`; `trim_matches`/`trim_end_matches`
  string patterns are rejected like rustc 1.100 (no DoubleEndedSearcher).
  `String::clear` works on variables and struct fields (len=0, ptr/cap
  retained). `String::pop` statements on variables and fields remove the
  last character and discard the Option (`stmt_str_pop_var` with path-marker
  guard so `PathBuf::pop` still uses `str_path_pop`; `stmt_field_pop_str`/
  `opt_field_pop_temp` alias + `opt_method_temp`), plus annotated
  `let o: Option<char> = f.name.pop();` and `f.name.pop() == Some/None`.
  Boundaries: field pop chain methods (`is_some`/`unwrap`/`is_none`),
  `let _ = s.pop()`, string patterns for trim_matches/trim_end_matches. A
  field-pop chain hook in `infer_chain` grew the frame from 14,114 to 14,130
  and broke browser `big`; reverted, frame top 14,114 / `infer_methodcall`
  13,039 unchanged, browser `big ok`. Regression
  `string_trim_start_matches_clear_pop_rustc_parity` =
  65535/134217727 + 2 trap parities.
- **String field methods round 2 (v2.798):** parser helper
  `rewrite_split_once_iflet` covers `FieldMethodCall` so
  `if let Some((a, b)) = s.name.split_once(sep)`/`rsplit_once(sep)` works
  directly on fields (else, `_`, `&sep`, char separator, empty/lead/trail/
  multi). Mutating String field methods `push(char)`, `truncate`, `insert`,
  `insert_str`, `remove`, `retain`, `replace_range`, `make_ascii_uppercase`/
  `make_ascii_lowercase` run via `str_field_alias` + synthetic `MethodCall`
  (push char direct via `str_push_char_cap`), with cap sync (`fb+2 = len`)
  after reallocating mutations so later `push_str`/`push` stay safe.
  `check_stmt` field intercepts for push/truncate are gated with
  `!is_str_field`. `String::truncate(new_len > len)` is now a rustc-parity
  no-op instead of a trap (field and var branches). Boundaries: String
  patterns for trim_*_matches (char/closure only), clear/pop on String,
  push(String). Frame top 14,114 unchanged, `infer_methodcall` 13,039.
  Regression `string_field_mutators_and_split_once_rustc_parity` =
  8191/524287 + 3 trap parities.
- **String field methods and field option chains (v2.797):**
  `FieldMethodCall` on String struct fields is generalised: trim/
  trim_start/trim_end/to_uppercase/to_lowercase/to_ascii_*/repeat/
  trim_matches (char patterns)/replace/replacen return strings via
  `str_field_ret_method` + `str_field_alias` + synthetic `MethodCall`;
  starts_with/ends_with/contains/eq_ignore_ascii_case/byte_at run in
  `infer_fieldmethodcall` via the same alias; chains like
  `s.name.trim().starts_with("A")` work. Option chains on field
  methods (`s.name.find`/`rfind`/`get`/`strip_prefix`/`strip_suffix`)
  support `== Some`/`None`, is_some/is_none/is_some_and/is_none_or,
  unwrap/unwrap_or/unwrap_or_default, `Option<&str>` locals and
  `if let Some` with else (`str_find_expr`/`str_find_option_base`/
  `str_opt_chain_src`/`opt_str_chain_parts`/`infer_binary` +
  `check_stmt` `str_field_alias` fallback inside the existing map-field
  alias block, no new `Stmt` local; an earlier separate block broke
  browser `big` with a stack trace in `FnCx::check_stmt1_expr`).
  Boundaries: `s.name.split_once`/`rsplit_once` tuple if-let (parser
  special case only for MethodCall), String patterns for trim_*_matches
  (char only), mutating field methods besides push_str. Frame top
  14,114, `infer_methodcall` 13,051. Regression
  `string_field_methods_and_chains_rustc_parity` = 67108863/536870911 +
  2 trap parities.
- **Option<String> local comparisons and string chain methods (v2.796):**
  Option<&str>/Option<String> locals (`__opt_String`) compare against
  string literals via `== Some("..")`/`!= Some(..)`/`== None`
  (`opt_str_local` in `infer_binary`, tag + builtin str_eq on payload
  ptr/len), including `Some(&var)`, `Some(String::from(..))`,
  `as_str()`, `clone()`, reversed `Some(..) == o`, sources
  `String::get`/`strip_prefix`/`strip_suffix`/`Path::to_str`,
  `Vec<String>::first/last/get` and map-string `get`. String chain
  methods `starts_with`/`ends_with`/`contains`/`eq_ignore_ascii_case`/
  `byte_at` work on chain receivers (`s.trim()`, `s.trim().to_uppercase()`,
  `p.to_str().unwrap()`, `p.display().to_string()`,
  `p.to_string_lossy()`) via an `infer_chain` fallback that materialises a
  temporary 3-slot string and delegates to `infer_methodcall`. Boundary:
  FieldMethodCall receiver chains (`s.name.trim().starts_with`). Frame
  top 14,114 (+211), `infer_methodcall` 13,051. Regression
  `option_string_local_compare_and_string_chain_methods_rustc_parity` =
  192937813/134217727 + 2 trap parities.
- **Path rest: expression chains, PathBuf::new/as_path, path helpers
  (v2.795):** `Path`/`PathBuf` `display().to_string()`, `to_str().unwrap()`,
  `to_string_lossy()`, `as_os_str()` work directly in expression/condition
  context; `PathBuf::new()` yields the empty path; `as_path()` is an
  identity with path-marker propagation; path helper injection also
  triggers for `PathBuf::from(` sources without `Path::new`. `Path::to_str()`
  is a full `Option<&str>` source in `str_opt_chain_src` (is_some/is_none/
  is_some_and/is_none_or/unwrap_or/unwrap_or_default/unwrap/expect/== Some/None,
  annotated/unannotated locals) plus the new `iflet_str_opt_chain` statement
  helper. Boundaries: Option<&str> local `== Some("literal")`, general
  string chain methods on chain receivers, `as_path` on Path values as
  subset extension. Frame unchanged 13,903/13,051. Regression
  `path_display_and_pathbuf_rest_rustc_parity` =
  266338303/524287/1073217535/255 + 2 trap parities.
- **Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH
  (v2.794):** `Duration::MAX` (parser special case like ZERO ->
  `Expr::Call`, `duration_call` returns the i64::MAX sentinel;
  `checked_add`/`checked_mul` None, `saturating_add` == MAX, `>`,
  `is_zero`, `as_secs() > 0`; exact u64 `as_secs()` is outside the
  i64-nanos model), `Duration::div_duration_f64`/`div_duration_f32`
  (`dur_div_duration` casts both i64 nanos to f64/f32, `/0` yields inf,
  no trap), `SystemTime::UNIX_EPOCH` as expression/let (i64 0;
  `duration_since`, `checked_add`/`checked_sub`, `+`/`-`, `now()`
  chains; trap parity on backwards `duration_since`). Boundary:
  `checked_sub` before UNIX_EPOCH differs from rustc's SystemTime. Frame
  top 13,903, `infer_methodcall` 13,051. Regression
  `duration_systemtime_rest_rustc_parity` = 32767/511 + 2 trap parities.
- **String split_once/rsplit_once option chains, tuple locals and
  unwrap_or (v2.793):** direct `is_some`/`is_none`/`is_some_and`/
  `is_none_or` with `|(a, b)|` tuple closures (lazy on None, `_`
  allowed), annotated `Option<(&str, &str)>` locals, Option-tuple local
  predicates (incl. Some/None literals) and
  `let (a, b) = s.split_once(..).unwrap_or((x, y));`. Helpers
  `split_once_expr_parts`, `split_once_opt_emit`, `split_once_opt_chain`,
  `opt_pred_slots` tuple branch, `check_let_opt` hook,
  `split_once_lettuple` unwrap_or extension. Frame top 13,880,
  `infer_methodcall` 13,051. Regression
  `split_once_opt_chains_locals_rustc_parity` = 16777215/4193791 + 2
  trap parities.
- **Option<String> values for map insert/remove, == None on
  Option<String> (v2.792):** `HashMap`/`BTreeMap<String,String>::remove`/
  `insert` return `Option<String>` in all chains and locals via
  `__opt_String`/`opt_str_chain_parts` (trap on None, lazy closures,
  `== Some/None`, annotated/unannotated locals, single key evaluation, mut
  checks, rustc mutation semantics) with helper `hm_mut_str_opt_parts`.
  The option-comparison None branch now handles `str_opt_chain_src`
  sources before generic call inference, enabling `== None`/`!= None` on
  direct `Option<String>` sources (`get`/`strip_prefix`/`strip_suffix`,
  `Vec<String>::first/last/get`, map-string `get`/`remove`/`insert`).
  Frame unchanged 13,840/13,051. Regression
  `hashmap_string_mut_option_chains_rustc_parity` =
  536870911/1610612736 + 5 trap parities.
- **Map insert/remove option chains, locals and get_mut predicates
  (v2.791):** `m.remove(k)`/`m.insert(k, v)` (HashMap/BTreeMap, scalar
  values) support all Option chain methods (trap on None), annotated and
  unannotated locals, `== Some(v)`/`== None`, with rustc mutation
  semantics, single key evaluation and mut checks. `m.get_mut(k)`
  supports `is_some`/`is_none`/`is_some_and`/`is_none_or`; other chain
  methods give a clear error; `if let Some(v) = m.get_mut(..)` is
  unchanged. Helpers `hm_find_key_tv`, `hm_mut_opt_temp`,
  `hm_get_opt_temp_ex`, `hm_mut_opt_chain`, `get_mut_pred_chain`,
  `try_let_hm_mut_opt`. Frame top 13,840, `infer_methodcall` 13,051.
  Regression `hashmap_insert_remove_option_chains_rustc_parity` =
  2130706432/32767 + 6 trap parities.
- **String::find/rfind option chains and locals (v2.790):**
  `s.find(pat)`/`s.rfind(pat)` (string/char patterns) support all Option
  chain methods: `unwrap`/`expect` (trap on None)/`unwrap_or` (eager)/
  `unwrap_or_default`/`unwrap_or_else` (lazy)/`is_some_and`/`is_none_or`,
  `== Some(k)`/`== None`, annotated `Option<usize>`/`Option<i32>` and
  unannotated locals, `if let Some`/else. Helpers `opt_chain_finish`
  (extracted from vec_opt_chain), `find_opt_chain`, `try_let_find_opt`,
  `check_let_opt` hook. Bugfix: `opt_pred_slots`/`opt_string_pred_slots`
  now save/restore prior pending statements around closure body inference
  so combined `&&` predicates on Option locals are no longer swallowed.
  Frame top 13,760, `infer_methodcall` 13,051. Regression
  `str_find_option_chains_locals_rustc_parity` = 134184959 (26 checks)
  + 4 trap parities.
- **Option<String> container chains (v2.789):**
  `Vec<String>::first()`/`last()`/`get(i)` and
  `HashMap/BTreeMap<String,String>::get(k)` run over the `__opt_String`
  helpers with all Option<String> chain methods: `is_some`/`is_none`/
  `unwrap`/`expect` (trap on None/OOB/missing key)/`unwrap_or` (eager)/
  `unwrap_or_default`/`unwrap_or_else` (lazy)/`is_some_and`/`is_none_or`,
  `== Some("..")`/`!= Some(..)`, `if let Some`/else, annotated and
  unannotated `Option<&str>` locals; `get` evaluates its index once and
  checks bounds without trapping; map get loads via `LoadAt` only in the
  found branch. `== None` on Option<String> sources remains the
  pre-existing boundary. Helpers `str_opt_chain_src`/`opt_str_chain_parts`
  extended; frame unchanged 13,051/13,720. Regression
  `optstr_container_chains_rustc_parity` = 67108863 (26 checks) + 5 traps.
- **HashMap/BTreeMap get option chains (v2.788):**
  `m.get(k)` for scalar values/string keys supports `is_some`/`is_none`/
  `unwrap`/`expect` (trap on missing key)/`unwrap_or` (eager)/
  `unwrap_or_else` (lazy)/`is_some_and`/`is_none_or`, `== Some(&v)`/
  `== None`, annotated `Option<&i32>` locals; keys literal/variable/`&key`.
  `HashMap<String,String>` values remain a boundary. Helper
  `hm_get_opt_temp` via `hm_find`, `vec_opt_chain` map-get detection,
  `opt_method_temp` hook; `str_get0 = str_opt_chain_src` generalises option
  comparison. Frame unchanged 13,051/13,720. Regression
  `hashmap_get_option_chains_rustc_parity` = 2097151 (21 checks) + 4 traps.
- **Vec first/last/get option chains (v2.787):**
  `Vec::first()`/`last()`/`get(i)` (and `VecDeque::get`) support all
  Option chain methods for scalar elements: `expect` (trap on None/OOB),
  `unwrap_or_else` (lazy), `is_some_and`/`is_none_or`, `== Some(&v)`/
  `== None` (with `vec_get0` guard), annotated `Option<&i32>` locals;
  `get` evaluates the index once and checks bounds without trapping.
  `Vec<String>::first/last/get` remains a boundary. Helpers
  `vec_opt_method_temp`/`vec_opt_chain`; frame unchanged 13,051/13,720.
  Regression `vec_first_last_get_rustc_parity` = 1073741823 (30 checks)
  + 5 trap parities.
- **Option<&str> locals for get/strip_prefix/strip_suffix (v2.786):**
  `s.get(range)`, `s.strip_prefix(..)`, `s.strip_suffix(..)` bind as
  annotated (`let o: Option<&str>`) and unannotated locals; view in
  `__opt_String` (4 slots, cap=0) via `opt_str_chain_parts`. All
  Option<String> local methods work (`is_some`/`is_none`/`unwrap`/
  `expect` trap/`unwrap_or` eager/`unwrap_or_default`/`unwrap_or_else`
  lazy/`is_some_and`/`is_none_or` lazy/`if let Some`). Helper
  `try_let_str_opt` + `check_let_opt` hook; frame unchanged 13,051/
  13,720. Regression `str_option_locals_rustc_parity` = 134217727
  (27 checks) + 5 trap parities.
- **Vec/VecDeque/LinkedList/BinaryHeap option method chains (v2.785):**
  Direct `pop`/`pop_front`/`pop_back`/`front`/`back`/`peek` on scalar
  vectors, deques, linked lists and heaps return Option values usable
  with `is_some`/`is_none`/`unwrap`/`expect` (trap on None)/`unwrap_or`
  (eager, default materialised into a slot)/`unwrap_or_default`/
  `unwrap_or_else` (lazy)/`is_some_and`/`is_none_or`, `== Some(..)`/
  `== None`, `if let Some(x) = ...` and annotated `let o: Option<T>`.
  Helpers `vec_opt_method_temp`, `vec_opt_chain`; `opt_method_temp` hook
  and `check_let_opt` tr_hit. Regression
  `vec_deque_heap_option_methods_rustc_parity` = 2147483647 (31 checks)
  + 6 trap parities; frame `infer_methodcall` 13,051, top 13,720.
- **Option<&str> methods for get/strip_prefix/strip_suffix (v2.784):**
  `s.get(range)`, `s.strip_prefix(..)`, `s.strip_suffix(..)` chains
  support `unwrap`/`expect` (trap on None; strip_prefix trap fix),
  `unwrap_or`, `unwrap_or_default`, `unwrap_or_else` (lazy),
  `is_some`/`is_none`, `is_some_and`/`is_none_or`. Helpers
  `str_opt_chain_src`, `str_opt_chain_bool` + existing split helpers on
  `opt_str_chain_parts`. Regression
  `str_get_strip_option_methods_rustc_parity` = 2147483647 + 5 trap
  parities.
- **String into_bytes + Vec<u8> copy fix (v2.783):**
  `String::into_bytes()` works annotated and unannotated for variable,
  field and chain receivers and returns an own heap copy; unannotated
  lets infer `Vec<u8>` for `as_bytes().to_vec()`/`bytes().collect()`/
  `bytes().to_vec()`. Correctness fix: `to_vec()`/`collect()` on
  `bytes()`/`as_bytes()` now copy via `bytes_collect_chain_build`
  instead of returning a view into the string buffer. Regression
  `string_into_bytes_to_vec_rustc_parity` = 32767 (15 checks).
- **chars/bytes next_back + rev terminals (v2.782):**
  `s.chars()`/`s.bytes()` support `next_back()`, `rev().next()`,
  `rev().last()`, `rev().next_back()` (DoubleEnded flip) plus Option
  methods `unwrap`/`expect` (trap on None), `unwrap_or`,
  `unwrap_or_default`, `is_some`/`is_none` and `== Some(x)`. Helper
  `str_chars_opt_chain`; `str_chars_next_expr`/`str_chars_next_parts`
  extended. Regression `chars_bytes_next_back_rev_rustc_parity` = 16777215
  + 3 trap parities.
- **Duration mul/div f64/f32 (v2.781):**
  `Duration::mul_f64`/`div_f64`/`mul_f32`/`div_f32` for variables and
  chains; f32 factors promoted to f64, f64 nanosecond arithmetic with
  +0.5 rounding; traps on negative/NaN/div-zero/overflow. Helper
  `dur_scale`, `is_duration_method`/`duration_method` + `infer_chain`
  hook. Regression `duration_scale_f64_f32_rustc_parity` = 32767 + 4 traps.
- **Instant checked_duration_since direct chains (v2.780):**
  `b.checked_duration_since(a)` directly in chains: `is_some`/`is_none`,
  `unwrap`/`expect` (trap on None), `unwrap_or` (eager),
  `unwrap_or_default`, `unwrap_or_else` (lazy). Helper
  `checked_duration_since_chain` + `infer_chain` hook; receiver and
  argument stored once in i64 slots. Regression
  `instant_checked_duration_since_direct_chain_rustc_parity` = 524287
  + 2 trap parities.
- **Result local is_ok_and/is_err_and (v2.779):**
  `@res` locals support `.is_ok_and(|x| ..)`/`.is_err_and(|e| ..)`;
  predicate only on the matching tag (lazy counter), `|_|` allowed,
  Ok slot `base+1`, Err slot `base+1+ok_slots`, scalar payloads,
  annotated/unannotated lets. Helper `res_pred_slots`; frame
  `infer_methodcall` 13,008 -> 13,031 (big ok). Regression
  `result_local_pred_rustc_parity` = 2097151 (21 checks).
- **Option<String> is_some_and/is_none_or (v2.778):**
  Predicate runs only in the Some branch (None -> false/true), `x` is a
  2-slot string bind (`s.len()`, `==`, `starts_with`/`ends_with`/`contains`),
  `_` allowed. Helpers `opt_string_pred_slots`, `opt_pred_slots`; detection
  via `enum_is_opt_string`/`enum_name_idx`. Frame reduction:
  `infer_methodcall` 13,205 -> 13,008 locals (big ok). Regression
  `option_string_pred_rustc_parity` = 131071 (17 checks).
- **split next_back and rsplit_terminator char (v2.777):**
  `.next_back()` on the six DoubleEnded families (split/lines/
  split_whitespace/rsplit/split_terminator/rsplit_terminator) as alias
  for the last yielded element (leftmost for rsplit/rsplit_terminator);
  rustc supports only char/whitespace patterns. Also adds
  `rsplit_terminator` to `parser::map_char_pattern_args`. Regression
  `split_next_back_rustc_parity` = 65535 + 2 traps.
- **Instant duration_since direct chains (v2.776):**
  `b.duration_since(a)` works directly in expressions and chains
  (`.as_millis()`, `.as_secs()`, `.is_zero()`, checked_sub chain) with
  Instant saturation; `duration_since` is in `is_duration_method` and
  `duration_method` delegates to `inst_sat_duration_since`. Existing
  let/if-let/SystemTime Result chains unchanged. Regression
  `instant_duration_since_direct_chain_rustc_parity` = 511 + trap parity.
- **split next/last closures (v2.775):**
  `split`/`lines`/`split_whitespace` chains support lazy
  `.unwrap_or_else(|| fallback)` (body pendings only in the None branch)
  and `.is_some_and`/`.is_none_or` (predicate only on Some; None ->
  false/true; `x` as 2-slot string bind filled only in the then branch).
  Helpers `split_chain_or_else_slots`, `split_chain_pred_slots`.
  Regression `split_next_last_closures_rustc_parity` = 262143.
- **Duration abs_diff (v2.774):**
  `Duration::abs_diff` yields |a-b| as a Duration (no panic) for
  variables, Duration parameters and chains (incl. `.abs_diff().as_millis()`)
  via helper `dur_abs_diff`, `is_duration_method`/`duration_method` and
  the `infer_chain` hook. Regression `duration_abs_diff_rustc_parity` = 255.
- **split next/last unwrap (v2.773):**
  `split`/`lines`/`split_whitespace` `.next()/.last()` chains support
  `.unwrap()`/`.expect(msg)` (trap on None), `.unwrap_or(default)` (eager)
  and `.unwrap_or_default()` (empty). Helpers `split_chain_unwrap_slots`,
  `split_chain_or_slots`; `str_slots`/`str_unwrap_default_slots`/
  `is_str_operand` extended. Regression
  `split_next_last_unwrap_rustc_parity` = 4095 + 2 trap parities.
- **Instant saturating_duration_since (v2.772):**
  `Instant::saturating_duration_since(other)` saturates to 0 (equality -> 0)
  for lets (annotated/unannotated), direct calls, chains and the now()
  chain; helper `inst_sat_duration_since` called from `duration_method`
  (frame-neutral, keeps `infer_methodcall` at 13,205 locals — a direct
  hook there failed the browser big sample at 13,230). Regression
  `instant_saturating_duration_since_rustc_parity` = 4095.
- **Duration saturating_sub fix (v2.771):**
  `Duration::saturating_sub` now clamps negative differences to 0
  (`dur_saturating_sub`: `If(diff < 0, 0, diff)`) for let-marked Duration
  variables and Duration expressions (chain hook via `dur_expr_like`);
  the generic i64 `saturating_sub` is unchanged. Duration parameters carry
  no marker (boundary). Regression
  `duration_saturating_sub_rustc_parity` = 511.
- **Option<String>::map (v2.770):**
  `Option<String>::map(|s| ..)` for string-preserving closures
  (identity, format!, trim+to_string, to_uppercase, clone, String::from,
  replace, repeat, chained maps) via the `__opt_String` branch in
  `option_closure_make` (3-slot result, 2-slot closure bind on
  `rbase+1`, `str_slots` body, empty string on None). Type-changing map
  remains a boundary. Regression `option_string_map_rustc_parity` = 1023.
- **Instant checked_duration_since (v2.769):**
  `Instant::checked_duration_since` as an Option<i64> local (Some when
  `recv >= arg`, including `Some(0)`; None otherwise) plus `if let
  Some(x)` for method-call/chain receivers; Option methods incl. the
  `unwrap` trap. Implementation: `try_let_checked_duration_since` and
  the `Some` variant in `iflet_duration_since`. Boundary: methods
  directly on the call (use a local). Regression
  `instant_checked_duration_since_rustc_parity` = 1887 + trap.
- **Option scalar unwrap_or_default (v2.768):**
  `Option<i32/i64/bool/f32/f64/char>::unwrap_or_default()` via
  `opt_scalar_unwrap_or_default` (payload on Some, type default on None);
  the eight inline `starts_with("__opt_")` checks in `infer_methodcall`
  are now a single `is_opt` flag, lowering its frame from 13,543 to
  13,205 locals (browser big sample stack fix). Regression
  `option_scalar_unwrap_or_default_rustc_parity` = 32767.
- **from_utf8 is_err_and (v2.767):**
  `String::from_utf8`/`str::from_utf8` results support
  `is_err_and(|_| predicate)` — the predicate runs only in the Err branch
  (named params bound as dummy i32; FromUtf8Error methods remain a
  boundary). Regression `from_utf8_is_err_and_rustc_parity` = 255.
- **from_utf8 is_ok_and (v2.766):**
  `String::from_utf8`/`str::from_utf8` results support
  `is_ok_and(|s| predicate)` — the predicate runs only in the Ok branch,
  one parameter (`s` string bind or `_`), bool body. Regression
  `from_utf8_is_ok_and_rustc_parity` = 511. `is_err_and` remains a
  boundary (FromUtf8Error payload).
- **from_utf8 unwrap_or_else (v2.765):**
  lazy fallback for `String::from_utf8`/`str::from_utf8` results
  (closure + pendings only in the Err branch), annotated and unannotated
  lets, `|_|`/`|e|` closures. Regression
  `from_utf8_unwrap_or_else_rustc_parity` = 511.
- **ASCII classification (v2.764):**
  `is_ascii_hexdigit`, `is_ascii_punctuation`, `is_ascii_graphic` and
  `is_ascii_control` (ASCII Cc without 0x80-0x9F) as constant fold plus
  runtime predicate branches, including `s.chars()` loops. Regression
  `ascii_classification_rustc_parity` = 255/2047/255/3/7.
- **duration_since defaults (v2.763):**
  `unwrap_or_default` (ZERO on Err), `unwrap_or` (eager) and
  `unwrap_or_else` (lazy, closure + pendings only in the Err branch) on
  `SystemTime::duration_since` results via
  `duration_since_chain_defaults` (out params) and an `infer_chain` hook.
  Regression `duration_since_defaults_rustc_parity` = 511.
- **ASCII case compare (v2.762):**
  `str::eq_ignore_ascii_case` (byte-wise with length equality, only A-Z
  folded, punctuation distinct) and `char::eq_ignore_ascii_case`
  (via `char_lower_expr`); `char_lower_expr` sits after the TExpr
  definition (selfhost brace-variant ordering fix). Chain/call/field
  receivers remain boundaries. Regression
  `ascii_case_compare_rustc_parity` = 255/63.
- **Instant duration_since and sleep mock (v2.761):**
  `thread::sleep` is a deterministic mock no-op; `Instant::duration_since`
  yields a Duration i64 with rustc-1.100 saturating semantics (0 when the
  other instant is later), tracked via `\u{1}inst:` markers and +/-
  propagation; SystemTime `.unwrap()` traps on `recv < arg`. Regression
  `instant_elapsed_and_sleep_rustc_parity` = 63.
- **from_utf8 match (v2.760):**
  `match String::from_utf8(vec)` with Ok(s)/Err(_) arms via
  `match_from_utf8` (utf8_bytes_loc + utf8_validate, string bind in the
  Ok arm, only `_` for Err, statement and value arms). Regression
  `from_utf8_match_rustc_parity` = 57 + trap.
- **Path/Vec join expressions (v2.759):**
  `Path::join` as expression/unannotated let/chain via is_str_operand +
  is_path_expr (plus guard in check_let_unnannotated against
  try_let_option/result pre-inference), also covering unannotated
  `Vec<String>::join` lets. Regression
  `path_and_vec_join_expressions_rustc_parity` = 127.
- **Option string tuple literals (v2.758):**
  annotated `let o: Option<(String,String)> = Some((a,b));`/`None` with
  is_some/is_none + `if let Some((k,v)) = o`; fix in opt_tuple_values
  (string elements via str_slots instead of infer(Var)). Regression
  `option_string_tuple_literal_rustc_parity` = 108.
- **Option<String> methods (v2.757):**
  unwrap_or_default, unwrap_or (eager), unwrap_or_else (lazy, pendings in
  the None branch), unwrap/expect (traps) on `__opt_String` locals via a
  str_slots branch; filters in check_let_str_fill/is_str_operand plus a
  guard in check_let_unnannotated against try_let_option pre-inference.
  Regression `option_string_methods_rustc_parity` = 511 + 2 traps.
- **split_once option locals (v2.756):**
  `let r = s.split_once(pat);` as Option local built by
  `try_let_split_once_opt` (`__opt_@tup(String,String)` from
  str_find_scan + str_slots, pattern helper, receivers variable/field/
  chain), enabling is_some/is_none and `if let Some((k,v)) = r`;
  boundaries: unwrap on the tuple option, match on the local. Regression
  `split_once_option_local_rustc_parity` = 447.
- **env args rest forms (v2.755):**
  `for a in env::args()` (empty loop via synthetic empty Vec<String>),
  annotated `env::args().collect()` (empty Vec) and annotated
  `env::args().next()/nth(0)` (None option) as empty-args mock;
  boundaries: unannotated next lets, unwrap_or_default on Option<String>,
  args_os. Regression `env_args_rest_forms_rustc_parity` = 255 (mask
  checks true under both rustc and the mock).
- **char to_digit (v2.754):**
  `char::to_digit(radix)` as an Option value via `opt_method_temp`
  (tag + value, `char_digit_value_slot`), enabling unwrap_or/is_some/
  is_none/unwrap/expect with radix and None traps. Regression
  `char_to_digit_rustc_parity` = 1023 + 3 traps.
- **env current_dir (v2.753):**
  deterministic `Ok("")` mock: is_ok/is_err, unwrap/expect, unwrap_or*,
  unwrap_or_else (Ok value without default/closure), path marker for
  ends_with/with_extension; the old is_env_fn Err branch was switched to
  Ok and the existing env/io test updated. Regression
  `env_current_dir_standard_forms_rustc_parity` = 511 (mask checks true
  under both rustc and the mock). Boundary: `if let Ok`/`match Ok/Err`.
- **Path extension (v2.752):**
  `Path::extension()` unwrap/expect forms with exact component semantics
  via the fourth generated helper `__wrs_path_extension_off`
  (`file.` -> empty, `..hidden` -> hidden, `.hidden.txt` -> txt, case
  preserved); `str_path_part_slots` picks the helper by kind. Regression
  `path_extension_unwrap_rustc_parity` = 255 + 2 traps.
- **char is_digit/is_control (v2.751):**
  `char::is_digit(radix)` with runtime radix (ASCII digits 0-9/a-z/A-Z,
  radix outside 2..=36 traps) and `char::is_control` (Cc ranges, also
  constant-folded); `to_digit` and literal receivers remain boundaries.
  Regression `char_is_digit_and_control_rustc_parity` = 1007 + 2 traps.
- **Path file_name/file_stem/parent (v2.750):**
  unwrap/expect forms with exact component semantics via three generated
  helpers (`__wrs_path_file_name_off`, `__wrs_path_file_stem_len`,
  `__wrs_path_parent_len`), `str_path_part_slots` + `is_path_expr`
  propagation for `parent().unwrap()`. Regression
  `path_file_parts_rustc_parity` = 8191 + 3 traps.
- **split_once let-tuples and insert expressions (v2.749):**
  `let (k, v) = s.split_once(pat).unwrap();` (receiver variable/field,
  char/String/as_str patterns, unwrap/expect, trap on None, views;
  rsplit_once via rfind) and `Option::insert` as an expression (always
  setting, eager). Regression
  `split_once_tuple_and_option_insert_rustc_parity` = 2047 + 2 traps.
- **Path::read_dir alias (v2.748):**
  `Path::read_dir()` maps to `fs::read_dir` (check_let_vec synthesizes
  the call; variable and chain receivers, annotated Vec<String>). Subset
  extension: file names without prefix, missing -> empty, no
  subdirectories. rustc mask oracle 15 + extension check.
- **get_or_insert expressions (v2.747):**
  `get_or_insert(v)`/`get_or_insert_with(|| v)` as expressions (payload
  slot value, `*` no-op; mutation If(tag==0)); eager argument vs lazy
  closure body, matching rustc. Regression
  `option_get_or_insert_with_expression_rustc_parity` = 255 + trap.
- **Instant time measurement (v2.746):**
  `Instant::now()` (frozen-clock i64), `elapsed()` chains and value form,
  Instant arithmetic/differences/comparisons via the i64/Duration
  representation (1500/2000 ms exact); boundary:
  `instant.duration_since` still uses the SystemTime Result path.
  Regression `instant_elapsed_subset_rustc_parity` = 511.
- **SystemTime elapsed/chains (v2.745):**
  `now.elapsed().is_ok()/is_err()/unwrap()` in chains (also on
  `SystemTime::now()` calls; unwrap -> Duration 0 with follow-up `as_*`),
  plus `duration_since(..).is_ok()/is_err()` as a chain on calls
  (rv >= av). Mock clock at the epoch; oracle checks are true under both
  rustc and the mock. Regression
  `systemtime_elapsed_chains_rustc_parity` = 32767.
- **Option mutators replace/insert/get_or_insert (v2.744):**
  unannotated `let old = a.replace(v);` (synthetic let via the take route)
  plus statement forms `a.take()/replace(v)/insert(v)/get_or_insert(v)`
  (new hook at the top of check_stmt1_expr; eager argument, mutability
  enforced, scalar payloads). Regression
  `option_replace_insert_mutators_rustc_parity` = 2047 + 2 traps.
- **Option zip with tuple payload (v2.743):**
  `option_zip_make` (scalar payloads, eager argument, 3-slot enum
  `__opt_@tup(T,U)`, mixed types for Option-variable arguments, inline
  Some takes the receiver type); wired into try_let_option + check_let_opt
  with string marker comparison. Regression `option_zip_rustc_parity` =
  79 + trap.
- **Option filter and is_some_and on locals (v2.742):**
  `option_filter_make` (closure by-value, bool predicate, lazy on None,
  2-slot result) plus `is_some_and`/`is_none_or` in the Option-variable
  MethodCall dispatch (bool, closure only in the Some branch); shared
  source uses `*x` closures for rustc parity (&T). Regression
  `option_filter_is_some_and_rustc_parity` = 16388 + 2 traps + lazy.
- **Option xor on locals (v2.741):**
  `option_xor_make` (scalar payloads, argument eager, nested 3-way If:
  Some/None -> receiver, None/Some -> argument, else None; dispatcher
  option_or_and_xor_make), wired into try_let_option + check_let_opt;
  zip/String/custom remain boundaries. Regression
  `option_xor_rustc_parity` = 2050 + trap.
- **Option or/and on locals (v2.740):**
  `option_and_or_make` (scalar payloads, argument eager in bs0/bs1 before
  the If; or = Some-passthrough else argument, and = argument on Some else
  None), wired into try_let_option + check_let_opt; xor/zip/String/custom
  remain boundaries. Regression `option_or_and_rustc_parity` = 16383 +
  2 traps.
- **Result::ok/err as Option locals (v2.739):**
  `let o = f(..).ok();` / `.err()` (and annotated) via
  `result_ok_err_make` (CallStore [tag,ok,err], 2-slot Option, payload
  from fn_ret_* metadata, one-sided unit payloads); direct chains remain
  a boundary. Regression `result_ok_err_option_rustc_parity` = 65535.
- **Option map/and_then/or_else on locals (v2.738):**
  `option_closure_make` (scalar payloads, If tag==1; and_then/or_else
  via option_field_values; or_else Some-passthrough, lazy), wired into
  try_let_option + check_let_opt; string/custom payloads and if-bodies
  are boundaries. Regression
  `option_map_and_then_or_else_rustc_parity` = 4095 + trap.
- **String::split_at (v2.737):**
  `let (a, b) = s.split_at(i);` for string variables/fields (guard
  0<=i<=len traps, views, `_` names; byte semantics, non-ASCII
  boundaries unchecked). Regression `string_split_at_rustc_parity` =
  2047 + trap.
- **Path::strip_prefix component semantics (v2.736):**
  `strip_prefix(base).unwrap()`/`.expect(msg)` return the component
  remainder (`__wrs_path_strip_prefix_off` + `__wrs_path_trim_end`);
  Err traps like rustc. Regression
  `path_strip_prefix_component_rustc_parity` = 1073741823 + 2 traps.
- **Path::starts_with component semantics (v2.735):**
  generated helper `__wrs_path_starts_with` (forward comparison,
  slash/`.` normalization, CurDir only leading, `..` normal, empty
  pattern true, absolute/relative patterns require the same root
  status). Regression `path_starts_with_component_rustc_parity` =
  1073741823.
- **Path::ends_with component semantics (v2.734):**
  generated helper `__wrs_path_ends_with` (component-wise, `./..`
  handling, absolute patterns only against a fully consumed base), path
  marker from `Path::new`/`PathBuf::new` propagated through
  with_extension/with_file_name/to_path_buf; strings keep string
  semantics, `starts_with` remains string (boundary). Regression
  `path_ends_with_component_rustc_parity` = 1073741886.
- **fs::write bytes (v2.733):**
  `fs::write(p, &v)`/`fs::write(p, v)` accept `Vec<u8>` (vec_ref, U8 only,
  Vec fields too); content is copied into the VFS, mutation after the
  write is isolated; vec! literals >127, bytes().collect() and the
  fs::read roundtrip work. Regression `fs_write_bytes_rustc_parity` = 1023.
- **Path::with_file_name and to_path_buf (v2.732):**
  `with_file_name` (trailing slashes, last component incl. empty,
  root/parent/dotdot cases) and `to_path_buf` (identity);
  with_extension/with_file_name/to_path_buf are also recognized in
  unannotated lets, and to_string_lossy/to_owned/into_owned/as_os_str/
  to_str are exempted from the Option heuristic. Regression
  `path_with_file_name_and_to_path_buf_rustc_parity` = 32767.
- **Path convenience methods and metadata results (v2.731):**
  `p.exists()`/`p.is_file()`/`p.is_dir()` (variables and chains),
  `p.metadata()` in `match`/`if let Ok(m)`, `fs::metadata(p).is_ok()`/
  `.is_err()`; metadata bindings stay in the existing branch. Inline
  chains in `if let` remain a parser boundary. Regression
  `path_metadata_methods_rustc_parity` = 4095 (rustc-verified).
- **fs::read bytes (v2.730):**
  `fs::read` returns the VFS content as `Vec<u8>`; `.unwrap()`/`.expect(msg)`
  trap on a missing file, `.unwrap_or_default()` is empty, the annotated
  direct form is a subset extension; content is copied (alloc + MemCopy,
  cap = len). Regression `fs_read_bytes_rustc_parity` = 255 plus trap
  parity (rustc exit 101) and extension 0/7.
- **fs::read_to_string result methods (v2.729):**
  `.unwrap()`/`.expect(msg)` trap on a missing file, `.unwrap_or(default)`
  is eager, `.is_ok()`/`.is_err()` return bool (negation, `let`,
  conditions); helpers `fs_read_to_string_parts`/`fs_read_to_string_found`;
  regression `fs_read_to_string_result_methods_rustc_parity` = 1023 plus
  trap parity (rustc exit 101 / WASM trap).
- **fs::read_to_string result forms (v2.728):**
  `match Ok(v)/Err(_)` binds the VFS content as a String (LoadAt 12/16;
  `Ok(_)`/`Err(_)`/`_` allowed), string-valued matches via
  `str_fs_read_match_slots`, `unwrap_or_default()`, and `if let
  Ok(v)`/`if let Err(e)`; the VFS scan stays before the `if`. The old
  boundary test became positive; regression
  `fs_read_to_string_forms_rustc_parity` = 1023 (rustc-verified).
- **for matches (v2.727):**\n  `for x in s.matches(pat)` (non-overlapping collector,\n  forward index loop; empty pattern traps); regression\n  `for_matches_rustc_parity` = 8191 (rustc-verified).\n- **for splitn (v2.726):**\n  `for x in s.splitn(n, sep)` (forward limit, rest segment,\n  dynamic usize n; `continue` rejected); regression\n  `for_splitn_rustc_parity` = 16383 (rustc-verified).\n- **for rsplit_terminator (v2.725):**\n  `for x in s.rsplit_terminator(sep)` (forward terminator vec\n  iterated backwards; `continue` rejected); regression\n  `for_rsplit_terminator_rustc_parity` = 4079 (rustc-verified).\n- **float exp precision <1e-4 (v2.724):**\n  `{:.p}e`/`{:.p}E` for |x| < 1e-4 via `__wrs_precsmall`\n  (exact digits, half-to-even, carry, subnormals included);\n  regression `float_exp_precision_small_magnitude_rustc_parity`\n  (108 checks).\n- **small floats <1e-4 + lexer exact negative exponents (v2.723):**\n  `{}`/`{:?}`/`{:e}` for |x| < 1e-4 via generated\n  `__wrs_dbgsmall` (exact big-int expansion, shortest search with\n  half-even, asymmetric power-of-two interval, f32 2^28 interval);\n  lexer `dec_float_neg` for exact negative decimal exponents\n  (40k random literals == from_str); regression\n  `float_small_magnitude_rustc_parity` (67 checks).\n- **String to_owned (v2.722):** `String::to_owned()` as identity in
  comparisons/lets/push_str/format/fields/chains (unannotated `let u
  = s.to_owned()` remains a boundary); regression
  `string_to_owned_identity_rustc_parity` = 767 (rustc-verified).
- **env unwrap_or_default (v2.721):** `env::var(k).unwrap_or_default()`
  as static empty string (wasm env empty); regression
  `env_var_unwrap_or_default_rustc_parity` = 255 (rustc-verified).
- **{:.p} any magnitude + lexer exact exponents (v2.720):**
  `format!("{:.p}", x)` for any finite magnitude (Vec<u64> limbs);
  lexer `dec_float_pos` gives rustc-exact decimal exponents (big-int,
  round-to-nearest-even); regression
  `float_fmt_precision_big_magnitude_rustc_parity` = 511
  (rustc-verified).
- **{:.p} >= 1e22 (v2.719):** `format!("{:.p}", x)` for magnitudes
  >= 1e22 via generated `__wrs_fmt_big` (exact f64 digits; String ABI
  3 slots; trap from 1e23); regression
  `float_fmt_precision_1e22_rustc_parity` = 16383 (rustc-verified).
- **float display < 1e23 (v2.718):** `{}`/`{:?}`/`{:e}` for
  magnitudes up to <1e23 (guards raised 1e22 -> 1e23; `>=1e23` traps,
  `{:.p}` keeps 1e22); regression
  `float_display_magnitude_1e22_rustc_parity` = 8191 (rustc-verified).
- **Vec join compare (v2.717):** `v.join(sep)` in string comparisons
  (`==`, `!=`, `.len()`, `push_str`); is_str_operand extended for
  Vec-Str receivers; regression `vec_join_compare_rustc_parity` = 1023
  (rustc-verified).
- **for rsplit (v2.716):** `for x in s.rsplit(sep)` (temp vec via
  str_rsplit_collect + index loop, back-to-front order; `continue`
  rejected); regression `for_rsplit_rustc_parity` = 255
  (rustc-verified).
- **matches next/last/nth (v2.715):** `s.matches(pat).next()/last()/
  nth(k)` as `Option<&str>` (non-overlapping str_eq collector);
  regression `str_matches_next_last_nth_rustc_parity` = 32767
  (rustc-verified).
- **Vec iter position compare (v2.714):**
  `v.iter().position/rposition(pred) == Some(k)`/`!=`/`== None`
  (2-slot temp via analyze_iter_position + emit_position_scan);
  regression `vec_iter_position_compare_rustc_parity` = 8191
  (rustc-verified).
- **chars/bytes rev position (v2.713):**
  `s.chars()/bytes().rev().position(pred)` as `Option<usize>`
  (backward scan, found = len-1-i; `rposition` on `Rev<Chars>`
  rejected); regression `chars_rev_position_rustc_parity` = 15871
  (rustc-verified).
- **rsplit_terminator next/last/nth (v2.712):**
  `s.rsplit_terminator(sep).next()/last()/nth(k)` as `Option<&str>`
  (forward terminator vec, mirrored); regression
  `str_rsplit_terminator_next_last_nth_rustc_parity` = 30719
  (rustc-verified).
- **rsplit next/last/nth (v2.711):** `s.rsplit(sep).next()/last()/
  nth(k)` as `Option<&str>` (reversed temp vec); regression
  `str_rsplit_next_last_nth_rustc_parity` = 32767 (rustc-verified).
- **lines/split nth (v2.710):** `s.lines()/split_whitespace()/
  split_terminator(sep).nth(k)` as `Option<&str>` (temp vec per
  mode); regression `str_lines_split_nth_rustc_parity` = 16383
  (rustc-verified).
- **split nth (v2.709):** `s.split(sep).nth(k)` as `Option<&str>`
  (temp vec, dynamic k); regression `str_split_nth_rustc_parity` =
  4095 (rustc-verified).
- **splitn/rsplitn next/last (v2.708):** `s.splitn/rsplitn(n, sep)
  .next()/last()` as `Option<&str>` (temp vec, limit slot);
  regression `str_splitn_rsplitn_next_last_rustc_parity` = 4095
  (rustc-verified).
- **bytes rposition (v2.707):** `s.bytes().rposition(pred)` as
  `Option<usize>` (reverse scan; `chars().rposition` rejected, rustc
  has no `ExactSizeIterator` on `Chars`); regression
  `bytes_rposition_rustc_parity` = 1023 (rustc-verified).
- **chars/bytes position (v2.706):** `s.chars()/bytes().position(pred)`
  as `Option<usize>` (byte scan, tag/found); regression
  `chars_bytes_position_rustc_parity` = 1023 (rustc-verified).
- **split_terminator next/last (v2.705):** `s.split_terminator(sep)
  .next()/last()` as `Option<&str>` (temp vec, trailing separator
  dropped); regression `str_split_terminator_next_last_rustc_parity`
  = 3903 (rustc-verified).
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
- Fixpoint **27,829,960 B / 81.9 s** release profile (c2==c3, c1 27,830,644);
  selfhost `whole` **27,824,987 B**; dist **27,830,644 B**
  (SHA `1d5d8482…`).
- Guest **228/1098/1444 MiB**, reserve **~604 MiB** (budget 2 GiB).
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
