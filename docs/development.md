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

## Current state (v2.909)

- 1145 tests (gate), rust100+apps **454/454** (405 rust100 + 49 apps),
  CLI E2E **56/56**, corpus **469/469** (t0 297, t1 98, t2 59, t3 15),
  compile-fail 157.
- Apps runner **50/50** (49 corpus apps + internal regression `app_matrix_nested`
  from `apps/red/`, green); oracle **276** (212 green / 0 red /
  32 rejected / 32 extension); security **480 cases / 474 PASS /
  0 FINDING / 6 INFO** (strict green).
- Prep **294 expected** (269/5/20); T3 vendor **114 cases** (114 green,
  0 open); J2 std **159/159** (4 open).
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
- Fixpoint **24,988,267 B / 74.1 s** release profile (c2==c3, c1 24,988,943);
  selfhost `whole` **24,983,286 B**; dist **24,988,943 B**
  (SHA `f953a87c…`).
- Guest **974/1293 MiB**, reserve **~755 MiB** (budget 2 GiB).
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
