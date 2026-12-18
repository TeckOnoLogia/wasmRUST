# Release Notes and Migration

**As of:** v2.909 (2026-12-18, incl. Debug width/alignment/fill/sign/zero/precision propagation for derived types/containers and custom Debug impls (D3), speed checkpoint (FnCx 315→198 slots, module 24.87 MB, release fixpoint 70.6 s, guest peak 1,287 MiB, reserve 761 MiB), float exponent precision 16–256 with exact rounding, float precision 17–256, signed exponent literal helper detection, string-match guards with side effects/pending expressions, unannotated struct `if` expressions, method privacy (private methods associated functions rejected across modules), struct-`if` with diverging branches (return/panic!/unreachable!/else-if), memory checkpoint: parser token/source copies, guest peak 1,594 → 1,428 MiB, incl. `addr_of!`/`addr_of_mut!` on Vec element fields, Vec/field-Vec indices, field places, nested `offset_of!`, `transmute` turbofish source literals, custom struct/enum + String elements in unannotated tuple `if` expressions, tuple target assignments on `Vec<Struct/Enum>` elements, deeper tuple target paths (multi-field chains after index and double indices), direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`), tuple target assignments on nested field chains and field-vec indices, `split_at` Vec annotations `(&[T], &[T])`, custom struct/enum elements in unannotated tuple `if` expressions, custom struct/enum elements in tuple locals and destructuring, tuple target assignments on struct fields and Vec indices (`(p.x, p.y) = ...`, `(v[0], v[1]) = ...`), literal `Some(..)`/`None` scrutinees in `match`/`if let` with a block-init pending fix, unannotated tuple `if` expressions with mixed default/suffix literals, guards and `panic!`/`unreachable!` arm values in string-valued matches, unannotated tuple locals from `?` (`let t = mkq(n)?; let (a, b) = t;`, `t.0`/`t.1`, String/mixed tuples), tuple-pattern type annotations with `?`/`split_once`/`split_at` init (`let (a, b): (i32, i32) = mkq(n)?;`), `match` on `Option<Enum>` variables with inner enum patterns and bindings (`Some(E::A(v))`, `Some(F::Y(y))`), tuple target assignments `(a, b) = ...` (swap, `&mut` calls, String tuples, `_` placeholders), string-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings, tuple `if` expressions in lets, destructuring and field access, unannotated empty `Vec::new()`/`vec![]` element-type inference from later `push`, string concatenation with `+`/`+=` on variables, fields and Vec elements, string operations and comparisons on field results of chains (`mks(n).0.len()`, `==`, `starts_with`), tuple-pattern type annotations `let (a, b): (i32, i32) = ...`, tuple-local destructuring `let (a, b) = t`, tuple field .0/.1 on chain expressions and unannotated tuple lets from calls, unannotated vec! lets and Vec clone() aliases, String assignment s = <map_or/unwrap_or/String methods> and clone() chains, String-returning Option<Struct>/Option<String> map_or/map_or_else, call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains, Option<Struct>/Option<Enum> map_or/map_or_else, field access on chain expressions, raw pointer methods on chain receivers, Instant::checked_duration_since match guards and Option<Duration> lets, matches! guards on SystemTime::duration_since/elapsed, match guards on SystemTime::duration_since/elapsed, custom Option<Struct>/<Enum> adapter chains and clone() receivers, raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq, for loops over filter+rev+enumerate/step_by, inline/unannotated Option<Struct>::and_then with conditional bodies, for loops over filter+rev+take/skip bounds, Option<E>::map with match over payload enum literals and enum value matches, inline if-let on var-rooted Option map/filter->map chains, Option<String>::zip with clone/some-literal arguments, Option<Struct>/<Enum> block-body closures, chain unwrap lets and is_some_and/is_none_or predicates, Option<Struct>/<Enum> map/and_then struct/enum literals and clone() terminal chains, option-returning call adapters map/filter/unwrap/comparison, Option<T>::clone and Option<Struct>/<Enum>::zip, Option<Struct> parameters in free functions, methods and mut params with call arguments, Option<Struct>/Option<Enum> logical adapters or/or_else/and/xor, split_once/rsplit_once map/filter chains, for pipeline map/filter over Vec<Named> struct/enum elements, Option<Struct>/Option<Enum> rest with unwrap_or_else, Option<Enum>::unwrap_or/unwrap_or_default and and_then if/match/block bodies, Option<Struct> adapter rest with inline filter().map() chains, and_then String/None and Option<Enum>::unwrap/expect, Option<Struct>/Option<Enum> adapters with unwrap/expect/unwrap_or/unwrap_or_default, map, filter and and_then, for pipeline filter with take/skip/enumerate/step_by, for iterator pipeline with multiple skip/take and map with skip/take/enumerate, if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied(), Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain, for iterator pipeline with enumerate/rev/skip/take in correct order, String::trim_end_matches with String patterns, for loops over rev().take()/skip(), skip()/take() inside rev() in collect and sum/count, skip()/take() at arbitrary positions in Vec iterator chains, Vec iterator adapter chains with more than 2 adapters, rev() between Vec iterator adapters in collect and sum/count, Vec<String> enumerate().map(..).collect() with String target, Vec<String> enumerate().sum/count with String elements, Vec iterator enumerate().map/filter().sum/count, Vec iterator enumerate().rev() collect, Vec iterator enumerate().map/filter().collect(), Option copied/cloned on Vec/field/map lookups, Option-valued if bodies in option adapters, string-option and_then with Option<scalar> results, String-option map with scalar results, Option<String>/Option<&str> locals as source for string-option adapters, Option<&str> lookup adapters filter/or/and/xor/or_else/and_then, Option local adapters in expression position and closure parameter shadowing, Option scalar adapters filter/or/and/xor/or_else/and_then on Vec lookups, scalar Option map/map_or/map_or_else on Vec lookups and unannotated Option lets, String::push non-char diagnostic and SystemTime::elapsed Result forms, scalar field Vec lookups/pop and push_back/push_front, Result-match for SystemTime::duration_since Ok/Err, field Vec<String> push_back/push_front via emit_str_vec_push, field Vec<String> lookups first/last/get/pop with map/predicates/discard, Option<String> lookup map and is_some_and/is_none_or predicates, VecDeque/LinkedList<String> push_back/push_front and front/back Option<String>, Vec<String>::pop for if-let/annotated+unannotated lets/comparisons/chains/discard, SystemTime duration_since Err path with e.duration() and expect chain, Option discard for peek/front/back/first/last on BinaryHeap/VecDeque/LinkedList/Vec, Vec pop discard statements and `let _ =` for Vec/VecDeque/LinkedList/BinaryHeap, wildcard let `let _ =` for mutating String/Vec methods and String pop, pop closure adapters is_some_and/is_none_or/unwrap_or_default/unwrap_or_else on String vars/fields, field pop chain methods without frame growth, trim_start_matches string patterns, String::clear and String::pop statements/field options, String field method round 2 (split_once/rsplit_once field if-let, mutating string field methods, rustc truncate no-op), String field methods and field option chains, Option<String> local comparisons and string chain methods, Path expression chains, PathBuf::new/as_path and path helper injection, Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH, String split_once/rsplit_once option chains, tuple locals and unwrap_or let-tuples, Option<String> values for map insert/remove and == None on Option<String> sources, HashMap/BTreeMap insert/remove option chains, locals and get_mut predicates, String::find/rfind option chains and locals, Option<String> container chains (Vec<String>/Map-String), HashMap/BTreeMap get option chains, Vec first/last/get option chains, Option<&str> locals for get/strip_prefix/strip_suffix, Vec/VecDeque/LinkedList/BinaryHeap Option method chains, Option<&str> methods for get/strip_prefix/strip_suffix,\nString into_bytes + Vec<u8> copy fix,\nchars/bytes next_back + rev terminals,\nDuration mul/div f64/f32,\nInstant checked_duration_since direct chains,\nResult local is_ok_and/is_err_and,\nOption<String> is_some_and/is_none_or,\nsplit next_back + rsplit_terminator char,\nInstant duration_since direct chains,\nsplit next/last closures,\nDuration abs_diff,\nsplit next/last unwrap,\nInstant saturating_duration_since,\nDuration saturating_sub fix,\nOption<String>::map,\nInstant checked_duration_since,\nOption scalar unwrap_or_default,\nfrom_utf8 is_err_and,\nfrom_utf8 is_ok_and,\nfrom_utf8 unwrap_or_else,\nASCII classification,\nduration_since defaults,\nASCII case compare,\nInstant duration_since and sleep mock,\nfrom_utf8 match,
Path/Vec join expressions,
Option string tuple literals,
Option<String> methods,
split_once option locals,
env args rest forms,
char to_digit,
env current_dir,
Path extension,
char is_digit/is_control,
Path file_name/file_stem/parent,
split_once let-tuples,
Path::read_dir alias,
get_or_insert expressions,
Instant elapsed subset,
SystemTime elapsed/chains,
Option replace/insert/get_or_insert,
Option zip,
Option filter/is_some_and,
Option xor,
Option or/and,
Result ok/err,
Option map/and_then/or_else,
String::split_at,
Path::strip_prefix component semantics,
Path::starts_with component semantics,
Path::ends_with component semantics,
fs::write bytes,
Path::with_file_name + to_path_buf,
Path convenience methods,
fs::read bytes,
fs::read_to_string result methods,
fs::read_to_string result forms,
for matches,
for splitn,
for rsplit_terminator,
float exp precision <1e-4,
small floats <1e-4 + lexer exact negative exponents,
String to_owned,
env unwrap_or_default,
{:.p} any magnitude + lexer exact exponents,
{:.p} >= 1e22,
float display < 1e23,
Vec join compare,
for rsplit,
matches next/last/nth,
Vec iter position compare,
chars/bytes rev position,
rsplit_terminator next/last/nth,
rsplit next/last/nth,
lines/split nth,
split nth,
splitn/rsplitn next/last,
bytes rposition,
chars/bytes position,
split_terminator next/last,
split_whitespace next/last,
lines next/last option,
split next/last option,
rev/enumerate+skip/take count,
bytes nth option,
next/last is_some/is_none,
to_degrees/to_radians,
find/rfind option compare,
bytes next/last option,
chars last option,
rev/enumerate count,
map/filter-map count,
split filter count,
replacen char patterns,
rsplit collect,
find/rfind as values,
to_ascii_case string aliases,
chars enumerate/char_indices,
env result methods,
lines/split skip/take collect,
Vec iter collect chains,
String::from_iter,
String::replacen,
skip/take chain adapters,
trailing rev after adapters,
{:e} precision < 1e22,
Vec<char> chains, filter/map adapter chains,
float display/debug magnitudes < 1e22,
Vec<u8> from bytes chains,
the Path subset, bytes map collect,
bytes views and bytes iteration, chars map collect, chars filter collect,
string collect from chars, splitn collect,
Vec::capacity/extend_from_slice/fill,
Duration foundations, float magnitudes >= 9.2e18,
struct statics with Vec fields, methods on struct statics, struct statics,
iterator adapters over array statics, for/iter over array statics,
const/static arrays `[T; N]`,
`{:.16}` float precision, literal receivers for parse, `?` on parse,
str::parse as Result locals,
documented J2 boundaries for proc-macros/build.rs,
flat_map with field/call closures,
flat_map with Vec-variable closures, flat_map collect, flat_map-lite
sum/count, fold over Vec<String>,
min_by/max_by for Vec<String> with rustc tie semantics,
min/max for Vec<String>, split_at tuple
variables, match-split_at guards, match split_at value form, split-match
guards, match split_first/split_last, Vec::split_last, Vec::split_first,
Vec::split_at, filter().map().step_by() for sum/count/collect,
filter().map().count() and rev().filter().map(),
step_by().filter() and filter().step_by() for sum/count/collect,
step_by().sum()/collect(), the step_by iterator adapter and chars().rev()
loops, Vec::binary_search and String::chars().nth,
Option::map_or/map_or_else and String::matches(pat).count, trait-object vtables
for heterogeneous layouts via pointer/thunk ABI, real vtables with
call_indirect, Rc/Arc
refcount with Drop, rustc-compatible return-before-drop ordering, the
rustc-style ptr,len,cap layout for all String values,
consistent Vec<String> element cap slots with in-place element growth
(`v[i].push_str`), the removal of the global 512–768 cap table, the static
no-WASM app gallery, the browser stack recovery via the infer_methodcall
split, gate --extended, and prep message harmonization)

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

Status of the release infrastructure: **v2.909** (2026-12-18, release round 2,
all-field String layout + Vec<String> 12-byte elements with explicit cap slots
and in-place element growth + String-local/param/return 3-slot records +
Option<String>/Result payload slots + cap-table removal + no-WASM fallback +
FnCx frame reduction + infer_methodcall stack split + audit wave + prep
messages).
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

## v2.909 — D3: debug width propagation for derived types, containers and custom Debug

- **Debug propagation:** format modifiers (`{:8?}`, `{:+8?}`, `{:08?}`,
  `{:.2?}`, `{:8.2?}`, `{:#8?}`) now reach the leaves of `#[derive(Debug)]`
  structs (`P { x:        5, s: "ab", f:      1.5, b: true     }`,
  `{:+8?}` `+5`/`+1.5`, `{:08?}` `00000005`/`000001.5`, `{:.2?}`
  `f: 1.50, b: tr`, pretty `{:#8?}` with 4-space indent and field width),
  enums (`A`, `B(       7)`, `C { y:        7, s: "z" }`, `{:#8?}`
  multiline), `Vec<i32>` (`[       1,        2]`, `{:+8?}`
  `[      +1,       +2]`, `{:#8?}` multiline), `Vec<String>` (strings
  ignore width/precision), `Option<i32>` (`Some(       5)`, `{:#8?}`
  multiline), nested types (`Outer { p: Inner { a:        3, s: "q" }, ...}`,
  `Vec<Inner>`), and custom `impl Debug` using `f.pad` (`{:8?}` -> `ab      `,
  `{:>8?}` -> `      ab`).
- **Implementation:** `prepare_inner` collects unescaped debug specs
  (`{:`...`?}`) into `dbg_specs` (previously only exact `{:?}`/`{:#?}`) and
  sets `want_dbg` for any debug spec. `lib.rs` emits per-spec helper variants
  `__dbg_<T>__<hex>`/`__dbg_vec_<tag>__<hex>`/`__dbg_opt_<tag>__<hex>`
  (compact, specs without `#`) and `__dbgp_...` (pretty, specs with `#`) for
  all derived types/containers using `dbg_spec_id`, `dbg_spec_alt`, `dbg_ph`,
  `dbg_fn`, `dbgp_fn`. `fmt_push_debug` (typecheck) dispatches
  containers/named types to those helpers (`dbg_spec_hex`) and explicit
  `fmt_debug` to `trait_fmt_slots` (width/align/fill/precision/alternate).
  `dbg_ph` uses `format!("{{:?}}")` instead of `String::from("{:?}")` so the
  self-host scan does not accidentally emit debug helpers. Hot frames:
  `infer_chain` 13,969, `infer_methodcall` 12,659 (+8), `check_stmt1_expr`
  2,787, `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973,
  `check_stmt` 941.
- **Regression:** `debug_width_propagation_rustc_parity` (f1 6 checks mask
  **63**, f2 5 checks **31**, f3 6 checks **63**, f4 4 checks **15**, rustc
  identical) + `debug_width_align_rustc_parity` negative checks updated to
  `Option<P>` width (`Debug-format-spec`) and `{:x?}` (`nicht unterstützt`).
- **Numbers:** 1145 tests (compile_fail 157, regressions 786), selfhost 9/9
  (`whole` 24,983,286 B; smoke 24,475,823 B), release fixpoint
  `c2 == c3` **24,988,267 B** (c1 24,988,943; **74.1 s**; native 3,230 ms,
  guest1 35,439 ms, guest2 35,190 ms, wasm_mem 1,294 MiB, maxRSS 4,307 MiB),
  guest **204/974/1,293 MiB** (peak 1,293 MiB, reserve **755 MiB**), browser
  big ok (Chrome 159, gz 3.70 MB), J5 454 / 9,945 ms / max 54,712 B /
  1,293 MiB, J1 1212 tests / 24 suites, dashboard 1156 tests (1145/11), audit
  240/240 (546 skipped), dist **24,988,943 B** (SHA `f953a87c…`), gate
  `--extended` GATE OK.

## v2.908 — D3: Unicode-aware string precision (characters, not bytes)

- **Character precision:** `format!("{:.1}", "äöü")` -> `"ä"`, `{:.2}` ->
  `"äö"`, `{:.4}` -> `"äöü"`, `{:.0}` -> `""`; with width `{:8.2}` ->
  `"äö      "`, `{:>8.2}` -> `"      äö"`, `{:^8.2}` -> `"   äö   "`,
  `{:4.0}` -> `"    "`; `"aäböc"` `{:.3}` -> `"aäb"`;
  `format!("{:.2}", s).len() == 4` (bytes, not characters). Custom
  `Display` via `f.pad(&self.s)` matches for `{:.1}`/`{:.2}`/`{:8.2}`/
  `{:>8.2}`/`{:.0}`/`{:4.0}` (the formatter precision cell truncates by
  characters too).
- **Implementation:** new `FnCx::str_char_prefix_len(p0, l0, pv)` builds a
  byte loop (`(LoadByte & 0xC0) != 0x80` = lead byte), counts characters in
  `cc` and breaks on `pv >= 0 && cc >= pv`; negative `pv` (no precision)
  returns the full length. Used by `fmt_ph_push` (replaces byte truncation
  `el = pv`) and `Formatter::pad` (replaces clamp `ell = prl`). Padding width
  was already character-based (`str_pad_slots`/`str_pad_slots_rt`). Hot frames
  unchanged (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
- **Regression:** `unicode_string_precision_rustc_parity` (f1 10 checks mask
  **1023**, f2 6 checks custom-Display mask **63**, rustc identical).
- **Numbers:** 1144 tests (compile_fail 157, regressions 785), selfhost 9/9
  (`whole` 24,965,552 B; smoke 24,462,102 B), release fixpoint
  `c2 == c3` **24,970,533 B** (c1 24,971,209; **69.4 s**; native 2,513 ms,
  guest1 33,342 ms, guest2 33,291 ms, wasm_mem 1,293 MiB, maxRSS 4,144 MiB),
  guest **204/974/1,292 MiB** (peak 1,292 MiB, reserve **756 MiB**), browser
  big ok (Chrome 159, gz 3.69 MB), J5 454 / 7,848 ms / max 54,712 B /
  1,292 MiB, J1 1211 tests / 24 suites, dashboard 1155 tests (1144/11), audit
  240/240 (545 skipped), dist **24,971,209 B** (SHA `085263b6…`), gate
  `--extended` GATE OK.

## v2.907 — D3: debug width, alignment, fill, sign and precision for scalars

- **Debug specs:** i32/i64 `{:8?}` (`       5`), `{:<8?}` (`5       `),
  `{:>8?}`, `{:^8?}` (`   5    `), `{:*^8?}` (`***5****`), `{:_>8?}`
  (`_______5`), `{:+?}` (`+5`/`-5`), `{:+8?}` (`      +5`), `{:08?}` -5
  (`-0000005`), `{:+08?}` (`+0000005`), `{:#8?}`, `{:#08?}` (`00000005`),
  `{:08.2?}` -5 (`-0000005`, precision ignored); bool `{:8?}` (`true    `,
  default left), `{:08?}` (zero ignored), `{:+?}` (`true`), `{:.2?}` (`tr`,
  truncation), `{:#?}`/`{:#8?}`/`{:>8?}`; float `{:8?}` (`     1.5`),
  `{:+?}` (`+1.5`/`-1.5`/`+0.0`), `{:08?}` (`000001.5`), `{:08.2?}`
  (`00001.50`), `{:08.2?}` -1.5 (`-0001.50`), `{:+08.2?}` (`+0001.50`),
  `{:.0?}` half-even (1.5 -> `2`, 2.5 -> `2`), `{:.2?}` 1.23456 (`1.23`),
  `{:8.2?}` (`    1.23`), `{:#?}`, `{:#8?}`; string debug ignores width and
  precision like rustc (`{:8?}`, `{:<8?}`, `{:.2?}` unchanged).
- **Implementation:** `parse_debug_spec` parses
  `[[fill]align][+][#][0][width][.precision]?`; a branch in `fmt_ph_push`
  for specs ending in `?` other than exact `?`/`#?` calls `fmt_push_debug`:
  floats via `__dbg_f64`/`__dbg_f32` (no precision) or
  `float_str_slots_fmt`/`fmt_push_float_prec` + `fmt_push_float_style`;
  strings via `debug_str_slots` without padding; bools via
  `debug_bool_slots` + precision truncation + `str_pad_slots` (default left,
  zero ignored); ints via `int_str_slots_fmt` (+ `str_pad_slots` for explicit
  align; precision ignored); containers/derived types with modifiers get a
  German diagnostic `Debug-format-spec ... nicht unterstuetzt`. Subset fixes:
  no `let (a, b) = if ...` (`fmt_push_debug` branches explicitly), no
  `Bytes::is_empty` (`bs.len() == 0`). Hot frames unchanged (13,969 / 12,651 /
  2,787 / 4,305 / 4,663 / 7,973 / 941).
- **Regression:** `debug_width_align_rustc_parity` (f1 20 checks mask
  **1048575**, f2 19 checks mask **524287**, rustc identical) + 2 negative
  checks (`{:8?}` on derived/container -> `Debug-format-spec`).
- **Numbers:** 1143 tests (compile_fail 157, regressions 784), selfhost 9/9
  (`whole` 24,956,817 B; smoke 24,453,367 B), release fixpoint
  `c2 == c3` **24,961,798 B** (c1 24,962,474; **88.6 s**; native 2,530 ms,
  guest1 41,001 ms, guest2 44,805 ms, wasm_mem 1,292 MiB, maxRSS 4,158 MiB),
  guest **204/973/1,292 MiB** (peak 1,292 MiB, reserve **756 MiB**), browser
  big ok (Chrome 159, gz 3.69 MB), J5 454 / 7,540 ms / max 54,712 B /
  1,292 MiB, J1 1210 tests / 24 suites, dashboard 1154 tests (1143/11), audit
  240/240 (544 skipped), dist **24,962,474 B** (SHA `2d4341c0…`), gate
  `--extended` GATE OK.

## v2.906 — D3: float format signs and zero padding

- **Float specs:** `{:+}` (f64/f32, positive/negative/`+0.0`/`-0.0`:
  `+1.5`, `-1.5`, `+0`, `-0`, `+2.5`); zero padding `{:08.2}` (`00001.50`,
  `-0001.50`, `-0000.00`), `{:+08.2}` (`+0001.50`, `-0001.50`), width with
  sign `{:+10.2}` (`     +1.50`), alignment with zero flag
  `{:010.2}`/`{:<010.2}`/`{:^010.2}` (all `-000001.50`), exponent
  `{:08e}`/`{:+e}`/`{:+08.2e}` (`+01.50e0`/`-01.50e0`), high precision
  `{:+020.20}`/`{:+025.20e}`, f32 `{:+09.3}`/`{:+06.2}`.
- **Implementation:** `parse_float_pad_spec` parses `+` sign and `0` flag
  before width (`out_sign`/`out_zero`); the `bs0_is_zero_flag` rejection was
  removed. New helper `fmt_push_float_style` builds the sign-/zero-padded
  string (plus for non-negative, zeros between sign and digits, zero flag
  ignoring alignment like rustc); `fmt_push_float_prec`/`fmt_push_float_exp_hi`
  pass sign/zero through. `-0.0` sign fixed in `float_str_slots_fmt`
  (reciprocal sign check `1.0 / x < 0.0`) and `float_str_slots_fmt_small`
  (`neg_src`/`use_neg_src` from outer `negf`). Hot frames unchanged
  (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
- **Regression:** `float_format_sign_zero_rustc_parity` (f1 12 checks mask
  **348076**, f2 11 checks mask **634424**, rustc identical); obsolete negative
  tests `compile_fail::format_float_zero_flag_compile_fail` and
  `format::format_float_zero_flag_lehnt_ab` switched to `{:08x}` float
  rejection (`nur für i32-argumente unterstützt`).
- **Numbers:** 1142 tests (compile_fail 157, regressions 783), selfhost 9/9
  (`whole` 24,918,404 B; smoke 24,414,954 B), release fixpoint
  `c2 == c3` **24,923,393 B** (c1 24,924,061; **72.4 s**; native 2,453 ms,
  guest1 35,873 ms, guest2 33,807 ms, wasm_mem 1,291 MiB, maxRSS 3,818 MiB),
  guest **204/972/1,290 MiB** (peak 1,290 MiB, reserve **758 MiB**), browser
  big ok (Chrome 159, gz 3.69 MB), J5 454 / 8,423 ms / max 54,712 B /
  1,290 MiB, J1 1209 tests / 24 suites, dashboard 1153 tests (1142/11), audit
  240/240 (543 skipped), dist **24,924,061 B** (SHA `35bfd72b…`), gate
  `--extended` GATE OK.

## v2.905 — D3: format-argument indices, calls, methods and float/bool detection

- **Expressions as format arguments:** Vec/field-Vec indices (`v[1]`, `s.xs[0]`,
  `s.fs[1]`) for ints (incl. hex), floats (`{}`/`{:.2}`/`{:?}`) and bools
  (`{}`/`{:5}`); free calls (`g(n)`, `gf(n)`, `gb(n)`) in `{}`/`{:.2}`/`{:?}`;
  struct methods (`s.geti()`, `s.getf()`, `s.getb()`) incl. `{:#x}`/`{:.2}`/
  `{:?}`; string predicates `st.is_empty()`/`st.contains("b")`; float comparisons
  (`s.f > 0.0`, `s.f > 1.0`) route to bool formatting.
- **Implementation:** `is_int_format_arg` adds `Index`/`FieldIndex` (Vec/field-Vec
  scalar, `Ty::is_int`/`U8`); `is_bool_format_arg` adds `Index`/`FieldIndex`,
  `Call` (bool return), `MethodCall` (struct method returning bool or
  `is_empty`/`contains`/`starts_with`/`ends_with`/`eq_ignore_ascii_case`/
  `is_some`/`is_none`/`is_ok`/`is_err`), `Chain`/`FieldMethodCall` (bool methods);
  `format_arg_float_ty` adds `Index`/`FieldIndex`, `Call`/`MethodCall` (F32/F64
  return) and excludes bool-producing `Binary` comparisons/logic plus
  `Unary{Not}`; `is_float_format_arg` delegates to `format_arg_float_ty`.
  Hot frames unchanged (13,969 / 12,651 / 2,787 / 4,305 / 4,663 / 7,973 / 941).
- **Regression:** `format_arg_index_call_method_rustc_parity` (f1: 27 checks mask
  **33554367**; f2: 20 checks mask **1048575**, rustc identical) + negative check
  `format!("{:x}", 1.5)` -> `nur für i32-argumente`; temp-file collision in
  `float_exp_precision_big_magnitude_rustc_parity` fixed (`floatexpb.*` instead
  of shared `floatexpprec.*`).
- **Numbers:** 1141 tests (compile_fail 157, regressions 782), selfhost 9/9
  (`whole` 24,882,437 B; smoke 24,378,987 B), release fixpoint
  `c2 == c3` **24,887,422 B** (c1 24,888,094; **72.4 s**; native 2,501 ms,
  guest1 34,535 ms, guest2 35,079 ms, wasm_mem 1,288 MiB, maxRSS 3,481 MiB),
  guest **969/1,287 MiB** (stage_check/stage_emit, reserve **761 MiB**),
  browser big ok (Chrome 159, gz 3.68 MB), J5 454 / 8,026 ms / max 54,664 B /
  1,287 MiB, J1 1208 tests / 24 suites, dashboard 1152 tests (1141/11), audit
  240/240 (542 skipped), dist **24,888,094 B** (SHA `bc41a9f4…`), gate
  `--extended` GATE OK.

## v2.904 — D3: format-argument expressions and bool display

- **Unary, comparison and logical arguments:** `format!("{}", -n)` (i32/i64),
  `{:#x}` (`0xfffffffb` / `0xfffffffffffffffb` for i64), `{:+}` (`+5` / `+2`),
  `{:05}` (`-0005`) and `{:?}` (`-5`) now work for `-n` and `-n as i64`.
  Bool display `{}` (`true`/`false`) and `{:?}` work for variables, literals,
  fields, `!b`, comparisons (`n > 0`, `n <= 0`, `n == 1`) and `&&`/`||`.
  Bool width/alignment/fill is supported with `{:5}` (` true`), `{:<5}`
  (`true `), `{:^5}` (`true `) and width on comparisons. Float expressions
  (`{}`/`{:?}`/`{:.2}`/`{:e}`) with `-f` / `f + 0.5` stay rustc-identical.
- **Implementation:** `is_int_format_arg` handles `Unary{op:Neg}` recursively
  and excludes bool-producing `BinOp::{Eq,Ne,Lt,Le,Gt,Ge,And,Or}` from the int
  route (previously `format!("{}", n == 1)` was routed as int); `is_bool_format_arg`
  recognizes `UnOp::Not` and comparison/logical `BinOp`; `format_slots` routes
  bool in the `{}` branch and in the `parse_str_spec` branch (width/alignment/
  fill) through `debug_bool_slots` (+ `str_pad_slots`). Hot frames unchanged:
  `infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941.
- **Regression:** `format_arg_expressions_and_bool_rustc_parity` (f1:
  5/true/1.5 -> 24 checks mask **16776191**; f2: -2/false/-0.5 -> 13 checks
  mask **8191**, rustc identical) plus negative check `format!("{:x}", true)`
  -> `nur für i32-argumente`.
- **Numbers:** 1140 tests (compile_fail 157, regressions 781), selfhost 9/9
  (`whole` 24,875,643 B; smoke 24,372,193 B), release fixpoint
  `c2 == c3` **24,880,628 B** (c1 24,881,300; **70.6 s**; native 2,509 ms,
  guest1 34,153 ms, guest2 33,616 ms, wasm_mem 1,287 MiB, maxRSS 3,465 MiB),
  guest **969/1,287 MiB** (stage_check/stage_emit, reserve **761 MiB**),
  browser big ok (Chrome 159, gz 3.67 MB), J5 454 / 7,892 ms / max 54,664 B /
  1,287 MiB, J1 1207 tests / 24 suites, dashboard 1151 tests, audit 240/240
  (541 skipped), dist **24,881,300 B** (SHA `fac5b478…`), gate `--extended`
  GATE OK.

## v2.903 — Speed checkpoint: FnCx diet and hot-path fixes

- **Measurement harness:** `scripts/selfhost_fixpoint.mjs` now records
  `guest1_ms`/`guest2_ms`/`wasm_mem_mib`/`max_rss_mib`, and
  `selfhost_fixpoint` records `native_ms` in `compat/fixpoint.json`.
  Phase-0 baseline: Debug 91.5 s (native 14,890 ms, guest1 36,074 ms,
  guest2 40,218 ms), Release 88.3 s (native 5,502 ms, guest1 41,350 ms,
  guest2 41,140 ms); native Release `compile_concat` parse 0.51 s /
  check 5.20 s / compile 6.16 s, 125.5M allocs / 4.17 GB / peak-live
  390.5 MB.
- **Release fixpoint gate:** run
  `cargo +1.100.0 test --release -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture`
  (the debug share was pure harness overhead).
- **`prepare()` single parse:** `lib.rs::prepare` computes
  `strict`/flags before parsing, combines all helpers once and calls
  `prepare_inner` once; the compiler source has no helper flags
  (`need_parse/need_bs/need_nth/need_pends == false`), so no double parse
  is removed for self-hosting, while helper projects keep identical behavior.
- **FnCx diet:** 315 -> 198 slots (111 -> 71 fields) via bundled metadata:
  `FnVisMeta`, `FnFuncMeta`, `FnOptVecMeta` (with encoded `fn_ret_ok/err`),
  `GenMeta`/`GenMethodMeta`/`GenTpbMeta`/`GenInstMeta`, `EnvFlags`,
  `str_small`, tagged `mark_slots` (param/heap/str-three), `StrLitInit`,
  `TrReqMeta`, `ConstKv`, `StrLitKv`, `FnIdxKv`, `ConstBag`, `NamedPair`;
  dead `gen_tys`/pending vectors removed; helper encoders/decoders
  `ty_from_code`, `payload_enc_*`, `payload_from_enc`, `const_entry_at`.
  Module 33,115,712 -> **24,865,478 B** (-24.9 %).
- **Hot paths:** `clear_markers` fast path (skip 17 format!/unbind tombstones
  when no marker exists); `fnptr_call_extra`/`wasm_fn_value` use
  `fn_import_sig_count` and direct import-signature lookup without scanning
  all `fn_idx_meta` keys; scan helpers clone only on hit. Native Release
  `compile_concat`: 40.2M allocs (-68 %), 2.52 GB (-40 %), peak-live
  372.1 MB; `native_ms` 5,502 -> **2,684 ms**.
- **Hot frames unchanged:** `infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941.
- **Numbers:** 1139 tests (compile_fail 157, regressions 780), selfhost 9/9
  (`whole` 24,865,478 B; smoke 24,362,028 B), release fixpoint
  `c2 == c3` **24,870,463 B** (c1 24,871,135; **78.3 s**; native 2,684 ms,
  guest1 39,165 ms, guest2 36,214 ms, wasm_mem 1287 MiB, maxRSS 2876 MiB),
  guest **969/1,286 MiB** (stage_check/stage_emit, reserve **762 MiB**;
  peak/module ratio ~52 due to module shrink, absolute peak -149 MiB),
  browser big ok (Chrome 159, gz 3.67 MB), J5 454 / 7,949 ms / max 54,664 B /
  1,286 MiB, J1 1206 tests / 24 suites, dashboard 1150 tests, audit 240/240,
  dist **24,871,135 B** (SHA `ca2d4321…`), gate `--extended` GATE OK.

## v2.902 — D3: float exponent precision 16–256

- **Exponent precision >15:** `format!("{:.16e}" .. "{:.256e}")` (tested
  16–30 and `.20E`) now formats f64/f32 with exact round-half-even on p+1
  significant digits via `__wrs_exp_prec` (`__wrs_exp_prec_f32`,
  `__wrs_exp_precE_f64/f32`). Covered: `1/3` at 16/17/20/30, `0.1`/`0.1f32`/
  `1/3f32` at 20 digits, carry `9.99` `.1e` -> `1.0e1`, ties `2.5`/`3.5`/`9.5`
  `.0e` -> `2e0`/`4e0`/`1e1`, `0.0`/`-0.0` `.20e`, `1.5` `.0e`/`.1e`,
  `1e-300` `.17e`, `1e300` `.20e`, `1e-5` `.17e`, `-2/3` `.20e`,
  `0.1f32` `.20e` = `1.00000001490116119385e-1`, `0.1` `.20E`, width/alignment
  `{:30.20e}` / `{:<30.20e}` / `{:^30.20e}`, `5e-324` `.20e` =
  `4.94065645841246544177e-324`, `2^-18` ties, `1.2345678901234567`
  `.16e`/`.17e`. Negative: `{:.257e}` and `{:.257}` are rejected (precision cap
  256; `.257` was already rejected in v2.901).
- **Implementation/frames:** `__wrs_exp_prec` splits `f64_bits` into mantissa *
  2^e; builds `mant * 2^e` (e >= 0) or `mant * 5^k` (e < 0, scale = k) in
  base-1e9 limbs, obtains the exact decimal digits without division, rounds to
  p+1 significant digits half-even (tie via remaining digits + parity), carry
  increments `edec`, and outputs `d.ddd…e<edec>` / `E`; f32 is passed as its
  exact f64 value; `-0.0` sign from bit 63. `parse_float_pad_spec` /
  `parse_exp_spec` allow p up to 256. New FnCx helper `fmt_push_float_exp_hi`
  (151) calls the wrapper via AST call and pads via `fmt_push_float_pad`;
  `fmt_ph_push` (2671 -> 2679) routes `fhp && fhe && fprec > 15` there
  (<= 15 unchanged). Hot frames unchanged (`infer_chain` 13,969,
  `infer_methodcall` 12,651, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941).
- **Regression:** `float_format_exp_precision_high_rustc_parity`: 32 checks
  (11+11+10 bitmasks) -> `run(0)=2047`, `run(3)=2047`, `run2(0)=2047`,
  `run2(7)=2047`, `run3(0)=1023`, `run3(-2)=1023` — rustc identical — plus a
  `.257e` negative check; `float_format_precision_high_rustc_parity` negative
  check moved from `.17e` to `.257e` (`.17e` is now supported).
- **Numbers:** 1139 tests (compile_fail 157, regressions 780), selfhost 9/9
  (`whole` 33,115,712 B), fixpoint `c2 == c3` 33,120,697 B (c1 33,121,369;
  97.2 s), guest 1042/1435 MiB (reserve 613), browser big ok (Chrome 159,
  gz 3.85 MB), J5 454 / 8,501 ms / 1,435 MiB, J1 1206 tests / 24 suites,
  dashboard 1150 tests, audit 240/240 (540 skipped), dist 33,121,369 B
  (SHA `793538e3…`), gate `--extended` GATE OK.

## v2.901 — D3: float precision 17–256 and signed exponent literal helpers

- **High precision `{:.p}`:** `format!("{:.17}", x)` through `{:.256}`
  (tested 17/20/25/40/64/100) now format f64/f32 with exact round-half-even
  semantics via `__wrs_fmt_prec` / `__wrs_fmt_prec_f32` (f32 is passed as its
  exact f64 value). Covered: `0.1` -> `0.10000000000000000555`, `1/3` at 20/40
  digits, f32 `0.1` and `1/3`, exact ties at `2^-18` for `.17`/`.18`/`.19`,
  `-0.0` sign bit, `1.5e-20`, `-1e-30`, `12345678901234567890.0`, `-2/3`, and
  width/alignment `{:25.20}` / `{:<25.20}` / `{:^25.20}` / `{:>25.20`.
  Negative: `{:.257}` and `{:.17e}` are rejected (`format-spec … nicht
  unterstützt`; exponent precision stays <= 15).
- **Exponent literal helpers:** `prepare_inner` recognizes signed exponent
  float literals (`1e-5`, `2E+3`) for float helper injection, so
  `format!("{}", 1e-5)` -> `0.00001`, `format!("{:?}", 1e-5)` -> `1e-5`,
  `format!("{:.17}", 1e-5)` -> `0.00001000000000000` work without another
  float literal in the source.
- **Implementation/frames:** `__wrs_fmt_prec` (in `big_float_fmt_helpers`)
  splits `f64_bits` into mantissa * 2^e, builds `mant * 10^prec` in base-1e9
  limbs, multiplies by 2^e for e >= 0 or halves k = -e times for e < 0 with
  half-even rounding from the shifted-out bits (bit k-1 = half bit, lower bits
  + LSB parity), uses bit 63 for the sign (`-0.0`), and formats p fractional
  digits. `parse_float_pad_spec` / `parse_float_spec` allow p up to 256
  (non-exp). New FnCx helper `fmt_push_float_prec` (147) calls the wrapper via
  an AST call and pads via `fmt_push_float_pad`; `fmt_ph_push` (2662 -> 2671)
  routes fprec > 16 from both float paths (<= 16 unchanged). Hot frames
  unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941).
- **Regression:** `float_format_precision_high_rustc_parity`: 35 checks
  (12+12+11 bitmasks) -> `run(0)=4095`, `run(3)=4095`, `run2(0)=4095`,
  `run2(7)=4095`, `run3(0)=2047`, `run3(-2)=2047` — rustc identical — plus
  two negative checks (`.257`, `.17e`).
- **Numbers:** 1138 tests (compile_fail 157, regressions 779), selfhost 9/9
  (`whole` 33,074,569 B), fixpoint `c2 == c3` 33,079,559 B (c1 33,080,226;
  96.8 s), guest 1040/1433 MiB (reserve 615), browser big ok (Chrome 159,
  gz 3.84 MB), J5 454 / 8,011 ms / 1,433 MiB, J1 1205 tests / 24 suites,
  dashboard 1149 tests, audit 240/240 (539 skipped), dist 33,080,226 B
  (SHA `d368045f…`), gate `--extended` GATE OK.

## v2.900 — D1/D4: string-match guards with side effects/pending expressions

- **Forms:** guards in string-valued matches on enums, `Option<Enum>` locals and
  `MatchCall` scrutinees may now run side effects and pending statements:
  block guard `E::A(v) if { c += 1; v == n } => format!("a{}", v)`, pending
  call/`format!` guard `E::B(s) if g(n).len() > 0 && s == format!("s{}", n) =>
  { c += 4; format!("b{}", s) }`, guard local `E::C if { let k: i32 =
  g(n).len() as i32; c += k; true } => format!("c{}", c)`, `Option<Enum>`
  local `Some(E::A(v)) if { c += 1; v == n } => format!("s{}", v)` and
  `match mkopt(n + 1) { Some(E::A(v)) if { c += 1; v == n + 1 } =>
  format!("m{}", v), Some(E::B(s)) if { c += 2; s.len() > 0 } =>
  format!("mb{}", s), … }`. Rustc semantics: guards run only when the tag (and
  inner tag) matches (guards of non-matching variants are not evaluated);
  guard-false falls through to the next arm with side effects already applied;
  a missing fallthrough traps. Negative: non-bool guard (enum, match-call,
  pending block) -> `match-guard muss bool sein`.
- **Implementation/frames:** `str_match_eval_arm` (133 -> 143, new out param
  `out_guard_pre`) captures pending statements produced while inferring the
  guard from `before_g` and truncates `self.pending`; `str_match_arm_step`
  (159 -> 320) allocates an i32 temp slot `gslot` when `guard_pre` is non-empty:
  `Assign gslot=0; If tag_cond { guard_pre; If gv { gslot=1 } }; If gslot != 0
  { then_t } else { acc or Unreachable }` (the no-pending path keeps
  `cond && gv`); `str_match_call_slots` (750 -> 930) does the same for
  match-call string arms (`guard_pre` + `guard_e`). Hot frames unchanged
  (`infer_chain` 13,969, `infer_methodcall` 12,651, `check_stmt1_expr` 2,787,
  `parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt`
  941).
- **Regression:** `string_match_guard_side_effects_rustc_parity`:
  `run(5)=63`, `run(0)=63`, `run(-1)=63`, `run(-3)=63`, `run2(5)=126`,
  `boom1(2)=1`, `run3(5)=1231`, `run3(0)=1102`, `run3(-2)=1102` — rustc
  identical — plus two trap parities (`boom1(0)` panic in a guard block,
  `boom2(0)` panic in a pending call from a guard) and three negative checks.
  Existing tests updated: `string_match_guards_panic_rustc_parity` now checks
  the former rejections positively (`b2` enum pending guard run(5)=2/run(4)=1;
  `b3` match-call pending guard run(5)=3/run(0)=1);
  `string_match_option_enum_rustc_parity` compiles the former pending-guard
  case and uses a non-bool pending guard as negative check.
- **Numbers:** 1137 tests (compile_fail 157, regressions 778), selfhost 9/9
  (`whole` 33,033,913 B), fixpoint `c2 == c3` 33,038,907 B (c1 33,039,570;
  94.2 s), guest 1037/1430 MiB (reserve 618), browser big ok (Chrome 159,
  gz 3.82 MB), J5 454 / 8,172 ms / 1,430 MiB, J1 1204 tests / 24 suites,
  dashboard 1148 tests, audit 240/240 (538 skipped), dist 33,039,570 B
  (SHA `664cb004…`), gate `--extended` GATE OK.

## v2.899 — D1: unannotated struct `if` expressions

- **Forms:** `let p = if n > 0 { P { x: n, b: format!("a{}", n), d: Deep { b: String::from("d"), k: n as i64 } } } else { P { x: n + 1, b: String::from("b"), d: Deep { b: format!("e{}", n), k: 5 } } };`
  (String/i64/nested fields), `let mut p2 = if ...; p2.x = ...; p2.b = format!(...)`,
  prefix statements `let q = if n > 0 { c += 1; P {..} } else { c += 2; P {..} };`,
  variable branches `let v = if n > 0 { a } else { b0 };`, else-if with diverging
  branch `let w = if n > 0 { P{..} } else if n == 0 { P{..} } else { return -1; };`,
  call-returning branches `let fc = if n > 0 { mkp(n + 2) } else { mkp(n + 3) };`.
  Negative: other struct `Q` -> `struct-literal 'P' …`, missing field ->
  `struct 'P': feld 'y' fehlt`, `if` without `else` / empty `else` block /
  scalar annotation -> `struct-literal …`.
- **Implementation/frames:** `struct_if_expr_name` (53), `struct_if_branch_name`
  (39), `struct_if_marker` (34) detect branch tails (StructLit, Var, Call via
  `call_ret_name`, nested `if`) and diverging branches via `block_diverges_ast`
  (`@` markers rejected); `check_let_unnannotated` (2975 -> 3030) synthesizes an
  annotated `let` for recognized `Expr::If` (if-let style, selfhost subset). Hot
  frames unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941).
- **Regression:** `struct_if_unannotated_rustc_parity`: `run(5)=63`, `run(0)=63`,
  `run(-3)=-1`, `run2(5)=126` — rustc identical — plus two trap parities
  (`boom1(0)` panic, `boom2(0)` unreachable; rustc true x2, WASM 2x unreachable)
  and five negative checks.
- **Numbers:** 1136 tests (compile_fail 157, regressions 777), selfhost 9/9
  (`whole` 33,023,399 B), fixpoint `c2 == c3` 33,028,393 B (c1 33,029,056;
  102.0 s), guest 1036/1429 MiB (reserve 619), browser big ok (Chrome 159,
  gz 3.82 MB), J5 454 / 8,175 ms / 1,429 MiB, J1 1203 tests / 24 suites,
  dashboard 1147 tests, audit 240/240 (537 skipped), dist 33,029,056 B
  (SHA `cd1b40df…`), gate `--extended` GATE OK.

## v2.898 — C1: method privacy (private methods rejected across modules)

- **Behavior:** private methods and associated functions without `pub` are only
  visible in the defining module and its descendant modules; calls from other
  modules (receiver method, qualified `a::S::hidden(&s)`, private associated
  function `a::S::secret()`, sibling modules) fail with
  `funktion '…' ist privat (…; 'pub fn' nötig)`. `pub`, `pub(crate)`,
  `pub(super)` and `pub(in crate::a)` inside `a`, plus calls from submodules,
  keep working. Methods in trait impls and materialized trait defaults are
  marked public by the parser so trait APIs, operator impls (`Add` across
  modules) and Display/format helpers remain usable.
- **Implementation:** `priv_module_ok` (32) allows module itself, descendants and
  root; `fn_scope_ok_idx` (24, unchanged) uses it for empty scope + non-pub;
  `gen_method_call` (946 -> 956) checks generic method templates; fallback
  `fn_idx_qualified` checks `fn_scope_ok_idx` (closes `a::S::hidden` bypass).
  Hot frames unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941).
- **Regression:** `method_privacy_rustc_parity`: `run(5)=88`, `run(0)=28`,
  `run2(5)=176` — rustc identical — plus two trap parities (`boom1(-2)` panic
  in private `checked`, `boom2(200)` panic in private `guarded`, called via
  public wrappers; rustc true x2, WASM 2x unreachable) and six negative checks.
- **Numbers:** 1135 tests (compile_fail 157, regressions 776), selfhost 9/9
  (`whole` 33,004,730 B), fixpoint `c2 == c3` 33,009,724 B (c1 33,010,387;
  94.8 s), guest 1036/1428 MiB (reserve 620), browser big ok (Chrome 159,
  gz 3.82 MB), J5 454 / 8,657 ms / 1,428 MiB, J1 1202 tests / 24 suites,
  dashboard 1146 tests, audit 240/240 (536 skipped), dist 33,010,387 B
  (SHA `1b5d9bdf…`), gate `--extended` GATE OK.

## v2.897 — D1: struct `if` with diverging branches (return/panic!/unreachable!/else-if)

- **Forms:** `let a: P = if n > 0 { P { x: n, y: 2 } } else { return -1; };`,
  `else { return -2 }`, `else { panic!("sif2-panic"); }`, `else { unreachable!() }`,
  `else if n == 0 { P { x: n + 41, y: 7 } } else { return -3; }`, multi-statement
  `else { let k: i32 = n * 2; if k < 0 { return -4; } return k; }` and both-branches
  diverging `let d: P = if n > 0 { return -5; } else { return -6; };`
  (plus `div2`/`div4` with return tails). Negative: empty `else { }` ->
  `struct-if-zweig braucht wert`, `if` without `else` ->
  `if ohne else-zweig als struct-wert nicht unterstuetzt`, wrong struct `Q` ->
  `feld 'x' fehlt`, scalar `else { 5 }` -> `struct-literal oder struct-variable`.
- **Implementation:** `block_diverges_ast` (78 -> 99) also recognizes
  `Stmt::Expr(Unreachable)` (panic!/unreachable! statements); `composite_if_slots`
  (420 -> 470) checks tail value + divergence and compiles diverging branches
  via `check_block` without slot assignments, leaving normal branches unchanged.
  Hot frames unchanged (`infer_chain` 13,969, `infer_methodcall` 12,651,
  `check_stmt1_expr` 2,787, `parse_stmt` 4,305, `check_for_iter` 4,663,
  `str_slots` 7,973, `check_stmt` 941).
- **Regression:** `struct_if_diverging_branches_rustc_parity`: `run(5)=15`,
  `run(0)=-1`, `run2(5)=30`, `div2(5)=18`, `div2(-3)=-2`, `div4(5)=63`,
  `div4(-3)=-4`, `div5(5)=-5` — rustc identical — plus two trap parities
  (`boomp(0)` panic, `boomu(0)` unreachable) and four negative checks.
- **Numbers:** 1134 tests (compile_fail 157, regressions 775), selfhost 9/9
  (`whole` 32,999,363 B), fixpoint `c2 == c3` 33,004,357 B (c1 33,005,020;
  84.5 s), guest 1036/1428 MiB (reserve 620), browser big ok (Chrome 159,
  gz 3.82 MB), J5 454 / 8,221 ms / 1,428 MiB, J1 1201 tests / 24 suites,
  dashboard 1145 tests, audit 240/240 (535 skipped), dist 33,005,020 B
  (SHA `c18ed556…`), gate `--extended` GATE OK.

## v2.896 — memory checkpoint: parser token/source copies (guest peak 1,594 → 1,428 MiB)

- **Baseline/measurement:** v2.895 guest `stage_parse` 360 / `stage_check` 1,202 /
  `stage_emit` 1,594 MiB (reserve 454 MiB; warning threshold 1,600 MiB nearly
  reached). Profile showed the suspected double `prepare()` parse does not occur
  for the compiler source (`want_dbg` false; `need_*` false); the actual copies
  were two full token-vector copies in `norm_dyn_params`/`norm_assoc_types`
  (triggers only from string literals), a 115.7 MB lexer start capacity for
  65.7 MB of tokens (1,368,994 tokens x 48 B), and 7.23 MB source-string copies.
- **S1 — token guards + `Self::` rewrite (−115 MiB):** `parser::parse` only calls
  `norm_future_types`/`norm_assoc_types`/`norm_dyn_params` when the matching
  token identifier exists (`toks_has_ident`); the 10 `Self::…` calls in
  `typecheck.rs` (all inside `impl FnCx`) became `FnCx::…`. Guest: parse 245,
  check 1,086, peak 1,479 MiB; native parse 10.10M→8.53M allocs / 615→477 MB,
  check 3.962→3.823 GB and 7.08→5.18 s.
- **S2 — source copies (−25 MiB):** `src_bytes_str` exact capacity, no copy in
  `expand_src_text_macros` when unchanged, `parse()` avoids `to_string` copies
  via `&str` references, `prepare_inner` builds src+float+utf8 helpers in one
  `format!`. Guest: parse 227, check 1,061, peak 1,454 MiB; native check bytes
  3.823→3.768 GB.
- **S3 — lexer start capacity (−26 MiB):** `src.len()/4+64` instead of
  `/3+64` (1,808,020 slots vs 2,410,672 measured slots at 48 B; 32 % headroom).
  Guest: parse 202, check 1,036, peak 1,428 MiB, reserve 620 MiB, ratio
  ~43 MiB/MB (from ~48).
- **Frames/verification:** hot frames unchanged (`infer_chain` 13,969,
  `infer_methodcall` 12,651, `check_stmt1_expr` 2,787, `parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941); no new `FnCx`
  field. 1133 tests, rust100 454/454, selfhost 9/9 (`whole` 32,991,149 B),
  fixpoint `c2 == c3` 32,996,143 B (c1 32,996,806; 92.1 s), browser big ok
  (Chrome 159, gz 3.82 MB), J5 454 / 8,244 ms / 1,428 MiB, dashboard 1144
  tests, audit 240/240 (534 skipped), dist 32,996,806 B
  (SHA `eb4d0aee…`), gate `--full` and `--extended` GATE OK. The measurement
  example `compile_concat` now calls `prepare` for non-parse stages.

## v2.895 — C9: `addr_of!`/`addr_of_mut!` for `Vec<Struct>` element fields

- **Forms:** `std::ptr::addr_of!(v[0].x)` (read `== n`), `addr_of!(v[1].y)`
  (`i64`, `== 2`), `addr_of_mut!(v[1].x)` with `unsafe { *mx = n + 10; }` ->
  `v[1].x == n + 10` and `*mx == n + 10`, `addr_of_mut!(v[0].y)` (`i64`,
  `n as i64 + 20`); field-Vec `h.ps[0].x` (read),
  `addr_of_mut!(h.ps[1].x)` (`n + 40`), `h.ps[0].y` (`i64`, `n as i64 + 50`);
  dynamic index `addr_of_mut!(v[ii as usize].x)` (`n + 60`) and
  `addr_of!(v[ii as usize].y)` (`== 2`); `ptr::write(w, n + 70)` on element-field
  pointer; `ptr::swap(a, b)` two `i32` element-field pointers
  (`v[0].x == n + 60 && v[1].x == n + 70`); `ptr::swap(c, d)` (`i64`, local/
  field-Vec: `v[0].y == 6 && h.ps[1].y == n as i64 + 20`); `ptr::read(rd)`
  (`== n + 60`); `addr_of_mut!(h.ps[1].x)` write `n + 80` + read. OOB
  `addr_of!(v[5].x)`, `addr_of_mut!(v[5].x)`, `addr_of!(h.ps[5].x)` trap.
  Negative: wrong pointer type `*const i64 = addr_of!(v[0].x)` ->
  `rohzeiger-typ passt nicht ('i32' vs 'i64')`, unknown field `addr_of!(v[0].z)`
  -> `addr_of!: feld 'z' unbekannt oder nicht skalar`, String field `v[0].b` ->
  `addr_of!: feld 'b' unbekannt oder nicht skalar`, unknown field-Vec
  `h.zz[0].x` -> `addr_of!: unbekanntes feld 'zz'`, `i64` index `v[i].x` ->
  `addr_of!: index ist kein i32 ('as i32' cast nutzen)`.
- **Implementation/frames:** parser `parse_addr_of_macro` (214 -> **305**)
  encodes `Expr::ElemField`/`Expr::FieldElemField` as markers `addrEF:`/
  `addrEFm:` (`var:field:idx`) and `addrFF:`/`addrFFm:` (`var:field:idx:subfield`);
  typecheck `elem_addr_parts` parses markers, `elem_field_addr_layout` (**149**)
  resolves Vec base (local `VecNamed` or `field_vec_base`), element struct,
  `struct_path_off` for offset/type and stride via `struct_slots`/`elem_bytes`;
  `elem_field_addr_ty_only` (**77**) for pointer type checking;
  `addr_auto_elem_field` (**163**) checks index (`i32`) and bounds
  (`checked_store_idx`) and computes `ptr + ix * stride + off` directly;
  `addr_auto_method` (113 -> **144**) dispatches; `ptr_source_elem`
  (189 -> **215**) returns the element-field type; `infer_methodcall`
  **12639 -> 12651**, `infer_chain` **13,969**, `check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973,
  `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159, gz
  **3.82 MB**); guest **1,202/1,594 MiB** (reserve **454**).
- **Boundaries:** `addr_of!`/`addr_of_mut!` only variables, scalar struct
  fields, Vec/field-Vec indices and scalar element fields of `Vec<Struct>`
  (String/struct fields, `Vec<String>` rejected); `offset_of!` only `repr(C)`
  struct fields; inline asm outside the 1.0 subset; D4 host imports/lazy mount
  stay open.
- **Regression:** `c9_addr_of_elem_field_rustc_parity`: `run(0)` **16383**,
  `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766** (15 checks/bits:
  local Vec `i32` field read, `i64` field read, `i32` field write, `i64` field
  write, field-Vec read, field-Vec write, field-Vec `i64` write, dynamic index
  write, dynamic index `i64` read, `ptr::write`, `ptr::swap` two `i32` fields,
  `ptr::swap` two `i64` fields local/field-Vec, `ptr::read`, field-Vec write 2)
  — rustc identical — plus three trap parities (`boom1` OOB `addr_of!(v[5].x)`,
  `boom2` OOB `addr_of_mut!(v[5].x)`, `boom3` OOB `addr_of!(h.ps[5].x)`; rustc
  true x3, WASM 3x unreachable) and five negative checks.
- **Numbers:** 1133 tests (compile_fail **157**, regressions **774**), selfhost
  **9/9** (`whole` **32,990,370 B**, valid; `selfhost_run_smoke` 32,530,584 B),
  fixpoint **c2 == c3 = 32,995,364 B** (c1 32,996,027; 112.4 s), guest
  **1202/1594 MiB** (reserve 454), browser gz 3.82 MB (big ok, Chrome 159),
  J5 454 / 10,734 ms (max module 46,872 B, guest peak 1594 MiB), J1 1200 tests
  / 24 suites, dashboard 1144 tests, audit 240/240 (534 skipped), dist
  **32,996,027 B** (SHA `3007b851…`), gate `--extended` **GATE OK**.

## v2.894 — C9: `addr_of!`/`addr_of_mut!` for Vec/field-Vec indices

- **Forms:** `std::ptr::addr_of!(v[1])` (read `== 20`), `addr_of_mut!(v[2])` with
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
  unknown field Vec `addr_of!(s.zz[0])` -> `unbekanntes feld 'zz'`.
- **Implementation/frames:** parser `parse_addr_of_macro` (133 -> **214**)
  encodes `Expr::Index`/`Expr::FieldIndex` as markers
  `addrI:`/`addrIm:`/`addrIF:`/`addrIFm:` with the index expression id;
  typecheck `addr_index_parts` parses markers (`parse_dec_str`),
  `addr_auto_index` (**196**) checks the index expression (`i32`) and bounds
  (`checked_store_idx`) and computes `ptr + ix * stride` directly; 
  `addr_auto_method` (88 -> **113**) dispatches index markers; `ptr_source_elem`
  (122 -> **189**) returns the element type for pointer type checking;
  `infer_methodcall` **12633 -> 12639**, `infer_chain` **13,969**,
  `check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305, `check_for_iter`
  4,663, `str_slots` 7,973, `check_stmt` 941, `infer_matche` 2,040. Browser
  `big ok` (Chrome 159, gz **3.81 MB**); guest **1,200/1,592 MiB** (reserve
  **456**).
- **Boundaries:** `addr_of!`/`addr_of_mut!` only variables, scalar struct
  fields and Vec/field-Vec indices (String/struct fields and `Vec<String>`
  rejected); `offset_of!` only `repr(C)` struct fields; inline asm outside the
  1.0 subset; D4 host imports/lazy mount stay open.
- **Regression:** `c9_addr_of_index_rustc_parity`: `run(0)` **16383**,
  `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766** (14 checks/bits:
  Vec i32 read, Vec i32 write, field-Vec read, field-Vec write, f64-Vec read,
  f64-Vec write, nested i64 read, nested i64 write, dynamic index write,
  `ptr::write`, `ptr::swap` Vec elements, `ptr::read`, `ptr::swap` field-Vec/
  local, dynamic index write 2) — rustc identical — plus three trap parities
  (`boom1` OOB `addr_of!(v[5])`, `boom2` OOB `addr_of_mut!(v[5])`, `boom3` OOB
  `addr_of!(p.arr[5])`; rustc true x3, WASM 3x unreachable) and four negative
  checks.
- **Numbers:** 1132 tests (compile_fail **157**, regressions **773**), selfhost
  **9/9** (`whole` **32,953,694 B**, valid; `selfhost_run_smoke` 32,493,908 B),
  fixpoint **c2 == c3 = 32,958,688 B** (c1 32,959,351; 85.5 s), guest
  **1200/1592 MiB** (reserve 456), browser gz 3.81 MB (big ok, Chrome 159),
  J5 454 / 9,788 ms (max module 46,872 B, guest peak 1592 MiB), J1 1199 tests
  / 24 suites, dashboard 1143 tests, audit 240/240 (533 skipped), dist
  **32,959,351 B** (SHA `b07ffda5…`), gate `--extended` **GATE OK**.

## v2.893 — C9: `addr_of!`/`addr_of_mut!` for struct field places

- **Forms:** `let px: *const i32 = std::ptr::addr_of!(p.x);` (read `== n`),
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
- **Implementation/frames:** parser markers `\\u{1}addrF:var:field` /
  `\\u{1}addrFm:var:field` (nested `p.inner.a` via `var` path),
  `parse_addr_of_macro` (106 -> **133**) accepts `FieldGet` and `Var`; `&` arm
  in `parse_unary_and_cast` handles `Cast(FieldGet)` as field address;
  typecheck `field_addr_parts` + `origin_slot_idx` (`@slot:` write-back),
  `field_addr_info` (**78**, resolves slot/type via `env_multi(var)` +
  `foff`), `addr_auto_field` (**106**) allocates cell and `StoreAtTy`,
  `addr_auto_method` (45 -> **88**), `ptr_init_addr` (50 -> **62**) converts
  `FieldGet` into `addrFm`, `ptr_source_elem` (101 -> **122**) validates field
  type, `check_let_ptr` registers slot-orig; write-back in deref store, free
  `ptr::write` and `swap_origin_writeback` (68 -> **83**). `infer_methodcall`
  **12621 -> 12633**, `infer_chain` **13,969**, `check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973,
  `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159, gz
  **3.81 MB**); guest **1,199/1,591 MiB** (reserve **457**).
- **Boundaries:** `addr_of!`/`addr_of_mut!` only variables and scalar struct
  fields (String/struct fields and index places rejected); `offset_of!` only
  `repr(C)` struct fields; inline asm outside the 1.0 subset; D4 host
  imports/lazy mount stay open.
- **Regression:** `c9_addr_of_field_rustc_parity`: `run(0)` **16383**,
  `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766** (14 checks/bits:
  `addr_of!` i32/i64/nested read, `addr_of_mut!` i32/nested write+read, i64
  writes `p.y`/`p.inner.b`, `&p.x` read, `&mut p.x as *mut` write, `ptr::write`
  field write, `ptr::swap` two field pointers, f64 read/write) — rustc
  identical — plus three trap parities (`boom1` panic after field `addr_of!`
  read, `boom2` panic after `addr_of_mut!` write, `boom3` OOB `v[*q]` with
  field-pointer value; rustc true x3, WASM 3x unreachable) and four negative
  checks.
- **Numbers:** 1131 tests (compile_fail **157**, regressions **772**), selfhost
  **9/9** (`whole` **32,923,980 B**, valid; `selfhost_run_smoke` 32,464,194 B),
  fixpoint **c2 == c3 = 32,928,974 B** (c1 32,929,637; 86.2 s), guest
  **1199/1591 MiB** (reserve 457), browser gz 3.81 MB (big ok, Chrome 159),
  J5 454 / 8,396 ms (max module 46,872 B, guest peak 1591 MiB), J1 1198 tests
  / 24 suites, dashboard 1142 tests, audit 240/240 (532 skipped), dist
  **32,929,637 B** (SHA `66823286…`), gate `--extended` **GATE OK**.

## v2.892 — C9 rest: nested `offset_of!`, `transmute` turbofish literals, `addr_of!`/`addr_of_mut!`

- **Forms:** `std::mem::offset_of!(Outer, mid)`, `offset_of!(Outer, mid.inr)`,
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
  `transmute::<f64, i32>(1.0)` -> `transmute: groessen 8 != 4`.
- **Implementation/frames:** parser `parse_offset_of_tail` (94 -> **113**)
  parses dot paths and sums offsets via `repr_fty`; `parse_struct` fills
  `repr_fty` parallel to `repr_fnames`/`repr_foffs`; `first_generic_ty_name`
  (**34**) + `suffix_literal_expr` (**82**, incl. `Unary Neg`) set the default
  literal suffix to `T` for `transmute::<T, U>(literal)`; `parse_addr_of_macro`
  (**106**) creates `\\u{1}addrA:`/`\\u{1}addrMa:` markers; typecheck
  `addr_auto_method` (**45**) + `addr_of_auto_var` (**203**) resolve the variable
  type (scalar cell via `alloc`/`StoreAtTy`, struct/enum via
  `addr_of_multi_var`), `ptr_source_elem` (84 -> **101**) checks the pointer
  type, `check_let_ptr` (188 -> **195**) registers `orig` for mut write-back.
  `infer_methodcall` **12590 -> 12621**, `infer_chain` **13,969**,
  `check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305, `check_for_iter`
  4,663, `str_slots` 7,973, `check_stmt` 941, `infer_matche` 2,040. Lexer
  builtin list extended by `addr_of`/`addr_of_mut`. Browser `big ok`
  (Chrome 159, gz **3.80 MB**); guest **1,198/1,590 MiB** (reserve **458**).
- **Boundaries:** `offset_of!` only `repr(C)` struct fields; `addr_of!`/
  `addr_of_mut!` only simple variables (field places rejected); inline asm
  stays outside the 1.0 subset; D4 host imports/lazy mount, unions/`repr` rest
  stay open.
- **Regression:** `c9_nested_offset_transmute_addr_rustc_parity`: `run(0)`
  **16383**, `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766**
  (14 checks/bits: `offset_of!` `mid`/`mid.inr`/`mid.inr.b`/`mid.z`/`arr`,
  `size_of` Outer, `transmute` f32 1.0/-0.0, u64/i64 1, f32 2.5f32,
  `addr_of!` read, `addr_of_mut!` write-back, `addr_of!` parameter,
  struct `addr_of!` + `*pp` field) — rustc identical — plus three trap parities
  (`boom1` panic after nested `offset_of!`, `boom2` panic after
  `transmute::<f32,i32>(1.0)`, `boom3` panic after `addr_of_mut!` write; rustc
  true x3, WASM 3x unreachable) and four negative checks.
- **Numbers:** 1130 tests (compile_fail **157**, regressions **771**), selfhost
  **9/9** (`whole` **32,897,202 B**, valid; `selfhost_run_smoke` 32,437,416 B),
  fixpoint **c2 == c3 = 32,902,196 B** (c1 32,902,859; 84.3 s), guest
  **1198/1590 MiB** (reserve 458), browser gz 3.80 MB (big ok, Chrome 159),
  J5 454 / 7,815 ms (max module 46,872 B, guest peak 1590 MiB), J1 1197 tests
  / 24 suites, dashboard 1141 tests, audit 240/240 (531 skipped), dist
  **32,902,859 B** (SHA `8f36e05f…`), gate `--extended` **GATE OK**.

## v2.891 — custom struct/enum + String in unannotated tuple `if` expressions

- **Forms:** `let t = if n > 0 { (p1, "a") } else { (p2, "b") };`
  (struct + String literals), `let s2: String = t2.1;`, String first
  `("e", p5)` vs `("f", p6)`, String variables `(p7, s8a)` vs `(p8, s8b)`,
  `format!` branches, destructuring `let (p13, s6) = t6;`, enum + String
  `(e1, "o")` vs `(e2, "p")` with `matches!(t7.0, E::A(_))`, struct + String
  + mixed i64 suffix `(p14, String::from("q"), 1)` vs
  `(p15, String::from("r"), 2i64)`, scalar + String var
  `(p16, 7, s9a)` vs `(p17, 8i64, s9b)`, String first vars
  `(s10a, p18)` vs `(s10b, p19)` + `let s10: String = t10.0;`,
  `"w".to_string()` literals, String methods on `t12.1`
  (`len`/`starts_with`/`ends_with`/`contains`), assignment to marker String
  field `t13.1 = format!("z{}", n);`, `format!("{}:{}", t14.0.y, t14.1)`.
  Negative: String-vs-i32 mismatch `(p1, "a")`/`(p2, 5)` -> `tuple-literal ...`,
  P-vs-Q mismatch -> `tuple-literal ...`, String field as i32
  `let z: i32 = t.1;` -> `string-feld ... noch nicht unterstuetzt`,
  destructuring arity `let (p3, s3, z) = t;` -> `let-tuple: 3 namen, aber 2 werte`.
- **Implementation/frames:** `ensure_tup_marker_struct` (108 -> **123**) handles
  element name `String` (custom `"String"`, `tys: Ty::Str`, width 2, slots
  `[I32, I32]`); `merge_tuple_if_markers` **117**, `tup_marker_from_expr`
  **148**, `if_tuple_marker` **125** and `let_tuple_var_parts` **397** stay
  unchanged. Top unchanged: `FnCx::infer_chain` **13,969**,
  `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,973,
  `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159, gz
  **3.80 MB**); guest **1,196/1,587 MiB** (reserve **461**).
- **Boundaries:** target after double index, mixed custom types `P`/`Q` in
  tuple `if` rejected, `if` without `else` as struct value, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `tuple_if_custom_string_rustc_parity`: `run(0)` **16383**,
  `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766** (14 checks/bits:
  String literals, String field let, String first, String variables, format!
  branches, destructuring, enum+String, struct+String+suffix i64, scalar+String
  var, String first vars+annotation, to_string literals, String methods, String
  field assignment, format! composition) — rustc identical — plus three trap
  parities (`boom1` OOB `v[t.0.x]` after tuple-if, `boom2` panic in pre-statement
  `boomf(n)` of the tuple-if branch, `boom3` panic after String comparison
  `t.1 == "a"`; rustc true x3, WASM 3x unreachable) and four negative checks
  (String-vs-i32, P-vs-Q, String field as i32, destructuring arity).
- **Numbers:** 1129 tests (compile_fail **157**, regressions **770**), selfhost
  **9/9** (`whole` **32,782,302 B**, valid; `selfhost_run_smoke` 32,322,516 B),
  fixpoint **c2 == c3 = 32,787,295 B** (c1 32,787,959; 109.8 s), guest
  **1196/1587 MiB** (reserve 461), browser gz 3.80 MB (big ok, Chrome 159),
  J5 454 / 7,642 ms (max module 46,872 B, guest peak 1587 MiB), J1 1196 tests
  / 24 suites, dashboard 1140 tests, audit 240/240 (530 skipped), dist
  **32,787,959 B** (SHA `d3ead035…`), gate `--extended` **GATE OK**.

## v2.890 — tuple target assignments on `Vec<Struct/Enum>` elements

- **Forms:** `(vs[0], vs[1]) = (Inner { a: n + 10, b: format!("q{}", n) },
  Inner { a: n + 11, b: String::from("z") });` (local `Vec<Struct>`),
  `let x: Inner = ...; (vs[0], h2.ps[1]) = (x, Inner { ... });` (struct variable
  + literal), `let t = (Inner { .. }, Inner { .. }); (vs[0], vs[1]) = t;`
  (tuple-local source), `let mut ii = 1; (vs[ii as usize], ii) = (Inner { ... }, 2);`
  (dynamic index + var write with old `ii`), `(ou.mid.xs[0], ou.mid.xs[1]) = (...);`
  (nested field vec), Copy structs `#[derive(Clone, Copy)] struct Pair { x, y }`
  with `(vp[0], vp[1]) = (vp[1], vp[0]);` and `(hp.ps[0], hp.ps[1]) = (vp[1], vp[0]);`,
  Copy enums `#[derive(Clone, Copy)] enum E { A(i32), B }` with
  `(ve[0], ve[1]) = (E::A(n + 60), E::B);` + `if let`, enum swap, field-vec
  enums `(he.es[0], he.es[1]) = (E::A(n + 70), E::B);`, 4-target mix
  `(vs[0], ve[0], k, s) = (...)` (struct/enum/i32/String), wildcard
  `(vs[0], _, h2.ps[1]) = (...)`.
- **Implementation/frames:** `assigntuple_vec_custom_name` (**115**) resolves the
  VecNamed element type locally/field-vec via `named_name` and
  `struct_pos_by_name`/`enum_pos_by_name` (`@` markers rejected);
  `assigntuple_target_ty` (445 -> **455**) returns the unit sentinel for custom
  targets; `assigntuple_synths` (820 -> **834**) creates custom temps with
  `ty_name: Some(cname)` instead of `ty`; the existing `StoreIndex`/
  `StoreFieldIndex` paths write struct/enum values. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941, `infer_matche`
  2,040. Browser `big ok` (Chrome 159, gz **3.80 MB**); guest **1,196/1,587
  MiB** (reserve **461**).
- **Boundaries:** target after double index, mixed custom types `P`/`Q` and
  custom+String in tuple `if` rejected, `if` without `else` as struct value,
  guards with pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `tuple_target_vec_custom_rustc_parity`: `run(0)` **16383**,
  `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766** (14 checks/bits:
  String-struct literals, struct variable+literal, tuple-local source, dynamic
  index+old `ii`, nested field vec, Copy-struct swap, field Pair copy,
  Vec<Enum> with if-let, enum swap, field-vec enums, 4-target mix
  struct/enum/i32/String, wildcard targets) — rustc identical — plus three trap
  parities (`boom1` OOB `vs[5]` in local Vec<Struct> target, `boom2` OOB
  `h2.ps[5]` in field-vec target, `boom3` panic in RHS call `mkboom(1)` before
  assignment; rustc true x3, WASM 3x unreachable) and four negative checks
  (immutable local Vec, immutable field vec, unknown field `h2.zz[0]`, type
  mismatch `(1, 2)`).
- **Numbers:** 1128 tests (compile_fail **157**, regressions **769**), selfhost
  **9/9** (`whole` **32,781,788 B**, valid; `selfhost_run_smoke` 32,322,002 B),
  fixpoint **c2 == c3 = 32,787,681 B** (c1 32,787,445; 107.8 s), guest
  **1196/1587 MiB** (reserve 461), browser gz 3.80 MB (big ok, Chrome 159),
  J5 454 / 7,847 ms (max module 46,872 B, guest peak 1587 MiB), J1 1195 tests
  / 24 suites, dashboard 1139 tests, audit 240/240 (529 skipped), dist
  **32,787,445 B** (SHA `24b01e2d…`), gate `--extended` **GATE OK**.

## v2.889 — deeper tuple target paths (multi-field chains after index and double indices)

- **Forms:** `(h2.ps[0].d.b, md.inner.a) = (format!("q{}", n), n + 10);` (multi-field
  chain after index + String), `(h2.ps[0].d.k, h2.ps[1].d.k) = (n + 20, n + 21);`
  (two fields after index), local `Vec<Struct>` element fields
  `(vs[0].d.b, vs[0].d.k) = (format!("s{}", n), n + 30);` + `let sv: String = vs[0].d.b.clone();`,
  double indices `(vv[0][1], vv[1][0]) = (n + 40, n + 41);`, double index + var
  write `let mut a = 1; (vv[0][a as usize], a) = (n + 50, 2);` (old a value), mixed
  String+double index, swap `(h2.ps[0].d.k, h2.ps[1].d.k) = (h2.ps[1].d.k, h2.ps[0].d.k);`,
  wildcard `(h2.ps[0].d.k, _, h2.ps[1].d.k) = (n + 70, 999, n + 71);`, chain
  before index `(md.inner.d.b, md.inner.d.k) = (format!("m{}", n), n + 80);`.
  Negative: unknown deep subfield `h2.ps[0].d.z` -> `feld-ziel ... nicht gefunden`,
  target after double index `vv[0][1].x` -> `ziel ... nicht unterstuetzt`,
  immutable deep target -> `variable 'h2' ist nicht mutable`, `Vec<Struct>`
  index target without subfield still `vec-element-ziel ... braucht feld`.
- **Implementation/frames:** `assigntuple_decode_segs` (**34**) decodes
  fields/idx1/idx2/trailing; `assigntuple_struct_path_ty` (**179**) resolves
  dotted paths via `struct_path_parent` (scalar/String); `assigntuple_target_ty`
  (409 -> **445**) handles nidx 1/2, trailing paths and `Vec<Vec<scalar>>`
  inner types; `assigntuple_synths` (738 -> **820**) synthesizes `AssignField`
  (dotted var), `StoreFieldIndex`, `StoreIndexField`, `StoreFieldElemField`,
  `StoreElemField`, `StoreIndex2`, `StoreIndex`. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,973, `check_stmt` 941, `infer_matche`
  2,040. Browser `big ok` (Chrome 159, gz **3.80 MB**); guest **1,196/1,587
  MiB** (reserve **461**).
- **Boundaries:** `Vec<Struct/Enum>` index targets without subfield, target
  after double index, mixed custom types `P`/`Q` and custom+String in tuple `if`
  rejected, `if` without `else` as struct value, guards with pending/side-effect
  format (rejected), D4 host imports/lazy mount, unions/`repr`/inline asm stay
  open.
- **Regression:** `tuple_target_deep_paths_rustc_parity`: `run(0)` **1023**,
  `run(1)` **1023**, `run(2)` **1023**, `run2(2)` **2046** (10 checks/bits:
  2-field path String+nested field, two fields after index, local Vec<Struct>
  element fields+String clone, double index, double index+var old value,
  String+double index, swap, wildcard, chain before index String+i32, String
  chains on element fields) — rustc identical — plus three trap parities
  (`boom1` OOB `h2.ps[5].d.k` in deep target, `boom2` OOB `vv[0][5]` in double
  index target, `boom3` panic in RHS call before deep target; rustc true x3,
  WASM 3x unreachable) and three negative checks (immutable deep target,
  unknown deep subfield, target after double index).
- **Numbers:** 1127 tests (compile_fail **157**, regressions **768**), selfhost
  **9/9** (`whole` **32,758,492 B**, valid; `selfhost_run_smoke` 32,298,706 B),
  fixpoint **c2 == c3 = 32,763,485 B** (c1 32,764,149; 108.0 s), guest
  **1196/1587 MiB** (reserve 461), browser gz 3.80 MB (big ok, Chrome 159),
  J5 454 / 9,948 ms (max module 46,872 B, guest peak 1587 MiB), J1 1194 tests
  / 24 suites, dashboard 1138 tests, audit 240/240 (528 skipped), dist
  **32,764,149 B** (SHA `057a183a…`), gate `--extended` **GATE OK**.

## v2.888 — direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`)

- **Forms:** `if h2.ps[0].b == format!("p{}", n) { ... }` (comparison, `!=`),
  dynamic index `h2.ps[(n * 0) as usize].b`, `let s = h2.ps[0].b.clone();`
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
- **Implementation/frames:** `str_slots` (7,939 -> **7,973**) delegates the new
  `FieldElemField` arm to helper `field_elem_str_slots` (**274**) which resolves
  `field_vec_base` and `struct_path_parent`, checks the String type and index,
  and loads ptr/len via `checked_load_at`; `is_str_operand` (809 -> **815**)
  recognizes `FieldElemField` strings via helper `field_elem_str_is` (**147**,
  `field_vec_base_loc` + `struct_path_parent`). Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `check_stmt` 941, `infer_matche` 2,040. Browser
  `big ok` (Chrome 159, gz **3.79 MB**); guest **1,195/1,586 MiB** (reserve
  **462**).
- **Boundaries:** deeper tuple-target combinations (two indices/multi-field
  chain after index) -> `ziel ... nicht unterstuetzt`, no `Vec<Struct/Enum>`
  index targets without subfield, mixed custom types `P`/`Q` and custom+String
  in tuple `if` rejected, `if` without `else` as struct value, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `field_vec_struct_string_subfield_rustc_parity`: `run(0)`
  **16383**, `run(1)` **16383**, `run(2)` **16383**, `run2(2)` **32766**
  (14 checks/bits: fixed-index compare, dynamic-index compare, clone-let, format
  arg, starts_with, ends_with, contains, concat, field-vec in other struct,
  nested subfield `d.b`, nested other-struct `od{}`, write+compare, tuple-target
  String subfield + compare, annotated nested let) — rustc identical — plus
  three trap parities (`boom1` OOB `h2.ps[5].b` read, `boom2` panic after
  String subfield comparison, `boom3` OOB `h2.ps[5].b = ...` write; rustc true
  x3, WASM 3x unreachable) and three negative checks (unknown subfield, scalar
  subfield as String, nested scalar subfield as String).
- **Numbers:** 1126 tests (compile_fail **157**, regressions **767**), selfhost
  **9/9** (`whole` **32,744,705 B**, valid; `selfhost_run_smoke` 32,284,919 B),
  fixpoint **c2 == c3 = 32,749,698 B** (c1 32,750,362; 109.8 s), guest
  **1195/1586 MiB** (reserve 462), browser gz 3.79 MB (big ok, Chrome 159),
  J5 454 / 9,939 ms (max module 46,872 B, guest peak 1586 MiB), J1 1193 tests
  / 24 suites, dashboard 1137 tests, audit 240/240 (527 skipped), dist
  **32,750,362 B** (SHA `d043ecfe…`), gate `--extended` **GATE OK**.

## v2.887 — tuple target assignments on nested field chains and field-vec indices

- **Forms:** `(md.inner.a, md.inner.b) = (n + 10, format!("t{}", n));`,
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
  non-vec `md.inner.a[0]` -> `feld 'a' ist kein Vec`.
- **Implementation/frames:** parser `parse_tuple_assign_stmt` (210 -> **256**)
  parses multi-segment targets (ident + loop over `.field`/`[expr]`) and encodes
  them as marker `\u{1}tp:base\u{2}f:field\u{2}i:id...`. Typecheck:
  `assigntuple_path_parts` (**43**) decodes, `assigntuple_parse_idx`,
  `assigntuple_struct_field_ty` (**98**), `assigntuple_owner_struct` (**113**),
  `assigntuple_target_ty` (162 -> **409**) resolves field/index/element-field
  types, `assigntuple_synths` (486 -> **738**) synthesizes `AssignField`
  (dotted var), `StoreFieldIndex`, `StoreIndexField`, `StoreElemField`,
  `StoreIndex`, `Assign`; the existing assignment paths enforce mutability,
  field existence and write access. Top unchanged: `FnCx::infer_chain`
  **13,969**, `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots`
  7,939, `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159,
  gz **3.79 MB**); guest **1,194/1,584 MiB** (reserve **464**).
- **Boundaries:** deeper combinations (two indices, multi-field chain after an
  index) -> `ziel ... nicht unterstuetzt`, no `Vec<Struct/Enum>` index targets
  without a subfield, mixed custom types `P`/`Q` and custom+String in tuple
  `if` rejected, `if` without `else` as struct value, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `tuple_target_nested_fields_field_vecs_rustc_parity`:
  `run(0)` **1023**, `run(2)` **1023**, `run(5)` **1023**, `run2(2)` **2046**
  (10 checks/bits: nested field+i32/String, 3-level+field-vec, field-vec pair,
  dynamic field-vec+var, `Vec<Struct>` element fields, String subfield+field-vec,
  field swap, String chains, 3-target mix, wildcard) — rustc identical — plus
  three trap parities (`boom1` panic in RHS call before nested field assignment,
  `boom2` OOB `md.xs[5]` in field-vec target, `boom3` OOB `h2.ps[5].a` in
  element-field target; rustc true x3, WASM 3x unreachable) and three negative
  checks (immutable nested targets, unknown nested field, index on non-vec
  field).
- **Numbers:** 1125 tests (compile_fail **157**, regressions **766**), selfhost
  **9/9** (`whole` **32,716,196 B**, valid; `selfhost_run_smoke` 32,256,410 B),
  fixpoint **c2 == c3 = 32,721,189 B** (c1 32,721,853; 107.8 s), guest
  **1194/1584 MiB** (reserve 464), browser gz 3.79 MB (big ok, Chrome 159),
  J5 454 / 9,671 ms (max module 46,872 B, guest peak 1584 MiB), J1 1192 tests
  / 24 suites, dashboard 1136 tests, audit 240/240 (526 skipped), dist
  **32,721,853 B** (SHA `38182927…`), gate `--extended` **GATE OK**.

## v2.886 — `split_at` Vec annotations `(&[T], &[T])`

- **Forms:** `let (a, b): (&[i32], &[i32]) = v.split_at(n as usize);` (lengths
  and indexing of both halves), `let (mut c, d): (&[i32], &[i32]) = v2.split_at((n + 1) as usize);`,
  `Vec<String>` with `(&[String], &[String])` incl. `x[0] == "a"`/`y[0] == "c"`,
  `Vec<u8>` with `(&[u8], &[u8])` incl. `p[1] == 2u8 && q[0] == 3u8` (U8/I32
  normalization), field vec `let (f1, f2): (&[i32], &[i32]) = h.v.split_at(n as usize);`
  (`Holder { v: Vec<i32> }`), String `split_at` still with `(&str, &str)`,
  fixed index `v3.split_at(2)` with `g1[0] == 7 && g1[1] == 8 && g2[0] == 9 && g2[2] == 11`.
  Negative: wrong element type `(&[i64], &[i64])` on `Vec<i32>` ->
  `annotation erwartet 'Vec<i64>', aber wert ist 'Vec<i32>'`, scalar annotation
  `(i32, i32)`/`(String, String)` -> `annotation erwartet 'kein Vec'`, arity 3
  -> `annotation hat 3 elemente, 2 angegeben`. The `(Vec<T>, Vec<T>)` spelling
  is parsed as a subset convenience as well; rustc parity uses `&[T]`.
- **Implementation/frames:** parser `parse_tuple_type_struct` (122 -> **238**)
  parses `Vec<...>` via `parse_vec_elem2` and `&[T]`/`&mut [T]` slice types;
  `synth_tret_struct` takes `isvec`/`vecelem`/`vecname` and creates marker
  fields with `field_vec`/`field_vec_name` (key e.g. `@tret(Vec<i32>,Vec<i32>)`).
  Typecheck: new helper `check_split_vec_ann_types` (**126**) checks two
  annotation elements for `field_vec == et` incl. U8/I32 normalization;
  `split_at_lettuple` (679 -> **678**) calls it instead of rejecting. Top
  unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall`
  **12,590**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,939, `check_stmt` 941, `infer_matche`
  2,040. Browser `big ok` (Chrome 159, gz **3.78 MB**); guest **1,192/1,582
  MiB** (reserve **466**).
- **Boundaries:** no nested field chains (`s.a.b`), no field-vec indices
  (`s.v[i]`), no `Vec<Struct/Enum>` index targets/custom split (still only
  `Vec<scalar/String>`), mixed custom types `P`/`Q` and custom+String in tuple
  `if` rejected, `if` without `else` as struct value, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `split_at_vec_annotation_rustc_parity`: `run(0)` **941**,
  `run(1)` **941**, `run(2)` **1023**, `run2(2)` **2046** (10 checks/bits: i32
  lengths, n==2 indexing, mut slice bindings, String vec lengths, String
  elements, u8 lengths, u8 elements, field vec, String split_at annotation,
  fixed index with g1/g2 indexing) — rustc identical — plus three trap parities
  (`boom1` OOB `split_at(5)` on Vec length 3, `boom2` panic in the branch after
  annotated `split_at(1)`, `boom3` OOB index `b[5]` on the second half; rustc
  true x3, WASM 3x unreachable) and three negative checks (element type `i64`
  instead of `i32`, scalar annotation on Vec, arity 3).
- **Numbers:** 1124 tests (compile_fail **157**, regressions **765**), selfhost
  **9/9** (`whole` **32,648,438 B**, valid; `selfhost_run_smoke` 32,188,652 B),
  fixpoint **c2 == c3 = 32,653,431 B** (c1 32,654,095; 109.5 s), guest
  **1192/1582 MiB** (reserve 466), browser gz 3.78 MB (big ok, Chrome 159),
  J5 454 / 10,018 ms (max module 46,872 B, guest peak 1582 MiB), J1 1191 tests
  / 24 suites, dashboard 1135 tests, audit 240/240 (525 skipped), dist
  **32,654,095 B** (SHA `915c4fd7…`), gate `--extended` **GATE OK**.

## v2.885 — custom struct/enum elements in unannotated tuple `if` expressions

- **Forms:** `let t = if n > 0 { (p1, e1) } else { (p2, e2) };` (struct + enum
  variables, then `t.0.x`/`t.1` and destructuring `let (p3, e3) = t;`),
  `if n > 0 { (p4a, E::B) } else { (p4b, E::A(n)) }` (enum literals), direct
  tuple literals `(P { x: n + 5, y: 1 }, E::A(n + 6))` vs
  `(P { x: n + 7, y: 2 }, E::B)`, custom + mixed default/suffix literals
  `(p6a, 1)` vs `(p6b, 2i64)` (default i32 -> i64), scalar-mixed first
  `(1, p7a)` vs `(2i64, p7b)`, custom + float mix `(p8a, 1.5)` vs
  `(p8b, 2.5f32)` (default f64 -> f32), `let p9c: P = t9.0; let e9c: E = t9.1;`,
  direct destructuring `let (p10, e10) = if n > 0 { (p10a, E::A(n)) } else { (p10b, E::B) };`,
  `t.0.x`/`t.0.y` field access, `F::Y(String)` payload with `if let F::Y(y)`,
  struct with String field `PN { name, k }` incl. `tn.0.name == format!(...)`,
  copy of the marker struct `let u13 = t13;`. Mismatches P/Q, E/F and
  scalar-vs-String are rejected.
- **Implementation/frames:** `tup_marker_from_expr` (140 -> **148**) carries
  custom names from `vec_hint_classify` into the marker (`@tret(P,E)`) instead
  of rejecting them; `merge_tuple_if_markers` (105 -> **117**) passes equal
  custom names through and combines default int/float with the counterpart;
  `ensure_tup_marker_struct` (67 -> **108**) parses element names, resolves
  struct/enum slots via `struct_slots_idx`/`enum_slots_idx` and builds
  `customs`/`tys`/`widths`/`allslots` for `ensure_tup_local_struct`.
  `if_tuple_marker` stays **125**. Top unchanged: `FnCx::infer_chain`
  **13,969**, `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots`
  7,939, `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159,
  gz **3.78 MB**); guest **1,192/1,581 MiB** (reserve **467**).
- **Boundaries:** no nested field chains (`s.a.b`), no field-vec indices
  (`s.v[i]`), no `Vec<Struct/Enum>` index targets, mixed custom types `P`/`Q`
  and custom+String in tuple `if` rejected, `if` without `else` as struct
  value, `split_at` Vec annotation, guards with pending/side-effect format
  (rejected), D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Regression:** `tuple_if_custom_elements_rustc_parity`: `run(0)` **4095**,
  `run(2)` **4095**, `run(5)` **4095**, `run2(5)` **8190** (12 checks/bits:
  struct+enum variable tuple-if with destructuring, enum literals in tuple-if,
  direct literals, custom+default/suffix i64, scalar-mixed first + struct,
  custom+float mix, annotated `t.0`/`t.1` reads, direct destructuring from
  tuple-if, `t.0.x` field access, `F::Y(String)` payload, `PN` String field,
  marker struct copy) — rustc identical — plus three trap parities (`boom1`
  panic in the struct literal field of the selected then branch, `boom2` OOB
  index `v[t.0.x]` after tuple-if, `boom3` panic in the `if let` arm on the
  tuple-if enum; rustc true x3, WASM 3x unreachable) and three negative checks
  (struct mismatch P/Q, enum mismatch E/F, scalar-vs-String mismatch).
- **Numbers:** 1123 tests (compile_fail **157**, regressions **764**), selfhost
  **9/9** (`whole` **32,629,988 B**, valid; `selfhost_run_smoke` 32,170,202 B),
  fixpoint **c2 == c3 = 32,634,981 B** (c1 32,635,645; 111.1 s), guest
  **1192/1581 MiB** (reserve 467), browser gz 3.78 MB (big ok, Chrome 159),
  J5 454 / 9,716 ms (max module 46,872 B, guest peak 1581 MiB), J1 1190 tests
  / 24 suites, dashboard 1134 tests, audit 240/240 (524 skipped), dist
  **32,635,645 B** (SHA `d7d1eb34…`), gate `--extended` **GATE OK**.

## v2.884 — custom struct/enum elements in tuple locals and destructuring

- **Forms:** `let t = (p, e); let (p2, e2) = t;` (struct + enum payload, then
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
  `let p2: P = t.0;` already worked before.
- **Implementation/frames:** `let_tuple_var_parts` (292 -> **397**) handles
  custom elements: struct via `struct_pos_by_name` (slot copy into fresh
  locals, `env_define_multi` with `CompositeId::Struct`, values as
  `FieldGet`), enum via `enum_pos_by_name` (single-slot
  `VarEntry::Single` with `enum_hint = 1 + ei` respectively multi
  `CompositeId::Enum` with slot copies), unknown custom name as error.
  `check_stmt1_lettuple` (476 -> **642**) detects custom elements in the
  `TupleLit` path (`StructLit`/`EnumLit` or `Var` with
  `CompositeId::Struct`/`Enum`), synthesizes `let \\u{1}tlitN = (..)`,
  checks it via `check_stmt1`, calls `let_tuple_var_parts` and pushes both
  statements into `pending`. Top unchanged: `FnCx::infer_chain` **13,969**,
  `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,305, `check_for_iter` 4,663, `str_slots` 7,939,
  `check_stmt` 941, `infer_matche` 2,040. Browser `big ok` (Chrome 159, gz
  **3.78 MB**); guest **1,192/1,581 MiB** (reserve **467**).
- **Boundaries:** no nested field chains (`s.a.b`), no field-vec indices
  (`s.v[i]`), no `Vec<Struct/Enum>` index targets, custom struct/enum tuple
  elements in unannotated tuple `if` still rejected, `if` without `else` as
  struct value, `split_at` Vec annotation, guards with pending/side-effect
  format (rejected), D4 host imports/lazy mount, unions/`repr`/inline asm stay
  open.
- **Regression:** `tuple_custom_elements_rustc_parity`: `run(0)` **4095**,
  `run(2)` **4095**, `run(5)` **4095**, `run2(5)` **8190** (12 checks/bits:
  struct+enum destructuring with `if let E::A(v)`, enum `E::B` comparison,
  direct struct/enum literals, 4-target mix, mut bind `p6.x += 10`,
  `t.0.x`/`t.1` field access, wildcard enum bind, wildcard struct bind,
  `let p10: P = t.0`/`let e10: E = t.1`, `F::Y(String)` payload, mutable
  `p12.y`, two struct elements) — rustc identical — plus three trap parities
  (`boom1` panic in the struct literal field before tuple destructuring,
  `boom2` OOB index `v[p2.x]` after destructuring, `boom3` panic in the
  `if let` arm on the destructured enum; rustc true x3, WASM 3x unreachable)
  and three negative checks (duplicate binding `p2`, arity 3 names/2 values,
  struct field `t.0` annotated as enum `E` rejected).
- **Numbers:** 1122 tests (compile_fail **157**, regressions **763**), selfhost
  **9/9** (`whole` **32,624,288 B**, valid; `selfhost_run_smoke` 32,164,502 B),
  fixpoint **c2 == c3 = 32,629,281 B** (c1 32,629,945; 108.4 s), guest
  **1192/1581 MiB** (reserve 467), browser gz 3.78 MB (big ok, Chrome 159),
  J5 454 / 10,835 ms (max module 46,872 B, guest peak 1581 MiB), J1 1189 tests
  / 24 suites, dashboard 1133 tests, audit 240/240 (523 skipped), dist
  **32,629,945 B** (SHA `d60bae60…`), gate `--extended` **GATE OK**.

## v2.883 — tuple target assignments on struct fields and Vec indices

- **Forms:** `(p.x, p.y) = (n, n + 1);`, field swap `(p.x, p.y) = (p.y, p.x);`,
  Vec index swap `(v[0], v[2]) = (v[2], v[0]);`, call into mixed targets
  `(v[1], p.x) = mkpair(n);`, String field + i32 `(p.name, k) = mks(n);`,
  `Vec<String>` index + String swap
  `(vs[0], q) = (q.clone(), vs[1].clone());`, 3-target mix
  `(a, v2[1], p.y) = (n + 5, n + 6, n + 7);`, dynamic indices
  `(v3[n as usize], v3[(n + 1) as usize]) = (100, 200);`, index plus variable
  write `(v3[i as usize], i) = (n + 9, 2);` (old i for the index), String field
  + String var `(p.name, q) = (format!("z{}", n), String::from("w"));`,
  wildcard `(x, _, y) = (n + 20, 99, n + 21);`, field-to-field
  `(p2.name, p2.x) = (p.name.clone(), p.y);`.
- **Implementation/frames:** targets are encoded in `AssignTuple.names` as
  markers (`\u{1}tf:var:field` / `\u{1}ti:var:indexId`); parser `tuple_assign_ahead`
  (73 -> **67**) scans balanced parentheses instead of an ident list only and
  `parse_tuple_assign_stmt` (117 -> **210**) parses `var`, `var.field`,
  `var[expr]`. Typecheck: `assigntuple_field_parts` (**38**) /
  `assigntuple_index_parts` (**46**), `assigntuple_target_ty` (56 -> **162**)
  resolves struct field types (scalar/String; Vec/Option fields rejected) and
  `Vec<scalar/String>` index elements, `assigntuple_synths` (398 -> **486**)
  evaluates the RHS into temps first and emits
  `Stmt::AssignField`/`Stmt::StoreIndex`/`Stmt::Assign` in order; mutability and
  field existence are enforced through the existing statement paths. Top
  unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,939, `check_stmt` 941. Browser `big ok`
  (Chrome 159, gz **3.78 MB**); guest **1,191/1,580 MiB** (reserve **468**).
- **Boundaries:** no nested field chains (`s.a.b`), no field-vec indices
  (`s.v[i]`), no `Vec<Struct/Enum>` index targets, tuple elements custom
  struct/enum, `if` without `else` as struct value, `split_at` Vec annotation,
  guards with pending/side-effect format (rejected), D4 host imports/lazy
  mount, unions/`repr`/inline asm stay open.
- **Regression:** `tuple_target_fields_indexes_rustc_parity`: `run(0)` **3967**,
  `run(2)` **3967**, `run(5)` **4095**, `run2(5)` **8190** (12 checks/bits: field
  literals, field swap, Vec index swap, call into mixed targets, String
  field+i32 call, Vec<String>/String swap, 3-target mix, dynamic indices,
  index+var write, String field+String var, wildcard, field-to-field; n=0/2
  miss bit 128 because the dynamic indices write 0/1 instead of 5/6) — rustc
  identical — plus three trap parities (`boom1` panic in RHS call before field
  assignment, `boom2` OOB read `v[5]` in the RHS of an index target, `boom3`
  OOB read in the RHS after field/index target; rustc true x3, WASM 3x
  unreachable) and three negative checks (immutable struct field, immutable
  Vec index, unknown field target).
- **Numbers:** 1121 tests (compile_fail **157**, regressions **762**), selfhost
  **9/9** (`whole` **32,598,844 B**, valid; `selfhost_run_smoke` 32,139,058 B),
  fixpoint **c2 == c3 = 32,603,837 B** (c1 32,604,501; 131.3 s), guest
  **1191/1580 MiB** (reserve 468), browser gz 3.78 MB (big ok, Chrome 159),
  J5 454 / 10,051 ms (max module 46,872 B, guest peak 1580 MiB), J1 1188 tests
  / 24 suites, dashboard 1132 tests, audit 240/240 (522 skipped), dist
  **32,604,501 B** (SHA `9adc6b58…`), gate `--extended` **GATE OK**.

## v2.882 — literal `Some(..)`/`None` scrutinees in `match`/`if let`

- **Forms:** `let v1: i32 = match Some(n + 1) { Some(x) => x * 2, None => -1 };`,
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
- **Implementation/frames:** parser: `parse_match_call_expr` takes `as_stmt`
  (257 -> **283**); `desugar_mcall_optlit` (**669**) turns `Some(..)` into a
  block with synthetic `let \u{1}olN = Some(...)` + `MatchE` (or `Stmt::Match`
  in statement mode); `mcall_arms_to_marm` (**501**) maps
  `SomeBind`/`NonePat`/`SomeEnum`/`SomeLit` (the latter as synthetic bind +
  guard `synth == lit`) and wild, rejecting only `SomeEnumNested`/`ResOk`/
  `ResErr`; `build_none_selected` (**337**) selects None/wild arms for `None`
  incl. guard if chain and reports `match None: None- oder _-arm fehlt`;
  `match_call_ahead` routes `match None {`. Typecheck:
  `check_stmt_iflet_optlit` (**371**) handles statement `if let` with `Some(..)`
  (synthetic let + `Stmt::Match`) and `None` (selected then/else branch);
  `check_stmt` (1262 -> **941**) and `check_stmt1_let` (1079 -> **778**) shrank
  by extracting `check_let_block_init` (**393**). **Block-init pending fix:**
  pre-statements of a block initializer are taken out of `self.pending` before
  tail inference and sequenced in a true-if wrapper before the tail statement;
  previously `match_arm_body` (in `infer_matche`) stole these outer init
  statements into the arm body, so
  `{ let o = Some(n + 3); match o { Some(x) => x, None => 0 } }` returned 0
  instead of `n + 3`. Selfhost fixes: no `some: false` bool pattern, no
  `acc.clone()` on `Option<Expr>`, no `match &arm.guard`. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,939, `infer_matche` 2,040. Browser
  `big ok` (Chrome 159, gz **3.77 MB**); guest **1,190/1,579 MiB** (reserve
  **469**).
- **Boundaries:** tuple target only plain variables (not fields/indexes),
  tuple elements custom struct/enum, `if` without `else` as struct value,
  `split_at` Vec annotation, guards with pending/side-effect format (rejected),
  D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Regression:** `literal_option_scrutinee_rustc_parity`: `run(0)` **131071**,
  `run(2)` **131071**, `run(5)` **131071**, `run2(5)` **262142** (17 checks:
  Some(expr)-i32, Some(format!)-String, if-let Expr Some, if-let Expr None,
  match None, match None with guards, Some(Enum)-i32, Some(Enum)-String,
  literal patterns Some(2)/Some(5)/Some(x), statement match Some(n) with
  literal arms, statement if-let Some(n+10), statement if-let String payload,
  statement if-let Some(Enum), statement if-let None else, Some(String::from),
  Some(E::B), Some(7) literal) — rustc identical — plus three trap parities
  (`boom1` panic in the Some literal expression before the match, `boom2`
  panic in the selected None arm of `match None`, `boom3` OOB index after
  `match Some(n)`; rustc true x3, WASM 3x unreachable) and three negative
  checks (`match None` without None/_ arm, `match Some(5)` without Some arm,
  arm type mismatch).
- **Numbers:** 1120 tests (compile_fail **157**, regressions **761**), selfhost
  **9/9** (`whole` **32,577,608 B**, valid; `selfhost_run_smoke` 32,117,822 B),
  fixpoint **c2 == c3 = 32,582,601 B** (c1 32,583,265; 109.6 s), guest
  **1190/1579 MiB** (reserve 469), browser gz 3.77 MB (big ok, Chrome 159),
  J5 454 / 10,737 ms (max module 46,872 B, guest peak 1579 MiB), J1 1187 tests
  / 24 suites, dashboard 1131 tests, audit 240/240 (521 skipped), dist
  **32,583,265 B** (SHA `3fa682ac…`), gate `--extended` **GATE OK**.

## v2.881 — unannotated tuple `if` expressions with mixed default/suffix literals

- **Forms:** `let t1 = if n > 0 { (n, 1) } else { (n, 2i64) };` (default i32 +
  suffix i64 -> marker `@tret(i32,i64)`, branch coercion), suffix first
  `if n > 0 { (n, 3i64) } else { (n, 4) }`, cast branch
  `(n as i64, 1)` vs `(n as i64, 2i64)`, float
  `if n > 0 { (n, 1.5) } else { (n, 2.5f32) }` (default f64 -> f32), float
  suffix first `(n, 3.5f32)` vs `(n, 4.5)`, negative default
  `(n, -1)` vs `(n, 2i64)`, multi-element mix
  `(1, 2.5, -3)` vs `(4i64, 5.5f32, 6i64)`, destructuring
  `let (a8, b8) = if n > 0 { (n, 7) } else { (n, 8i64) };`.
- **Validation:** explicit mismatches are still rejected (`1i32` vs `2i64`,
  `1.5f64` vs `2.5f32`, `1` vs `String::from("x")`): branch checking against
  the merged marker enforces suffix/type matching.
- **Boundaries:** tuple target only plain variables (not fields/indexes),
  tuple elements custom struct/enum, `if` without `else` as struct value,
  literal scrutinees `Some(..)`/`None`, `split_at` Vec annotation, guards with
  pending/side-effect format (rejected), D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** `if_tuple_marker` (122 -> **125**) calls
  `merge_tuple_if_markers` (**105**) on marker mismatch; it compares both
  `TupleLit` elements via `vec_hint_classify` and merges default int i32 + i64
  -> i64 respectively default float f64 + f32 -> f32, otherwise false. Helpers
  `tuple_default_int` (**39**) and `tuple_default_float` (**39**) recognize
  `IntLit`/`FloatLit` with `suffix Unit` incl. unary neg. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663, `str_slots` 7,939. Browser `big ok` (Chrome 159, gz
  **3.76 MB**); guest **1,185/1,573 MiB** (reserve **475**).
- **Regression:** `tuple_if_mixed_literals_rustc_parity`: `run(0)` **255**,
  `run(2)` **255**, `run(5)` **255**, `run2(5)` **510** (8 checks/bits:
  default-i32/suffix-i64, suffix-first, cast branch, default-f64/f32,
  float-suffix-first, negative default, 3-element mix, destructuring) — rustc
  identical — plus three trap parities (`boom1` panic in selected then branch
  with `boomf(n) as i64` mixed with default `2`, `boom2` panic in else branch
  with default `1` mixed with `boomf(n + 1) as i64`, `boom3` panic after
  destructuring the mixed tuple; rustc true x3, WASM 3x unreachable) and three
  negative checks (explicit `1i32` vs `2i64`, `1.5f64` vs `2.5f32`,
  `1` vs `String::from("x")`).
- **Numbers:** 1119 tests (compile_fail **157**, regressions **760**), selfhost
  **9/9** (`whole` **32,484,223 B**, valid; `selfhost_run_smoke` 32,024,437 B),
  fixpoint **c2 == c3 = 32,489,216 B** (c1 32,489,880; 115.3 s), guest
  **1185/1573 MiB** (reserve 475), browser gz 3.76 MB (big ok, Chrome 159),
  J5 454 / 7,865 ms (max module 46,872 B, guest peak 1573 MiB), J1 1186 tests
  / 24 suites, dashboard 1130 tests, audit 240/240 (520 skipped), dist
  **32,489,880 B** (SHA `7de4d574…`), gate `--extended` **GATE OK**.

## v2.880 — guards and `panic!`/`unreachable!` arm values in string-valued matches

- **Guards:** `match e { E::A(v) if v > 100 => format!("big{}", v), E::A(v) => format!("n{}", v), E::B => String::from("b") }`
  (false guard falls through to the next arm), `if v > -1` (true), MatchCall
  `match mkos(n) { Some(x) if x.len() > 1 => format!("[{}]", x), Some(x) => x.clone(), None => String::from("n") }`,
  guard fallthrough `Some(x) if x.len() > 5 => String::from("big")`, inner enum
  guards `match mke(n) { Some(E::A(v)) if v > 3 => format!("big{}", v), Some(E::A(v)) => format!("small{}", v), Some(E::B) => ..., None => ... }`,
  String payload `Some(F::Y(y)) if y.len() > 1`, `Option<Enum>` variable guard
  `match oe { Some(E::A(v)) if v > 3 => ..., Some(E::A(v)) => ..., Some(E::B) => ..., None => ... }`,
  guard comparison `Some(x) if x == "s5"`, statement/block guards with local
  pre-statements (`let q = side(1, &mut c0); format!(...)`) and guard side
  effect `E::A(v) if flag(v, &mut c2)` (exactly once, fallthrough). Guards with
  pending (e.g. `format!` in the guard) or non-bool are rejected.
- **Diverging arm values:** `E::B => panic!("...")`, `E::B => { panic!("..."); }`,
  `E::B => unreachable!("...")`, `=> { panic!("no"); }` (not selected) as well
  as in MatchCall option/enum arms; only the selected arm traps, non-selected
  panic/unreachable arms do not run.
- **Outer-pending fix:** `str_match_eval_val` isolates existing outer pending
  (`let outer_p = take_pending()` before the pre-statements, restore at the
  end). Previously pre-statements in MatchCall arms stole the scrutinee
  `CallStore` from `self.pending`, so
  `match mkos(n) { Some(x) => { let q = 4; String::from("ab") } None => ... }`
  returned a wrong value; the new regression part `s15` with
  `side(4, &mut c1)` in the Some arm verifies this.
- **Implementation/frames:** `str_match_eval_val` (206 -> **322**) recognizes
  `Expr::Unreachable` as arm value and block panic (`Stmt::Expr Unreachable`)
  and restores outer pending; `str_match_eval_arm` (68 -> **133**) infers the
  guard as bool, rejects pending guards and returns it via `out_guard`; new
  helper `str_match_arm_step` (**159**) builds per-arm condition (tag + inner
  enum + guard) and if/trap/else wrapping; `str_match_call_slots` (671 ->
  **750**) combines guards with `&&` (incl. `unconditional` wildcard guard),
  starts `acc` with a trap fallback and uses `TExpr::BoolLit(true)` instead of
  `true_texpr()` (selfhost enum assignment rule). `str_slots` (8,002 ->
  **7,939**) shrank by moving the per-arm logic into the helper. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.76 MB**); guest
  **1,184/1,572 MiB** (reserve **476**).
- **Boundaries:** unannotated `let t = mkq(n)?;` is done since v2.879; tuple
  target only plain variables (not fields/indexes), unannotated tuple if with
  mixed default/suffix literals, tuple elements custom struct/enum, `if`
  without `else` as struct value, literal scrutinees `Some(..)`/`None`,
  `split_at` Vec annotation, guards with pending/side-effect format (rejected),
  D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Regression:** `string_match_guards_panic_rustc_parity`: `run(0)` **65535**,
  `run(2)` **65535**, `run(5)` **65535**, `run2(5)` **131070** (16 checks/bits:
  enum guard fallthrough, true guard with non-selected panic arms, MatchCall
  guard/`len`, guard fallthrough, inner enum guards, non-selected panic arm,
  String payload guard, Option<Enum> variable guard, guard comparison,
  non-selected block panic, non-selected unreachable, non-selected guard
  panic, guard `true`, block arm with pre-statement/counter, MatchCall block
  arm side effect/outer-pending fix, guard side effect `flag`) — rustc
  identical — plus four trap parities (`boom1` selected `panic!` arm value in
  enum match, `boom2` selected `panic!` in MatchCall guard arm when `v > 3`,
  `boom3` `{ panic!("..."); }` None arm block, `boom4` selected `unreachable!`
  in MatchCall guard arm; rustc true x4, WASM 4x unreachable) and three
  negative checks (non-bool guard `match-guard muss bool sein`, pending guard
  in enum string match, pending guard in MatchCall string match).
- **Numbers:** 1118 tests (compile_fail **157**, regressions **759**), selfhost
  **9/9** (`whole` **32,470,393 B**, valid; `selfhost_run_smoke` 32,010,607 B),
  fixpoint **c2 == c3 = 32,475,386 B** (c1 32,476,050; 128.1 s), guest
  **1184/1572 MiB** (reserve 476), browser gz 3.76 MB (big ok, Chrome 159),
  J5 454 / 8,771 ms (max module 46,872 B, guest peak 1572 MiB), J1 1185 tests
  / 24 suites, dashboard 1129 tests, audit 240/240 (519 skipped), dist
  **32,476,050 B** (SHA `e645288d…`), gate `--extended` **GATE OK**.

## v2.879 — unannotated tuple locals from `?` (`let t = mkq(n)?; let (a, b) = t;`)

- **Forms:** `let t0 = mkq(n)?; let (a0, b0) = t0;`, wildcard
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
  `entry2(0) == -2`.
- **Implementation/frames:** `let_tuple_var_parts` (286 -> **292**) also
  accepts `@tuple` Result-tuple structs (besides `@tret(`/`@tup(`);
  `struct_field_pos_opt` (20 -> **32**) allows `.0`/`.1` field access
  (`f0`/`f1`) on `@tuple` structs via `field_pos_of` index mapping (scalar and
  custom String). Annotations still go through `check_tuple_ann_types`. Top
  unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,305,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.76 MB**); guest
  **1,183/1,572 MiB** (reserve **476**).
- **Boundaries:** tuple target only plain variables (not fields/indexes),
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, guards in string
  matches, `panic!`/`Unreachable` as string arm value, literal scrutinees
  `Some(..)`/`None`, `split_at` Vec annotation, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Regression:** `tuple_question_unannotated_local_rustc_parity`: `entry(0)`
  **-1**, `entry(2)` **2047**, `entry(5)` **2047**, `entry2(0)` **-2**,
  `entry2(5)` **2048**, `entry2(5)*2` **4096** (11 checks: unannotated `?`
  tuple local from call, wildcard, `.0`/`.1` field access i32/String, mixed
  with annotation, String tuple, annotated mut String with `push_str`, mut
  bind + `+=`, field order, copy, `runmany` String+i32) — rustc identical —
  plus three trap parities (`boom1` panic in `mkp` before `Ok` tuple, `boom2`
  panic in `mkps` String tuple, `boom3` panic after destructuring; rustc true
  x3, WASM 3x unreachable) and a negative check (annotation mismatch on `?`
  tuple local rejected).
- **Numbers:** 1117 tests (compile_fail **157**, regressions **758**), selfhost
  **9/9** (`whole` **32,444,381 B**, valid; `selfhost_run_smoke` 31,984,595 B),
  fixpoint **c2 == c3 = 32,449,374 B** (c1 32,450,038; 105.3 s), guest
  **1183/1572 MiB** (reserve 476), browser gz 3.76 MB (big ok, Chrome 159),
  J5 454 / 8,587 ms (max module 46,872 B, guest peak 1572 MiB), J1 1184 tests
  / 24 suites, dashboard 1128 tests, audit 240/240 (518 skipped), dist
  **32,450,038 B** (SHA `ee5a9376…`), gate `--extended` **GATE OK**.

## v2.878 — tuple-pattern type annotations with `?`/`split_once`/`split_at` init

- **Forms:** `let (a0, b0): (i32, i32) = mkq(n)?;`,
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
- **Validation:** type match (`let (a, b): (i64, i64) = mkq(n)?` ->
  `let-tuple: annotation erwartet 'i64', aber wert hat typ 'i32'`), arity
  (`(i32, i32, i32)` -> `annotation hat 3 elemente, 2 angegeben`),
  String-vs-i32 both directions, wrong split_once annotation,
  `split_at` on Vec with annotation (`annotation fuer split_at auf Vec nicht
  unterstuetzt`).
- **Boundaries:** unannotated `let t = mkq(n)?;` (tuple local from `?`
  without annotation), tuple target only plain variables (not fields/indexes),
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, guards in string
  matches, `panic!`/`Unreachable` as string arm value, literal scrutinees
  `Some(..)`/`None`, `split_at` Vec annotation, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** `check_lettuple_question` (510 -> **600**)
  validates `ty_ann` via `check_tuple_ann_types` with logical element types
  from the Result tuple struct (`rq_ok` `PayloadTy::Named`, custom String ->
  `Ty::Str`) or fallback to `vals` types; the v2.870 guard
  `typ-annotation mit '?'-init nicht unterstuetzt` is removed.
  `split_once_lettuple` (955 -> **976**) validates `[Ty::Str, Ty::Str]`;
  `split_at_lettuple` (653 -> **679**) validates the String branch
  `[Ty::Str, Ty::Str]` and rejects annotation in the Vec branch. Selfhost
  fix: local copy before `TExpr::ty_of` (custom argument must be a variable).
  Top unchanged: `FnCx::infer_chain` **13,969**,
  `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,305, `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.76 MB**); guest **1,183/1,572 MiB** (reserve **476**).
- **Regression:** `tuple_pattern_question_ann_rustc_parity`: `entry(0)` **-1**,
  `entry(2)` **4095**, `entry(5)` **4095**, `entry2(0)` **-2**,
  `entry2(5)` **4096**, `entry2(5)*2` **8192** (12 checks: annotated `?`
  tuples i32/String/mixed/mut/wildcard/annotated local/annotated tuple
  literal/swap, split_once annotation String/format! String, split_at String
  annotation, error propagation) — rustc identical — plus three trap parities
  (`boom1` panic in `mkp` before `Ok` tuple, `boom2` panic in `mkps` String
  tuple, `boom3` `split_once(":").unwrap()` None trap; rustc true x3, WASM 3x
  unreachable) and five negative checks (type match, arity, String/i32
  mismatch, split_once annotation, split_at Vec annotation).
- **Numbers:** 1116 tests (compile_fail **157**, regressions **757**), selfhost
  **9/9** (`whole` **32,443,957 B**, valid; `selfhost_run_smoke` 31,984,171 B),
  fixpoint **c2 == c3 = 32,448,950 B** (c1 32,449,614; 110.0 s), guest
  **1183/1572 MiB** (reserve 476), browser gz 3.76 MB (big ok, Chrome 159),
  J5 454 / 10,826 ms (max module 46,872 B, guest peak 1572 MiB), J1 1183 tests
  / 24 suites, dashboard 1127 tests, audit 240/240 (517 skipped), dist
  **32,449,614 B** (SHA `be21c248…`), gate `--extended` **GATE OK**.

## v2.877 — `match` on `Option<Enum>` variables with inner enum patterns and bindings

- **Forms:** value match `let v1: i32 = match oe { Some(E::A(x)) => x * 2, Some(E::B) => -1, None => 0 };`,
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
  `if let Some(E::A(x)) = oe` stays unchanged.
- **Exhaustiveness:** complete inner coverage counts for the outer variant
  (`Some(E::A)` + `Some(E::B)` covers `Some`); missing inner patterns still
  report `nicht alle varianten von enum '__opt_E' abgedeckt: Some`.
- **Boundaries:** tuple target only plain variables (not fields/indexes),
  annotation with `?`/`split_at`/`split_once` init, unannotated tuple if with
  mixed default/suffix literals, tuple elements custom struct/enum, `if`
  without `else` as struct value, guards in string matches,
  `panic!`/`Unreachable` as string arm value, literal scrutinees
  `Some(..)`/`None`, D4 host imports/lazy mount, unions/`repr`/inline asm stay
  open.
- **Implementation/frames:** parser: `some_inner_ahead` (**31**) and
  `parse_some_inner_alt` (**94**) parse `Some(Enum::Variante(binds))`;
  `parse_match_common` 429 -> **450**. Typecheck: `enum_inner_pei_ivv`
  (**66**, out-params pei/ivv) resolves payload enum and inner variant;
  `match_inner_cov` (**58**, parallel vecs for variant/inner/guard instead of
  tuples with `Option<String>` because of the selfhost subset) returns fully
  covered outer variants to `check_match_exhaustive`/`check_match_exhaustive_e`
  (`extra_cov`); `match_inner_binds_alias` (**154**) binds inner payloads in
  the value match (`infer_matche`: alias slots, String 2 slots, custom as
  copy), `match_inner_binds_copy` (**178**) in the statement match
  (`check_stmt1_match`: target slots + `binds_t` pairs, String/custom);
  `str_match_eval_arm` extended (inner pei/ivv -> `str_match_binds_define` on
  `base + pbase_outer`), inner tag condition in `str_slots` MatchE. Frames:
  `str_slots` (7,973 -> **8,002**), `infer_matche` (1,993 -> **2,040**),
  `check_stmt1_match` (1,513 -> **1,552**); top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.76 MB**); guest **1,183/1,572 MiB** (reserve **476**).
- **Regression:** `match_option_enum_inner_rustc_parity`: `run(0)` **32767**,
  `run(5)` **32767**, `run2(5)` **65534** (15 checks: i32 match with
  bind/None, wildcard, guard variant, String match, String payload enum
  match, wildcard after inner arms, two-field payload, value match with
  String bind, statement match oe/of with bindings, wildcard statement match,
  counter order, if let Some(E::A), block arm with local lets) — rustc
  identical — plus three trap parities (`boom1` panic in inner Some(E::A) arm
  call, `boom2` panic in String payload arm `Some(F::Y(y))`, `boom3` panic in
  statement arm `Some(E::B)`; rustc true x3, WASM 3x unreachable) and a
  negative check (non-exhaustive inner pattern rejected).
- **Numbers:** 1115 tests (compile_fail **157**, regressions **756**), selfhost
  **9/9** (`whole` **32,434,473 B**, valid; `selfhost_run_smoke` 31,974,687 B),
  fixpoint **c2 == c3 = 32,439,466 B** (c1 32,440,130; 93.3 s), guest
  **1183/1572 MiB** (reserve 476), browser gz 3.76 MB (big ok, Chrome 159),
  J5 454 / 8,324 ms (max module 46,872 B, guest peak 1572 MiB), J1 1182 tests
  / 24 suites, dashboard 1126 tests, audit 240/240 (516 skipped), dist
  **32,440,130 B** (SHA `8052051d…`), gate `--extended` **GATE OK**.

## v2.876 — tuple target assignments `(a, b) = ...`

- **Forms:** `(a, b) = (3, 4);`, swap `(a, b) = (b, a);`, chained swaps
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
  `(si, sb) = (si + n, sb + n); (si, sb) = (sb, si);`.
- **Semantics:** the RHS is fully evaluated into temps before targets
  (existing mutable variables, left to right) are assigned; `_` discards;
  arity and types are checked; a non-mutable target is rejected with
  `variable 'a' ist nicht mutable ('let mut' noetig)`.
- **Boundaries:** tuple target only plain variables (not fields/indexes),
  `match oe { Some(E::A(v)) => .. }` on an `Option<Enum>` variable (parser
  `parse_match_common` accepts only ident binds inside `Some(...)`; nested
  `match` works), annotation with `?`/`split_at`/`split_once` init,
  unannotated tuple if with mixed default/suffix literals, tuple elements
  custom struct/enum, `if` without `else` as struct value, remaining
  `Option<Enum>` string matches, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new AST `Stmt::AssignTuple { names, value }`.
  Parser: lookahead `tuple_assign_ahead` (**73**) and
  `parse_tuple_assign_stmt` (**117**) parse `(name, ...) = expr;`; hook in
  `parse_stmt` (4,263 -> **4,305**). Typecheck: `assigntuple_target_ty`
  (**56**) checks target env (scalar/String) and rejects enum/non-scalar/
  unknown; `assigntuple_synths` (**398**) creates fresh temp names and
  synthetic statements per RHS — for `TupleLit` typed element lets matching
  the target types (String for `format!`/literals, `_` with
  `is_str_operand` detection), otherwise unannotated `let __ta = <value>;` +
  `let (<temps>) = __ta;` via the Var path — then `target = temp` (skipping
  `_`); `check_stmt1_assigntuple` (**57**) as wrapper; `check_stmt` dispatches
  `AssignTuple` early via `check_block_core`. `Stmt::AssignTuple` arms in
  `note_stmt_expr_deep`, `clos_stmts_have_return` and `ab_free_stmts`.
  `fn_ret_tuple_at` (68 -> **71**) subtracts extra mut slots from
  `fn_mut_slots_at`, so unannotated tuple lets from `&mut` calls
  (`let t = mkc(n, &mut c)`) work. Top unchanged: `FnCx::infer_chain`
  **13,969**, `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr`
  **2,787**, `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz
  **3.75 MB**); guest **1,178/1,565 MiB** (reserve **483**).
- **Regression:** `tuple_target_assign_rustc_parity`: `run(0)` **1048575**,
  `run(5)` **1048575**, `run2(5)` **2097150** (20 checks: literal, swap,
  chained swap, call, mixed `(i32,i64)`, String call, String literal, String
  swap, f64 self-referential, wildcard `_` x/y, if-tuple, if branch,
  variable, 3-tuple, bool, `&mut` call, side-effect order, self-referential
  u/v and final swap) — rustc identical — plus three trap parities (`boom1`
  panic in RHS call before assignment, `boom2` panic in second RHS element
  after first side effect, `boom3` OOB index after tuple target assignment;
  rustc true x3, WASM 3x unreachable) and a negative check (non-mutable
  target rejected).
- **Numbers:** 1114 tests (compile_fail **157**, regressions **755**), selfhost
  **9/9** (`whole` **32,370,759 B**, valid; `selfhost_run_smoke` 31,910,973 B),
  fixpoint **c2 == c3 = 32,375,752 B** (c1 32,376,416; 98.1 s), guest
  **1178/1565 MiB** (reserve 483), browser gz 3.75 MB (big ok, Chrome 159),
  J5 454 / 8,521 ms (max module 46,872 B, guest peak 1565 MiB), J1 1181 tests
  / 24 suites, dashboard 1125 tests, audit 240/240 (515 skipped), dist
  **32,376,416 B** (SHA `98b4d0c7…`), gate `--extended` **GATE OK**.

## v2.875 — string-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings

- **Forms:** `let s1: String = match e { E::A(v) => format!("a{}", v), E::B => String::from("b") };`,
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
  arm, nested `if` inside a match arm.
- **Evaluation:** the scrutinee is evaluated exactly once and only the
  selected arm runs (`match mkc(n, &mut c18)` + `mks(1, &mut c18)` in the Some
  arm or `mks(2, &mut c18)` in the None arm -> c18 == 2).
- **Boundaries:** `match oe { Some(E::A(v)) => .. }` on an `Option<Enum>`
  variable (parser `parse_match_common` accepts only ident binds inside
  `Some(...)`; nested `match` works), guards in string matches (negative
  check), `panic!`/`Unreachable` as string arm value, `if` without `else`,
  literal scrutinees `Some(..)`/`None`, tuple/String restrictions, D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** the `str_slots` MatchE arm now calls
  `str_match_eval_arm` (**53**); the rejection "string-match mit bindungen
  nicht unterstuetzt" is removed. New helpers: `str_match_eval_val` (**206**)
  checks all arm body pre-statements, collects pending statements and runs
  `str_if_assign`; `str_match_binds_define` (**133**) binds payload names via
  `enum_variant_payloads_at`/`enum_vw_row`/`enum_named_row`/`variant_field_width`/
  `define_payload_bind` (String -> Multi Str with 2 slots, custom ->
  `define_payload_bind`, scalars single); `str_match_call_slots` (**671**)
  evaluates `MatchCall` scrutinees via `opt_ad_eval` and builds a reverse If
  chain for `Wild`/`NonePat`/`SomeBind`/`SomeLit`/`SomeEnum`/`SomeEnumNested`
  with temp pair and `opt_ad_cleanup`; `str_mc_bind_some` (**100**) binds
  `SomeBind` payloads (String/Struct/Enum/scalar); `str_slots_matchcall_arm`
  (**63**). `opt_ad_eval` (530) is unchanged; new helper `opt_ad_call_eidx`
  (**51**) supports `Option<String>` returns (`__opt_String` via
  `fn_ret_opt_elem_at == Ty::Str`). `str_slots` (8,059 -> **7,973**) shrank
  because the match-arm logic moved into the helpers. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,263,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.75 MB**); guest
  **1,175/1,562 MiB** (reserve **486**).
- **Regression:** `string_match_option_enum_rustc_parity`: `run(0)` **983039**,
  `run(5)` **1023999**, `run2(5)` **2047998** (19 checks: enum match with i32
  bind, block arm with local lets, String payload enum, `match mke(n)`
  Some(E::A(v))/Some(E::B)/None and wildcard, `if let Some(E::A(v))`,
  `match mkos(n)` Some(x)/None, `Option<String>` variable with block arm and
  `if let Some(x)`, Option<Enum> variable with nested match in match/if-let,
  `match mkf(n)` Some(F::Y(y))/Some(F::X(v))/Some(F::Z)/None,
  `if let Some(F::Y(y))`, `"b".to_string()`, if inside arm, counter order,
  clone concatenation) — rustc identical — plus three trap parities (`boom1`
  panic after Some match when `s == "t1"`, `boom2` panic in selected E::B arm
  call, `boom3` panic in selected None arm call; rustc true x3, WASM 3x
  unreachable) and a negative check (guard in string match rejected).
- **Numbers:** 1113 tests (compile_fail **157**, regressions **754**), selfhost
  **9/9** (`whole` **32,314,481 B**, valid; `selfhost_run_smoke` 31,854,695 B),
  fixpoint **c2 == c3 = 32,319,474 B** (c1 32,320,138; 82.1 s), guest
  **1175/1562 MiB** (reserve 486), browser gz 3.75 MB (big ok, Chrome 159),
  J5 454 / 7,848 ms (max module 46,872 B, guest peak 1562 MiB), J1 1180 tests
  / 24 suites, dashboard 1124 tests, audit 240/240 (514 skipped), dist
  **32,320,138 B** (SHA `d9cd89bb…`), gate `--extended` **GATE OK**.

## v2.874 — tuple `if` expressions in lets, destructuring and field access

- **Forms:** `let t0: (i32, i32) = if n > 0 { (n, 1) } else { (n, 2) };`,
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
- **Boundaries:** unannotated tuple if with mixed default/suffix literals
  (explicit suffix required), tuple elements custom struct/enum, `if` without
  `else` as struct value, tuple if in match/closure branches, annotation with
  `?`/`match`/`split_at`/`split_once` init, tuple target, custom elements
  other than String in tuple locals, `Option<Enum>` string matches, D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** `composite_values` gained an If arm via
  `composite_if_slots` (**420**): temp slots per struct slot, condition pending,
  branch pre-statements via `str_branch_pre` (with env mark), branch
  `composite_values`, assigns into the temp slots, void If, returns temp
  `FieldGet`s. Marker helpers: `tup_marker_from_expr` (**140**) detects calls
  (`fn_ret_tuple_at`/`fn_ret_name_at` with `@tret(`), tuple literals (via
  `vec_hint_classify`, String as `String`) and var structs;
  `ensure_tup_marker_struct` (**67**) creates scalar `@tret` structs (String
  tuple structs exist from the parser); `if_tuple_marker` (**122**) compares
  both branch markers. Hook in `check_let_unnannotated` (2,913 -> **2,975**)
  synthesises an annotated let for unannotated tuple ifs;
  `check_stmt1_lettuple` (325 -> **484**) handles If init with temp let +
  `let_tuple_var_parts` (incl. `ty_ann` check) via `pending`. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,263,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.73 MB**); guest
  **1,172/1,557 MiB** (reserve **491**).
- **Regression:** `tuple_if_expr_rustc_parity`: `run(0)` **2090163**,
  `run(5)` **2064383**, `run2(5)` **4128766** (19 checks: annotated/unannotated
  tuple ifs from literals and calls, 2-/3-tuple destructuring incl. `mut` and
  annotation, `.0`/`.1` on if expression, mixed `(i32,i64)` calls, suffixed
  tuple literals, String tuple calls/literals, struct ifs, branch counter and
  branch-local variables, nested annotated if) — rustc identical — plus three
  trap parities (`boom1` panic in if condition, `boom2` panic in then branch
  before value, `boom3` panic in else branch call; rustc true x3, WASM 3x
  unreachable).
- **Numbers:** 1112 tests (compile_fail **157**, regressions **753**), selfhost
  **9/9** (`whole` **32,176,692 B**, valid; `selfhost_run_smoke` 31,716,905 B),
  fixpoint **c2 == c3 = 32,181,683 B** (c1 32,182,349; 78.4 s), guest
  **1172/1557 MiB** (reserve 491), browser gz 3.73 MB (big ok, Chrome 159),
  J5 454 / 7,494 ms (max module 46,872 B, guest peak 1557 MiB), J1 1179 tests
  / 24 suites, dashboard 1123 tests, audit 240/240 (513 skipped), dist
  **32,182,349 B** (SHA `bdb83b10…`), gate `--extended` **GATE OK**.

## v2.873 — unannotated empty Vec::new()/vec![] with element-type inference from later push

- **Forms:** `let mut v1 = Vec::new(); v1.push(7); v1.push(n + 1);` (i32),
  `let mut v2 = vec![]; v2.push(String::from("a")); v2.push(format!("b{}", n));`
  + `join("-")`, `v3.push(s.clone())`/`s.to_string()` (String vars),
  `1.5`/`n as f64` (f64), `10i64`/`n2` (i64), `true`/`n == 5` (bool),
  `P { x: n }`/`mkp(n)`/`p.clone()` (Struct), `E::A(n)`/`mke(n)` (Enum),
  conditional `if n > 0 { v9.push(3); }`,
  `while v10.len() < 3 { v10.push(5); }`, block init
  `{ let mut v = Vec::new(); v.push(n); v.push(n + 2); ... }`, `(n + 1) * 2`,
  `format!("k{}", n).len() as i32`, `for _i in 0..3 { v14.push(7); }`; `vec![]`
  likewise inside an if block.
- **Validated error:** `let v = Vec::new(); v.len()` without a push hint still
  fails (`Vec<()>::with_cap`), since the element type cannot be determined.
- **Boundaries:** push hint inside closures/method bodies or with an unknown
  expression, annotation with `?`/`match`/`split_at`/`split_once` init, tuple
  if expressions, tuple target, custom elements other than String in tuple
  locals, `Option<Enum>` string matches, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** lazy expansion per statement in `check_block_inner`
  (189 -> **225**) and `block_stmts` (177 -> **213**): `expand_empty_vec_let`
  (**103**) scans the remaining stmts with `vec_hint_scan_stmts` (**361**,
  incl. while/for/loop/match/iflet/letelse/block), `vec_hint_scan_expr`
  (**293**) and `vec_hint_classify` (**138**: literals/suffixes, bool,
  String/format!, StructLit/EnumLit, calls, vars, clone/to_string,
  Cast/Binary/Unary/len) and rewrites the let into an annotated
  `vec_elem`/`vec_name` let that goes through the normal `check_let_vec`
  check. Because expansion runs when the statement is checked, previously
  defined variables (e.g. `s.clone()`, `n2`) are already in the env. Top
  unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall`
  **12,590**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,263,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.73 MB**); guest
  **1,170/1,554 MiB** (reserve **494**).
- **Regression:** `unannotated_empty_vec_hint_rustc_parity`: `run(0)` **65535**,
  `run(5)` **65535**, `run2(5)` **131070** (16 checks: i32 vec sum/index,
  String vec join, String clone/to_string, f64, i64, bool, Vec<Struct>,
  Vec<Enum> incl. match, conditional push n>0/n==0, while push, block init,
  binary expression, format!().len() cast, for block with literal push) —
  rustc identical — plus three trap parities (`boom1` OOB index on
  unannotated vec, `boom2` panic in struct fn as push argument, `boom3` panic
  in format! argument before String push; rustc true x3, WASM 3x unreachable)
  and a negative check (error without push hint).
- **Numbers:** 1111 tests (compile_fail **157**, regressions **752**), selfhost
  **9/9** (`whole` **32,091,230 B**, valid; `selfhost_run_smoke` 31,631,443 B),
  fixpoint **c2 == c3 = 32,096,221 B** (c1 32,096,887; 78.1 s), guest
  **1170/1554 MiB** (reserve 494), browser gz 3.73 MB (big ok, Chrome 159),
  J5 454 / 7,412 ms (max module 46,872 B, guest peak 1554 MiB), J1 1178 tests
  / 24 suites, dashboard 1122 tests, audit 240/240 (512 skipped), dist
  **32,096,887 B** (SHA `b5512b11…`), gate `--extended` **GATE OK**.

## v2.872 — string concatenation with + and += on variables, fields and Vec elements

- **Forms:** `let c0: String = a.clone() + "x"`, `a.clone() + &b`,
  `a.clone() + &b + "!"`, `a + &b + &c`, `format!(..) + &b`, nested
  `format!("[{}]", a.clone() + "-" + &b)`, comparisons
  `a.clone() + "x" == "abx"` and `"abcd" == a.clone() + &b`, unannotated
  `let c4 = format!("{}", a.clone()) + &b`, `s = s.clone() + &b`; `+=`
  with `"x"`/`&b` on a String variable, `p.name += "y"`/`&c` on a struct
  field, `v[1] += "z"`/`v[0] += "?"` on a Vec element, empty string
  `e += "q"`, assignments `p.name = p.name.clone() + &b` and
  `v[0] = a.clone() + &b`.
- **Evaluation:** operands are evaluated left-to-right and once
  (`mk(1, &mut cc) + &mk(2, &mut cc)` -> `k1k2`, cc == 2;
  `z2 += &mk(4, &mut cc)` increments cc to 3).
- **Boundaries:** annotation with `?`/`match`/`split_at`/`split_once` init,
  tuple if expressions, tuple target, custom elements other than String in
  tuple locals, empty `vec![]`/`Vec::new()` without annotation,
  `Option<Enum>` string matches, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `str_binary_add_slots` (**183**) checks
  both sides with `is_str_operand`, obtains `str_slots` for left/right and
  calls `str_concat_slots` (**169**), which does `alloc(len1+len2)` plus two
  `MemCopy` and returns a new `(ptr, len)`. `str_slots` (8,021 -> **8,059**)
  only got the binary-add dispatch (the initial inline expansion with 8,220
  locals blew the browser stack in the big smoke and was extracted into the
  helpers). `is_str_operand` (768 -> **809**) recognises String `Add` as a
  string operand; `is_int_format_arg` (132 -> **133**) returns false for
  String `Add` so `format!` uses the `str_slots` path. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,263,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.72 MB**); guest
  **1,167/1,551 MiB** (reserve **497**).
- **Regression:** `string_plus_concat_rustc_parity`: `run(0)` **524287**,
  `run(5)` **524287**, `run2(5)` **1048574** (19 checks: literal/String/chain/
  format!/nested-format! concatenation, both-sided comparison, `+=` on
  variable/field/Vec element, empty base, assignments, order/once counters) —
  rustc identical — plus three trap parities (`boom1` panic in left String
  operand, `boom2` panic in right operand after left side effect, `boom3` OOB
  index at `v[i] += "!"`; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1110 tests (compile_fail **157**, regressions **751**), selfhost
  **9/9** (`whole` **32,016,482 B**, valid; `selfhost_run_smoke` 31,556,695 B),
  fixpoint **c2 == c3 = 32,021,473 B** (c1 32,022,139; 78.7 s), guest
  **1167/1551 MiB** (reserve 497), browser gz 3.72 MB (big ok, Chrome 159),
  J5 454 / 7,398 ms (max module 46,872 B, guest peak 1551 MiB), J1 1177 tests
  / 24 suites, dashboard 1121 tests, audit 240/240 (511 skipped), dist
  **32,022,139 B** (SHA `fa7dd5e5…`), gate `--extended` **GATE OK**.

## v2.871 — string operations and comparisons on field results of chains

- **Forms:** `mks(n).0.len() as i32`, `mks(n).0.is_empty()`,
  `if mks(n).0 == format!("s{}", n)`, `mks(n).0 != String::from("sX")`,
  `mks(n).0 == "s0"`, `mks(n).0.starts_with("s")`, `.ends_with(..)`,
  `.contains(..)`, `mkp(n).name.len() as i32`,
  `mkp(n).name == format!("p{}", n)`, `mkp(n).name.starts_with("p")`,
  block tail `{ let z = mks(n); z.0 }.len()`, reversed comparison
  `format!("s{}", n) == mks(n).0`, ordering comparison
  `mks(n).0 <= format!(..) && mks(n).0 >= format!(..)`; `t.0.len()` and
  `mks(n).1` remain unchanged.
- **Evaluation:** side effects stay single and ordered
  (`mks_c(n, &mut c).0.len()`/`==`/`starts_with` each increment the counter
  exactly once: c == 1/2/3).
- **Boundaries:** annotation with `?`/`match`/`split_at`/`split_once` init,
  tuple if expressions, tuple target, custom elements other than String in
  tuple locals, empty `vec![]`/`Vec::new()` without annotation,
  `Option<Enum>` string matches, String field/index assignments, D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** `is_str_operand` (765 -> **768**) recognises
  `Expr::Block` via new helper `block_tail_is_str` (**74**);
  `is_str_operand_scoped` (**146**) resolves block-local let temps of the
  `.field`/`.0` desugar (FieldGet, Var, nested blocks), `str_field_of_expr`
  (**34**) determines the struct type from call returns (`@tret(...)`/struct via
  `fn_ret_name_at`) or Var structs, `struct_field_is_str` (**65**) checks the
  field name for custom String or `field_tys == Str`. Chain `len`/`is_empty`
  thus work via `str_slots(Block)` (real execution: single evaluation, order),
  as do `str_chain_m` (`starts_with`/`ends_with`/`contains`/
  `eq_ignore_ascii_case`/`byte_at`) and string comparisons in `infer_binary`.
  Top unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall`
  **12,590**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,263,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.72 MB**); guest
  **1,166/1,550 MiB** (reserve **498**).
- **Regression:** `chain_field_string_ops_rustc_parity`: `run(0)` **8388607**,
  `run(5)` **8388607**, `run2(5)` **16777214** (23 checks: len/is_empty,
  ==/!= with format!/String::from/literal, starts_with/ends_with/contains for
  n=0 and n=5, struct field `mkp(n).name` len/==/starts_with, block tail,
  counters for len/==/starts_with, reversed comparison, <=/>=, variable field,
  scalar tuple field) — rustc identical — plus three trap parities (`boom1`
  panic in tuple fn before `.len()`, `boom2` panic in tuple fn before
  comparison, `boom3` panic in struct fn before `.name.len()`; rustc true x3,
  WASM 3x unreachable).
- **Numbers:** 1109 tests (compile_fail **157**, regressions **750**), selfhost
  **9/9** (`whole` **31,986,687 B**, valid; `selfhost_run_smoke` 31,526,900 B),
  fixpoint **c2 == c3 = 31,991,678 B** (c1 31,992,344; 104.1 s), guest
  **1166/1550 MiB** (reserve 498), browser gz 3.72 MB (big ok, Chrome 159),
  J5 454 / 10,170 ms (max module 46,872 B, guest peak 1550 MiB), J1 1176
  tests / 24 suites, dashboard 1120 tests, audit 240/240 (510 skipped), dist
  **31,992,344 B** (SHA `67e13954…`), gate `--extended` **GATE OK**.

## v2.870 — tuple-pattern type annotations `let (a, b): (i32, i32) = ...`

- **Forms:** `let (a, b): (i32, i32) = mk(n);`,
  `let t = mk(n); let (a, b): (i32, i32) = t;`,
  `let (a, b): (i32, i32) = (n + 5, n + 6);`,
  `let (mut a3, b3): (i32, i32) = t3; a3 += 10;`,
  `let t4 = mks(n); let (s4, k4): (String, i32) = t4;`,
  `let (mut s5, k5): (String, i32) = t5; s5.push_str("!");`,
  mixed `(i32, i64)` annotation, wildcard `let (a7, _): (i32, i32) = t7;`,
  annotated tuple literal `(i32, i64)`, block tuple local, nested annotated
  destructuring, `t` reusable after destructuring.
- **Checks:** type match (`let (a, b): (i64, i64) = mk(n)` ->
  "let-tuple: annotation erwartet 'i64', aber wert hat typ 'i32'"), arity
  (`(i32, i32, i32)` -> "let-tuple: annotation hat 3 elemente, 2 angegeben"),
  non-tuple annotation (parser: "tuple-muster-annotation braucht tuple-typ
  '(T1, T2)'").
- **Boundaries:** annotation with `?`/`match`/`split_at`/`split_once` init,
  `mks(n).0.len()` (method chain directly after field desugar), tuple if
  expressions, tuple target, custom elements other than String in tuple
  locals, empty `vec![]`/`Vec::new()` without annotation, `Option<Enum>` string
  matches, String field/index assignments, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** `Stmt::LetTuple` carries `ty_ann: Option<String>`
  (marker `@tret(...)` from `parse_tuple_type_struct`); new parser helper
  `parse_tuple_let_ann` (**38**) parses the optional `: (T1, T2)` annotation.
  New typecheck helper `check_tuple_ann_types` (**143**) compares expected
  field types (incl. String custom fields) with actual types and checks arity;
  wired into `let_tuple_var_parts` (265 -> **286**), `check_stmt1_lettuple`
  (313 -> **325**) and `check_lettuple_call` (154 -> **162**).
  `Parser::parse_stmt` 4,247 -> **4,263**. Top unchanged: `FnCx::infer_chain`
  **13,969**, `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr`
  **2,787**, `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz
  **3.71 MB**); guest **1,165/1,549 MiB** (reserve **499**).
- **Regression:** `tuple_pattern_annotation_rustc_parity`: `run(0)` **16383**,
  `run(5)` **16383**, `run2(5)` **32766** (14 checks: annotation from call/
  variable/tuple literal/block tuple local, `mut` bind + assignment,
  `(String, i32)` incl. `push_str`, mixed `(i32, i64)`, wildcard, annotated
  `(i32, i64)` literal, nested and double annotated destructuring, reuse of
  `t`) — rustc identical — plus three trap parities (`boom1` panic in
  tuple-return fn before annotated destructuring, `boom2` panic after
  annotated destructuring, `boom3` panic in String-tuple fn before annotated
  destructuring; rustc true x3, WASM 3x unreachable) and two negative checks in
  the test (type mismatch, arity mismatch).
- **Numbers:** 1108 tests (compile_fail **157**, regressions **749**), selfhost
  **9/9** (`whole` **31,964,700 B**, valid; `selfhost_run_smoke` 31,504,913 B),
  fixpoint **c2 == c3 = 31,969,691 B** (c1 31,970,357; 104.7 s), guest
  **1165/1549 MiB** (reserve 499), browser gz 3.71 MB (big ok, Chrome 159),
  J5 454 / 9,713 ms (max module 46,872 B, guest peak 1549 MiB), J1 1175 tests
  / 24 suites, dashboard 1119 tests, audit 240/240 (509 skipped), dist
  **31,970,357 B** (SHA `0363ccb9…`), gate `--extended` **GATE OK**.

## v2.869 — tuple-local destructuring `let (a, b) = t`

- **Forms:** `let t = mk(n); let (a, b) = t;`, `let t = (n + 5, n + 6); let (a, b) = t;`,
  `let (a3, _) = t3;`, `let (mut a9, b9) = t9; a9 += 10;`, mixed `(i32, i64)`
  and `(i64, i64)` tuples, `(String, i32)` with `let (mut s12, k12) = t12;`
  `s12.push_str("!");`, multiple destructuring of the same `t`,
  `let (_, _) = t16;`, nested construction `let (c8, d8) = (a8 + 1, b8 + 2);`
  and `let t15 = (x14 + y14, y14 - x14); let (p15, q15) = t15;`, block tuple
  local `let u11 = { let z = mk(n); z }; let (a11, b11) = u11;`,
  `let (mut p13, q13) = (1, 2); p13 = p13 + n;`.
- **Boundaries:** annotated tuple pattern `let (a, b): (i32, i32) = t` (parser),
  `mks(n).0.len()` (method chain directly after field desugar), tuple if
  expressions, tuple target, custom elements other than String in tuple locals,
  empty `vec![]`/`Vec::new()` without annotation, `Option<Enum>` string matches,
  String field/index assignments, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `let_tuple_var_parts` (**265**) checks
  the env variable for `CompositeId::Struct` with marker `@tret(`/`@tup(` and
  copies fields by `foff`: scalar via `FieldGet` into a fresh slot, String as
  a 3-slot String local (ptr/len/cap 0, `str_three`) via `InitGroup`, `_`
  skips slots, duplicate check per name. Hook in `check_stmt1_lettuple`
  (296 -> **313**) in the Var branch after the VecPair path. No new `FnCx`
  fields (self-boxing threshold `PARAM_BOX_SLOTS = 320` stays safe). Top
  unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall`
  **12,590**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.71 MB**); guest
  **1,164/1,547 MiB** (reserve **501**).
- **Regression:** `tuple_local_destructure_rustc_parity`: `run(0)` **131071**,
  `run(5)` **131071**, `run2(5)` **262142** (19 checks: destructuring from call/
  tuple literal/block, wildcard, `mut` bind + assignment, mixed `(i32,i64)` and
  `(i64,i64)` tuples, `(String,i32)` incl. `push_str`, reusing `t` after
  destructuring, nested destructuring, double destructuring, `let (_, _)`,
  tuple from destructured values, passing a `(i32,i64)` tuple along) — rustc
  identical — plus four trap parities (`boom1` panic in tuple-return fn before
  destructuring, `boom2` panic after destructuring, `boom3` OOB index on Vec
  built from destructured values, `boom4` panic in String-tuple fn before
  destructuring; rustc true x4, WASM 4x unreachable).
- **Numbers:** 1107 tests (compile_fail **157**, regressions **748**), selfhost
  **9/9** (`whole` **31,948,078 B**, valid; `selfhost_run_smoke` 31,488,291 B),
  fixpoint **c2 == c3 = 31,953,069 B** (c1 31,953,735; 80.8 s), guest
  **1164/1547 MiB** (reserve 501), browser gz 3.71 MB (big ok, Chrome 159),
  J5 454 / 7,846 ms (max module 46,872 B, guest peak 1547 MiB), J1 1174 tests
  / 24 suites, dashboard 1118 tests, audit 240/240 (508 skipped), dist
  **31,953,735 B** (SHA `723ad22d…`), gate `--extended` **GATE OK**.

## v2.868 — tuple field .0/.1 on chain expressions and unannotated tuple lets from calls

- **Forms:** `let t = mk(n); t.0 == n + 1 && t.1 == n + 2`, `let a = mk(n).0;`,
  `mk(n).0 + mk(n + 1).1`, `let u = (n * 2, n * 3).0;`,
  `let v = (n * 2, n * 3).1;`, `let q = { let z = mk(n); z.1 };`,
  `let r = { let z = mk(n); z }; r.0`, mixed `(i32, i64)` tuples
  (`mkl(n).1 as i32`), `(String, i32)` tuples (`mks(n).0`,
  `st.0 == format!(..)`, `st3.0.len()` on a variable), mutable tuple field
  assignment `tm.0 = n`.
- **Boundaries:** `let (a, b) = t;` (tuple-local destructuring from variable),
  `mks(n).0.len()` (method chain directly after field desugar), tuple if
  expressions, tuple target, empty `vec![]`/`Vec::new()` without annotation,
  `Option<Enum>` string matches, String field/index assignments, D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** parser `parse_unary_and_cast` (1,427 -> **1,440**)
  accepts int fields (`.0`/`.1`) on non-var primaries and desugars them like
  `.field` to `Block { let tmp = <primary>; tmp.f0 }`. New typecheck helper
  `fn_ret_tuple_at` (**68**) detects tuple returns from `sigs.rets.len() >= 2`
  with metadata exclusions (async, `ret_name`, Vec/Option/String/Result,
  `&mut` slots). Deliberately **no** new `FnCx` fields: FnCx sits just below
  `PARAM_BOX_SLOTS = 320`; two extra fields crossed the self-boxing threshold
  and bloated the selfhost module to 67 MB. Hook in `check_let_unnannotated`
  (**2,799 -> 2,913**) synthesises `@tret(...)` `ty_name`, calls
  `ensure_tup_local_struct` and delegates to `check_let_tyname`. Top unchanged:
  `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall` **12,590**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.71 MB**); guest
  **1.163/1.546 MiB** (reserve **502**).
- **Regression:** `tuple_field_chains_rustc_parity`: `run(0)` **16383**,
  `run(5)` **16383**, `run2(5)` **32766** (14 checks: tuple local from call,
  `mk(n).0`, `mk(n).0 + mk(n+1).1`, tuple literal `.0`/`.1`, block field, block
  tuple local, mixed `(i32,i64)` tuple incl. call field, String tuple field
  `st.0 == format!`, `mks(n).0`, `st3.0.len()`, tuple literal let, mutable
  field assignment) — rustc identical — plus three trap parities (`boom1`
  panic in block before field access, `boom2` panic in tuple-return fn `mkp`,
  `boom3` panic in String tuple fn `mksp`; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1106 tests (compile_fail **157**, regressions **747**), selfhost
  **9/9** (`whole` **31,923,733 B**, valid; `selfhost_run_smoke` 31,463,946 B),
  fixpoint **c2 == c3 = 31,928,724 B** (c1 31,929,390; 107.3 s), guest
  **1163/1546 MiB** (reserve 502), browser gz 3.71 MB (big ok, Chrome 159),
  J5 454 / 8,348 ms (max module 46,872 B, guest peak 1546 MiB), J1 1173 tests /
  24 suites, dashboard 1117 tests, audit 240/240, dist **31,929,390 B** (SHA
  `240cd974…`), gate `--extended` **GATE OK**.

## v2.867 — unannotated vec! lets and Vec clone() aliases

- **Forms:** `let v = vec![1, 2, 3];`, `let v = vec!["ab", "cd"];`,
  `let v = vec![1; 4];`, `let v = vec!["x"; 3];`, `let v = vec![1.5, 2.5];`,
  `let v = vec![true, false];`, `let v = vec![10i64, 20, 30];`,
  `let v = vec![1, 2i64, 3];` (explicit suffix wins), `let v = vec![-3, 4];`,
  `let v = vec![1 as i64, 2];`, `let v = vec![n + 1, n + 2];`,
  `let v = vec![format!("a{}", n), "b".to_string()];`, `let v = vec![n; 2];`,
  `let v = vec![n * 2, n * 3];`, `let u = v.clone();`
  (Vec<scalar>/Vec<String>/Vec<Struct>); `mut`/`push`/index read+write/
  `sort`/`join`/`for` iteration.
- **Boundaries:** empty `vec![]`/`Vec::new()` without annotation, `vec![StructLit]`/
  nested `vec!`, `clone()` of `@vvec` markers, String field/index assignments
  unchanged, `Option<Enum>` string bodies with string-match bindings, tuple
  field `.0` on chains, tuple target, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helpers `vec_lit_explicit_ty` (**41**),
  `vec_lit_item_ty` (**105**: int/float/bool/String/Unary/Cast/Binary/Var/Call)
  and `vec_lit_items_ty` (**59**: explicit suffixes before default type); the
  hook in `check_let_unnannotated` (**2,696 -> 2,799**) synthesises
  `check_let_vec` calls for `VecLit`/`VecRepeat` and Vec clone()/to_owned()/
  as_ref() aliases. Top unchanged: `FnCx::infer_chain` **13,969**,
  `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247, `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.71 MB**); guest **1.163/1.546 MiB** (reserve **502**).
- **Regression:** `vec_lit_unannotated_rustc_parity`: `run(0)` **2097151**,
  `run(5)` **2097151**, `run2(5)` **4194302** (21 checks: i32 vec len/index/sum,
  mut push, `vec![1; 4]`, f64, bool, String vec with join/clone/iter, i64
  suffix, suffix override, negative literals, cast item, binary items,
  format/to_string items, Vec<i32> clone, sort, index write, `vec!["x"; 3]`,
  `vec![n; 2]`, Vec<Struct> clone, n-binary items) — rustc identical — plus
  three trap parities (`boom1` OOB read `v[5]`, `boom2` OOB write `v[5] = 9`,
  `boom3` panic in iteration over unannotated `vec!`; rustc true x3, WASM 3x
  unreachable).
- **Numbers:** 1105 tests (compile_fail **157**, regressions **746**), selfhost
  **9/9** (`whole` **31,906,573 B**, valid; `selfhost_run_smoke` 31,446,786 B),
  fixpoint **c2 == c3 = 31,911,564 B** (c1 31,912,230; 108.4 s), guest
  **1163/1546 MiB** (reserve 502), browser gz 3.71 MB (big ok, Chrome 159),
  J5 454 / 10,867 ms (max module 46,872 B, guest peak 1546 MiB), J1 1172 tests
  / 24 suites, dashboard 1116 tests, audit 240/240, dist **31,912,230 B** (SHA
  `adcf3e5e…`), gate `--extended` **GATE OK**.

## v2.866 — String assignment s = <map_or/unwrap_or/String methods> and clone() chains

- **Forms:** `s = os.unwrap_or(String::from("d"));`,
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
  reassignments in sequence.
- **Boundaries:** String field/index assignments unchanged, `Option<Enum>`
  string bodies with string-match bindings, tuple field `.0` on chains,
  unannotated Vec let, tuple target, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new predicate helper `str_assign_uses_slots`
  (**109**) recognises String option adapters (map_or/map_or_else/
  unwrap_or/unwrap_or_else/unwrap/expect/unwrap_or_default on Option<String>/
  custom option sources), String methods (`trim*`/case/`replace*`/`repeat`/
  `join`/`with_extension`/`with_file_name`) and Option<String> variables;
  `check_stmt1_assign` (1,619 -> **1,620**) skips the `call_store_from_call`
  shortcut on a match and reaches `str_slots`. `str_opt_chain_src` (403 ->
  **407**) and `opt_str_chain_parts` (6,060 -> **6,113**) treat
  `clone()`/`to_owned()` transparently. Top unchanged: `FnCx::infer_chain`
  **13,969**, `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,247, `check_for_iter` 4,663. Browser
  `big ok` (Chrome 159, gz **3.71 MB**); guest **1.162/1.544 MiB** (reserve
  **504**).
- **Regression:** `string_assign_adapters_rustc_parity`: `run(0)` **8388607**,
  `run(5)` **8388607**, `run2(5)` **16777214** (23 checks: String::from/Var/
  format!, Option<String> unwrap_or/unwrap_or_else/map_or/map_or_else,
  Option<Struct> map_or/map_or_else, call-rooted mkp/mks map_or/map_or_else,
  `op.clone().clone().map_or`, trim/to_uppercase/replace/trim_start/trim_end/
  replacen via assignment, eager default counter, lazy default/closure counter,
  multiple reassignments) — rustc identical — plus three trap parities (`boom1`
  panic in None default closure of `unwrap_or_else`, `boom2` panic in Some
  closure of `map_or`, `boom3` panic in eager default; rustc true x3, WASM 3x
  unreachable).
- **Numbers:** 1104 tests (compile_fail **157**, regressions **745**), selfhost
  **9/9** (`whole` **31,876,906 B**, valid; `selfhost_run_smoke` 31,417,119 B),
  fixpoint **c2 == c3 = 31,881,897 B** (c1 31,882,563; 98.8 s), guest
  **1162/1544 MiB** (reserve 504), browser gz 3.71 MB (big ok, Chrome 159),
  J5 454 / 11,175 ms (max module 46,872 B, guest peak 1544 MiB), J1 1171 tests
  / 24 suites, dashboard 1115 tests, audit 240/240, dist **31,882,563 B** (SHA
  `b09276f0…`), gate `--extended` **GATE OK**.

## v2.865 — String-returning Option<Struct>/Option<String> map_or/map_or_else

- **Forms:** `let s: String = op.map_or(String::from("d"), |p| format!("{}-{}", p.x, p.y));`,
  `op.map_or_else(|| String::from("e"), |p| format!("a{}", p.x * 2))`,
  `mkp(n).map_or(String::from("f"), |p| ...)`, `mkp(n).map_or_else(|| ..., |p| ...)`,
  `op.clone().map(|p| P { .. }).map_or(..)`, `op.clone().filter(..).map_or_else(..)`,
  `os.map_or(String::from("j"), |x| format!("<{}>", x))`,
  `os.clone().map_or_else(|| String::from("l"), |x| x)`, `mks(n).map_or(..)`,
  `mks(n).map_or_else(..)`, `os.filter(..).map_or(..)`.
- **Semantics:** `map_or` evaluates the default eagerly once (Some/None) and the
  closure only in the Some branch; `map_or_else` evaluates the default only in
  the None branch and the closure only in the Some branch; closure blocks with
  local variables and `if` expressions, default blocks with counters, `format!`
  arguments and `==` comparisons.
- **Boundaries:** String assignment `s = <map_or>` (pre-existing
  Option<String> boundary), `Option<Enum>` string bodies with string-match
  bindings, tuple field `.0` on chains, unannotated Vec let, tuple target, D4
  host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `opt_str_map_or_slots` (**962**)
  classifies the receiver (Option<String> var/chain, custom option var,
  Option<String> call with 4-slot CallStore, call/chain adapters via
  `opt_ad_eval`), binds the payload (Str/Struct/Enum), infers default and
  closure separately via `str_slots` and builds a void If on the tag into
  result temps; new predicate helper `opt_str_map_or_src_ok` (**33**).
  `is_str_operand` 717 -> **765** (map_or/map_or_else recognition for
  comparisons), `check_let_str_fill` 3,189 -> **3,193** (MethodCall whitelist).
  Top unchanged: `FnCx::infer_chain` **13,969**, `FnCx::infer_methodcall`
  **12,590**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247,
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.70 MB**); guest
  **1162/1544 MiB** (reserve **504**).
- **Regression:** `option_map_or_string_rustc_parity`: `run(0)` **65535**,
  `run(5)` **65535**, `run2(5)` **131070** (16 checks: Option<Struct> map_or
  Some/None, map_or_else Some/None, call-rooted mkp(n).map_or/map_or_else,
  map chain, filter chain, Option<String> map_or/map_or_else,
  mks(n).map_or/map_or_else, eager default counter, lazy default/closure
  counter, format! arguments, closure block with `if`, double clone chain,
  filter comparison) — rustc identical — plus three trap parities (`boom1`
  panic in Some closure, `boom2` panic in None default closure (lazy), `boom3`
  panic in eager default; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1103 tests (compile_fail **157**, regressions **744**), selfhost
  **9/9** (`whole` **31,864,412 B**, valid; `selfhost_run_smoke` 31,404,625 B),
  fixpoint **c2 == c3 = 31,869,403 B** (c1 31,870,069; 100.8 s), guest
  **1162/1544 MiB** (reserve 504), browser gz 3.70 MB (big ok, Chrome 159),
  J5 454 / 9,672 ms (max module 46,872 B, guest peak 1544 MiB), J1 1170 tests /
  24 suites, dashboard 1114 tests, audit 240/240, dist **31,870,069 B** (SHA
  `c8c0ca49…`), gate `--extended` **GATE OK**.

## v2.864 — call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains

- **Forms:** `mkp(n).map_or(10, |p| p.x + p.y)`,
  `mkp(n).map_or_else(|| 20, |p| p.x * 2)`,
  `mkp(n).map(|p| P { .. }).map_or(30, |p| p.x + p.y)`,
  `mkp(n).filter(|p| p.x > 1).map_or_else(|| 40, |p| p.y)`,
  `mkp(n).clone().map_or(50, |p| p.x * 3)`,
  `mke(n).map_or_else(|| 60, |e| match e { E::A(a) => a + 2, E::B => 7 })`,
  `mkp(n).and_then(|p| Some(P { .. })).map_or(90, |p| p.x + p.y)`, eager/lazy
  default counters (`c1`/`c2`).
- **Boundaries:** String results for custom `map_or`, tuple field `.0` on
  chains, unannotated Vec let, tuple target, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `opt_chain_map_or_extra` (**139**)
  materialises the receiver via `opt_ad_eval` into a temp option and delegates
  to `MethodCall` `map_or`/`map_or_else` on the temp variable. New helper
  `opt_map_or_chain_src_ok` (**88**) recognises call/chain/method-call option
  sources incl. `clone`/adapters. Hook before `ptr_chain_extra` in
  `infer_chain`. `FnCx::infer_chain` **13,949 -> 13,969**; unchanged:
  `FnCx::infer_methodcall` **12,590**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247, `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.70 MB**); guest **1159/1540 MiB** (reserve **508**).
- **Regression:** `option_call_map_or_rustc_parity`: `run(0)` **511**,
  `run(5)` **511**, `run2(5)` **1022** (9 checks: `mkp(n).map_or` Some/None,
  `mkp(n).map_or_else` Some/None, `map(...).map_or`,
  `filter(...).map_or_else`, `clone().map_or`, `mke(n).map_or_else` with
  `match`, eager default counter, lazy default counter,
  `and_then(...).map_or`) — rustc identical — plus three trap parities
  (`boom1` panic in Some closure, `boom2` panic in None default closure
  (lazy), `boom3` panic in eager default; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1102 tests (compile_fail **157**, regressions **743**), selfhost
  **9/9** (`whole` **31,759,930 B**, valid; `selfhost_run_smoke` 31,300,143 B),
  fixpoint **c2 == c3 = 31,764,921 B** (c1 31,765,587; 102.5 s), guest
  **1159/1540 MiB** (reserve 508), browser gz 3.70 MB (big ok, Chrome 159),
  J5 454 / 10,369 ms (max module 46,872 B, guest peak 1540 MiB), J1 1169 tests
  / 24 suites, dashboard 1113 tests, audit 240/240, dist **31,765,587 B** (SHA
  `d2631bb9…`), gate `--extended` **GATE OK**.

## v2.863 — Option<Struct>/Option<Enum> map_or/map_or_else

- **Forms:** `op.map_or(10, |p| p.x + p.y)`, `op.map_or_else(|| 20, |p| p.x * 2)`,
  `oe.map_or(99, |e| match e { E::A(v) => v + 1, E::B => 7 })`, call results in
  variables, clone receivers (`op.clone().map_or(..)`), default blocks with
  counters (`{ c += 1; 10 }`), closure blocks with captures; scalar/bool
  results.
- **Semantics:** `map_or` evaluates the default eagerly and exactly once (Some
  and None); `map_or_else` evaluates the default only in the None branch and
  the closure only in the Some branch; `Option<Enum>::map_or` with `match` in
  the closure.
- **Boundaries:** call-rooted chains (`mkp(n).map_or(..)`/`map_or_else(..)`),
  String results for custom `map_or`, tuple field `.0` on chains, unannotated
  Vec let, tuple target, D4 host imports/lazy mount, unions/`repr`/inline asm
  stay open.
- **Implementation/frames:** new helper `option_custom_map_or_make` (**352**)
  binds struct/enum payloads, infers default/closure separately and builds the
  tag If. New helper `opt_map_or_make` (**528**) holds the scalar code
  extracted from `infer_methodcall` plus custom dispatch, lowering
  `FnCx::infer_methodcall` from **13,045** to **12,590**. Unchanged:
  `FnCx::infer_chain` **13,949**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247, `opt_chain_finish_map_or` 379, `check_for_iter`
  4,663. Browser `big ok` (Chrome 159, gz **3.69 MB**); guest **1158/1540 MiB**
  (reserve **508**).
- **Regression:** `option_custom_map_or_rustc_parity`: `run(0)` **511**,
  `run(5)` **511**, `run2(5)` **1533** (9 checks: eager map_or default counter
  Some/None, lazy map_or_else default counter Some/None, None-only closure
  counter, None-only eager default counter, `Option<E>::map_or` with match,
  `Option<E>::map_or_else` with match, call result in variable, some counter
  combinations `c8a`/`c8b`, annotated let) — rustc identical — plus three trap
  parities (`boom1` panic in Some closure, `boom2` panic in None default
  closure (lazy), `boom3` panic in eager default; rustc true x3, WASM 3x
  unreachable).
- **Numbers:** 1101 tests (compile_fail **157**, regressions **742**), selfhost
  **9/9** (`whole` **31,734,066 B**, valid; `selfhost_run_smoke` 31,274,279 B),
  fixpoint **c2 == c3 = 31,739,057 B** (c1 31,739,723; 98.8 s), guest
  **1158/1540 MiB** (reserve 508), browser gz 3.69 MB (big ok, Chrome 159),
  J5 454 / 9,449 ms (max module 46,872 B, guest peak 1540 MiB), J1 1168 tests /
  24 suites, dashboard 1112 tests, audit 240/240, dist **31,739,723 B** (SHA
  `72d3c54d…`), gate `--extended` **GATE OK**.

## v2.862 — field access on chain expressions

- **Forms:** `op.map(|p| P { x: p.x + 1, y: p.y * 2 }).unwrap_or(P { x: 0, y: 0 }).x`,
  `op.unwrap_or(P { x: 3 + n, y: 4 }).x + op.unwrap_or(P { x: 1, y: 2 + n }).y`,
  `mkp(n).map(..).unwrap_or(P { .. }).x`, `mk(n).x`,
  `mk(n).x * 2 + mk(n + 1).y`, `if mk(n).x > 5 { .. }`, `mk(n).x as i64` —
  also multiple times in one expression and with `Option<Struct>::clone`
  chains.
- **Boundaries:** tuple field `.0` on chains, unannotated Vec let, tuple
  target, `SystemTime::checked_duration_since` (not a rustc API), D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** `parse_unary_and_cast` (1,308 -> **1,427**)
  desugars postfix `.field` on arbitrary expressions to
  `Expr::Block { let \u{1}fcN = <primary>; \u{1}fcN.field }`; assignment
  targets followed by `=`/compound operator are excluded and passed to
  `parse_stmt` as before (`o.xs[0].a = n` stays `StoreIndexField`). Unchanged:
  `FnCx::infer_chain` **13,949**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247,
  `parse_primary_ident` 3,161, `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.69 MB**); guest **1157/1538 MiB** (reserve **510**).
- **Regression:** `chain_field_access_rustc_parity`: `run(0)` **251**,
  `run(5)` **251**, `run2(5)` **502** (8 checks: Option-chain `.x` Some/None,
  `.y + .y` twice, `unwrap_or` chains `.x + .y`, `mk(n).x`,
  `mk(n).x * 2 + mk(n + 1).y`, field in `if` condition, `.x as i64`,
  map-map-unwrap_or `.y`) — rustc identical — plus three trap parities
  (`boom1` panic after chain field value, `boom2` panic after call field
  value, `boom3` panic in map closure of a field chain; rustc true x3, WASM
  3x unreachable).
- **Numbers:** 1100 tests (compile_fail **157**, regressions **741**), selfhost
  **9/9** (`whole` **31,694,137 B**, valid; `selfhost_run_smoke` 31,234,350 B),
  fixpoint **c2 == c3 = 31,699,132 B** (c1 31,699,794; 101.9 s), guest
  **1157/1538 MiB** (reserve 510), browser gz 3.69 MB (big ok, Chrome 159),
  J5 454 / 9,531 ms (max module 46,872 B, guest peak 1538 MiB), J1 1167 tests /
  24 suites, dashboard 1111 tests, audit 240/240, dist **31,699,794 B** (SHA
  `4ba23a6c…`), gate `--extended` **GATE OK**.

## v2.861 — raw pointer methods on chain receivers

- **Forms:** `v.as_ptr().is_null()`, `v.as_ptr().add(3).is_null()`,
  `p.add(1).is_null()`, `p.add(1).addr()`, `v.as_ptr().addr()`,
  `v.as_mut_ptr().wrapping_offset(1).addr()`, `v.as_ptr().read()` /
  `p.add(1).read()` / `read_unaligned` / `read_volatile`,
  `v.as_mut_ptr().write(x)` / `v.as_mut_ptr().add(1).write(x)` /
  `write_unaligned` / `write_volatile`, `p.add(2).offset_from(p)` /
  `p.add(2).offset_from(v.as_ptr())`, including dynamic `usize` offset
  (`add(idx)`).
- **Boundaries:** `SystemTime::checked_duration_since` is not a rustc API,
  field access on chains (`...unwrap_or(P { .. }).x`), unannotated Vec let,
  tuple target, D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `ptr_chain_extra` (**208**)
  materialises the chain receiver into a temp slot, defines synthetic pointer
  markers (`\u{1}ptr:<ty>:` / `\u{1}ptrn:<name>:`) and delegates to the
  existing `ptr_method_extra`. New helper `ptr_expr_kind` (**88**) determines
  the pointee type/name for variables, `as_ptr()`/`as_mut_ptr()` on
  `Vec<scalar>`/`VecNamed` and pointer arithmetic chains. The existing string
  chain block in `infer_chain` was extracted into `str_chain_method_extra`
  (**221**), lowering `FnCx::infer_chain` from **14,114** to **13,949**.
  Unchanged: `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,247, `check_for_iter` 4,663,
  `match_checked_duration_since` **739**. Browser `big ok` (Chrome 159, gz
  **3.69 MB**); guest **1157/1538 MiB** (reserve **510**).
- **Regression:** `ptr_chain_methods_rustc_parity`: `run(0)` **65519**,
  `run(5)` **65519**, `run2(5)` **131038** (16 checks: `p.read`,
  `p.add(1).read`, `v.as_ptr().add(2).read`, `!as_ptr().is_null()`,
  `add(3).is_null()` negative, `offset_from(p)`, `offset_from(v.as_ptr())`,
  `p.add(1).addr()`, `v.as_ptr().addr()`, `as_mut_ptr().write`,
  `as_mut_ptr().add(1).write`, `write_unaligned`, `read_volatile`,
  `write_volatile`, `q2.write_unaligned`, `add(idx)` with `usize`) — rustc
  identical — plus three trap parities (`boom1` panic after chain `read`,
  `boom2` panic after chain `write`, `boom3` panic after `offset_from`; rustc
  true x3, WASM 3x unreachable).
- **Numbers:** 1099 tests (compile_fail **157**, regressions **740**), selfhost
  **9/9** (`whole` **31,689,096 B**, valid; `selfhost_run_smoke` 31,229,309 B),
  fixpoint **c2 == c3 = 31,694,091 B** (c1 31,694,753; 96.7 s), guest
  **1157/1538 MiB** (reserve 510), browser gz 3.69 MB (big ok, Chrome 159),
  J5 454 / 9,399 ms (max module 46,872 B, guest peak 1538 MiB), J1 1166 tests /
  24 suites, dashboard 1110 tests, audit 240/240, dist **31,694,753 B** (SHA
  `f9d6123b…`), gate `--extended` **GATE OK**.

## v2.860 — Instant::checked_duration_since match guards and Option<Duration> lets

- **Forms:** `match t.checked_duration_since(z)` with `Some(d) if d.as_secs() == 10 => ...`,
  several `Some`/`None` arms in order, guards on bound/outer variables and
  side-effect helpers (`chk(&mut k, ..)`), `None if ...` guards, `_` fallback,
  value and statement arms, annotated `let d: Option<Duration> = t.checked_duration_since(z);`
  and unannotated lets.
- **Boundaries:** `SystemTime::checked_duration_since` is not a rustc API
  (outside parity), field access on chains (`...unwrap_or(P { .. }).x`),
  unannotated Vec let, tuple target, D4 host imports/lazy mount,
  unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `match_checked_duration_since`
  (**739**) converts `Some`/`None` patterns into the existing
  `duration_since_arm_chain` chain (tag `rv >= av`, diff `rv - av`). New helper
  `checked_duration_since_let_init` (**305**) fills annotated
  `Option<Duration>` lets (`InitGroup` tag/diff). Dispatch in
  `infer_matchcall` (2,599 -> **2,644**, MethodCall + Chain) and hook in
  `check_let_opt` (3,217 -> **3,223**). `match_duration_since` **594**
  unchanged; top unchanged: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247; `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.69 MB**); guest **1156/1536 MiB** (reserve **512**).
- **Regression:** `instant_checked_duration_since_match_guards_rustc_parity`:
  `run(0)` **8358673**, `run(10)` **8360721**, `run2(10)` **25082163** (12 checks:
  Some guards `==`/`>`, order, None path, zero difference `&&`, n-dependent
  guards, guard side effects `chk(&mut k, ..)` incl. skipped Some guard on None
  path, value matches, annotated `Option<Duration>` lets Some/None,
  `Instant::now()` match, None guard with `chk`) — rustc identical — plus three
  trap parities (`boom1` panic in Some guard, `boom2` panic in None guard,
  `boom3` panic in Some body; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1098 tests (compile_fail **157**, regressions **739**), selfhost
  **9/9** (`whole` **31,654,877 B**, valid; `selfhost_run_smoke` 31,195,090 B),
  fixpoint **c2 == c3 = 31,659,872 B** (c1 31,660,534; 89.4 s), guest
  **1156/1536 MiB** (reserve 512), browser gz 3.69 MB (big ok, Chrome 159),
  J5 454 / 8,202 ms (max module 46,872 B, guest peak 1536 MiB), J1 1165 tests /
  24 suites, dashboard 1109 tests, audit 240/240, dist **31,660,534 B** (SHA
  `ccac3f72…`), gate `--extended` **GATE OK**.

## v2.859 — matches! guards on SystemTime::duration_since/elapsed

- **Forms:** `matches!(t.duration_since(zero), Ok(d) if d.as_secs() == 10)`,
  `matches!(earlier.duration_since(zero), Err(e) if e.duration().as_secs() == 4)`,
  `Ok(_)`/`Err(_)` without guards, combined `&&` guards, guards with
  side-effect helpers (`bump(&mut k, ..)`),
  `matches!(now.elapsed(), Ok(d) if d.as_secs() >= 0)`; as bool let / if
  condition and under `!matches!(...)`.
- **Boundaries:** field access on chains (`...unwrap_or(P { .. }).x`),
  `checked_duration_since` on `SystemTime`, unannotated Vec let, tuple target,
  D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** `parse_matches_macro` (1,709 -> **1,981**)
  recognises `Ok(...)`/`Err(...)` after the comma with an optional `if` guard
  and builds `Expr::MatchCall` with `MatchPat::ResOk`/`ResErr` plus a bool wild
  fallback; typechecking runs through the unchanged `match_duration_since`
  (**594**). Top unchanged: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247; `check_for_iter` 4,663. Browser `big ok`
  (Chrome 159, gz **3.68 MB**); guest **1154/1534 MiB** (reserve **514**).
- **Regression:** `duration_since_matches_guards_rustc_parity`: `run(0)`
  **15231**, `run(10)` **15743**, `run2(10)` **31486** (16 checks: Ok guard
  `==`/`>`, `Ok(_)`, `Err` guard `as_secs`/`as_millis`, `Err(_)`, `&&` guard,
  n-dependent guards, guard side effects `bump(&mut k, ..)` with
  `b1`/`b2`/`b3`/`k == 3`, `elapsed` guards) — rustc identical — plus three trap
  parities (`boom1` panic in Ok guard, `boom2` panic in Err guard, `boom3`
  panic after `matches!` result; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1097 tests (compile_fail **157**, regressions **738**), selfhost
  **9/9** (`whole` **31,585,558 B**, valid; `selfhost_run_smoke` 31,125,771 B),
  fixpoint **c2 == c3 = 31,590,553 B** (c1 31,591,215; 98.8 s), guest
  **1154/1534 MiB** (reserve 514), browser gz 3.68 MB (big ok, Chrome 159),
  J5 454 / 8,273 ms (max module 46,872 B, guest peak 1534 MiB), J1 1164 tests /
  24 suites, dashboard 1108 tests, audit 240/240, dist **31,591,215 B** (SHA
  `ecf22b56…`), gate `--extended` **GATE OK**.

## v2.858 — match guards on SystemTime::duration_since/elapsed

- **Forms:** `match t.duration_since(u)` and `match now.elapsed()` accept guards:
  `Ok(d) if d.as_secs() == 10 => ...`, several `Ok(d) if ...` arms in order,
  `Ok(_)` fallback, `Err(e) if e.duration().as_secs() == 4 => ...`, several
  `Err` guards, `Err(_)` and `_` fallbacks; value and statement arms, guards
  on the bound variable, outer variables and side-effect helpers (guard
  pending statements run only on the matching Ok/Err path), `elapsed` guards.
- **Boundaries:** `matches!(duration_since(...), Ok(d) if ...)` stays a parser
  boundary; `checked_duration_since` on `SystemTime`, unannotated Vec let,
  tuple target, D4 host imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** `match_duration_since` (1,179 -> **594**) delegates
  to the new helper `duration_since_arm_chain` (**361**: Ok/Err binding incl.
  `stime_err` marker, bool guard check, pending isolation of guards, arm
  building, nested If chain with type/value checks) and
  `duration_since_unit_chain_stmts` (**153**: flattens statement chains into
  Void-If statements). `iflet_duration_since` (**404**) unchanged. Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,663. Browser `big ok` (Chrome 159, gz **3.68 MB**); guest
  **1154/1533 MiB** (reserve **515**).
- **Regression:** `duration_since_match_guards_rustc_parity`: `run(0)`
  **1058161697**, `run(5)` **1058161697**, `run2(5)` **-1120482205** (12 checks:
  Ok guards `==`, `>`, order, Err guards `==`, `>`, order, zero difference,
  n-dependent guard, guard side effects `chk(&mut k, ..)` incl. skipped Ok
  guard on Err path, value-match guards, combined `&&` guards, `elapsed`
  guard) — rustc identical — plus three trap parities (`boom1` panic in Ok
  guard, `boom2` panic in Err body, `boom3` panic in Err guard; rustc true x3,
  WASM 3x unreachable).
- **Numbers:** 1096 tests (compile_fail **157**, regressions **737**), selfhost
  **9/9** (`whole` **31,574,601 B**, valid; `selfhost_run_smoke` 31,114,814 B),
  fixpoint **c2 == c3 = 31,579,596 B** (c1 31,580,258; 88.0 s), guest
  **1154/1533 MiB** (reserve 515), browser gz 3.68 MB (big ok, Chrome 159),
  J5 454 / 8,304 ms (max module 46,872 B, guest peak 1533 MiB), J1 1163 tests /
  24 suites, dashboard 1107 tests, audit 240/240, dist **31,580,258 B** (SHA
  `20389a3e…`), gate `--extended` **GATE OK**.

## v2.857 — custom Option<Struct>/<Enum> adapter chains and clone() receivers

- **Chained adapters:** `o.map(|p| P { x: p.x + 1, y: p.y }).map(|z| z.x + z.y).unwrap_or(0)`,
  `o.map(..).filter(..).map(..)`, `o.and_then(|p| Some(P { .. })).map(|z| z.x)`,
  `o.map(..).and_then(|z| Some(P { .. })).map(|w| w.x)`; also for
  `Option<E>` with payload/unit variants and `match` in `map`/`and_then`/`filter`;
  annotated `let q: Option<P> = o.map(..).filter(..)`.
- **`clone()` receivers:** `o.clone().map(|p| ..).unwrap_or(0)`,
  `o.clone().filter(..).map(..)`, `o.clone().and_then(..).map(..)`,
  `let q: Option<P> = o.clone().map(..)`.
- **Boundaries:** field access directly on chains (`...unwrap_or(P { .. }).x`),
  unannotated Vec let, tuple target, `duration_since` guards, D4 host
  imports/lazy mount, unions/`repr`/inline asm stay open.
- **Implementation/frames:** new helper `opt_ad_is_custom_root` (**76**) detects
  chains rooted at a custom-option variable (`opt_custom_opt_suffix` non-empty;
  `clone`/`to_owned` transparent). `opt_ad_terminal_chain` (**221**, unchanged)
  accepts custom-rooted chains besides call roots (`opt_ad_is_call_root` **65**
  unchanged). `opt_ad_eval` (515 -> **530**) treats `clone()`/`to_owned()` in
  chains transparently; the `check_let_opt` interception also fires for
  `is_named && opt_ad_is_custom_root`. Top unchanged: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,247; `check_for_iter` 4,663. Browser
  `big ok` (Chrome 159, gz **3.68 MB**); guest **1153/1532 MiB** (reserve
  **516**).
- **Regression:** `option_custom_chained_adapters_rustc_parity`: `run(0)`
  **8191**, `run(5)` **8191**, `run2(5)` **16382** (13 checks: map-map,
  map-filter-map, clone-map, clone-map-let, clone-filter-map,
  clone-and_then-map, and_then-map, map-and_then-map, map-filter-let,
  Enum-map-match, Enum-clone-and_then-match, filter-is_some, is_some_and) —
  rustc identical — plus three trap parities (`boom1` `unwrap` on None chain,
  `boom2` panic in `unwrap_or_else` closure on None, `boom3` panic in filter
  closure on Some; rustc true x3, WASM 3x unreachable).
- **Numbers:** 1095 tests (compile_fail **157**, regressions **736**), selfhost
  **9/9** (`whole` **31,551,614 B**, valid; `selfhost_run_smoke` 31,091,827 B),
  fixpoint **c2 == c3 = 31,556,609 B** (c1 31,557,271; 99.8 s), guest
  **1153/1532 MiB** (reserve 516), browser gz 3.68 MB (big ok, Chrome 159),
  J5 454 / 8,175 ms (max module 46,872 B, guest peak 1532 MiB), J1 1162 tests /
  24 suites, dashboard 1106 tests, audit 240/240, dist **31,557,271 B** (SHA
  `86e04fca…`), gate `--extended` **GATE OK**.

## v2.856 — raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq

- **Address:** `p.addr()` and `p.expose_provenance()` on raw pointer variables
  (`*const`/`*mut` for scalar, custom struct, Box/Box2/BoxArr markers) return
  the i32 address (usize-erased), e.g. `p.addr() != 0`,
  `p.addr() == q.addr()`, `z.addr() == 0` for `std::ptr::null::<i32>()`,
  `p.addr() == p.expose_provenance()`.
- **Comparison:** `std::ptr::eq(p, q)`/`ptr::eq`/`core::ptr::eq` and
  `std::ptr::addr_eq`/`ptr::addr_eq`/`core::ptr::addr_eq` for pointer
  variables, pointer copies (`let q: *const i32 = p;`), `null::<T>()` arguments
  and `as_ptr()` results; `p == q`/`!=` and casts `p as i32`/`p as usize` stay;
  non-pointer arguments report `{name} erwartet zwei rohzeiger`.
- **Boundaries:** repeated `&x` borrows still create separate address cells
  (address equality of two `&x` expressions differs from rustc; pointer copies
  compare correctly), unions/`repr`/`#[link]`/C variadics, inline asm,
  unannotated Vec let, tuple target, custom-payload option adapters,
  `duration_since` guards and D4 host imports/lazy mount stay open.
- **Implementation/frames:** `ptr_method_extra` (341 -> **360**) implements
  `addr`/`expose_provenance` with the same isptr detection as `is_null` and
  returns the address slot variable. New helper `ptr_eq_extra` (151) checks
  both arguments via `is_ptr_like_expr` (two pointers, else German error),
  infers them with `Some(Ty::I32)` and builds `TExpr::Bin { Eq, Bool, I32 }`.
  `is_ptr_like_expr` (77 -> **91**) additionally accepts
  `ptr::null`/`ptr::null_mut` calls (`core::`/`std::` too). Top unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,663; `ptr_method_extra` 360; `ptr_eq_extra` 151;
  `is_ptr_like_expr` 91; browser `big ok` (Chrome 159, gz **3.67 MB**); guest
  **1153/1532 MiB** (reserve **516**).
- **Regression:** `ptr_addr_and_eq_rustc_parity`: `run` **2047** (11 checks:
  `p.addr() != 0`, `p.addr() == q.addr()` with pointer copy,
  `std::ptr::eq(p, q)`, `std::ptr::addr_eq(p, q)`, `null.addr() == 0`,
  `ptr::eq(null, null())`, `!ptr::eq(p, null)`,
  `p.expose_provenance() == q.addr()`, `*mut` variable `pm.addr() != 0`,
  deref reads `*p` and `*pm` with values) — rustc identical (n=0 and n=5) —
  plus two trap parities (`boom1` panic after `p.addr() != 0`, `boom2` panic
  after `!ptr::eq(p, null)`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1094 tests (compile_fail **157**, regressions **735**), selfhost
  **9/9** (`whole` **31,540,874 B**, valid; `selfhost_run_smoke` 31,081,087 B),
  fixpoint **c2 == c3 = 31,545,869 B** (c1 31,546,531; 92.5 s), guest
  **1153/1532 MiB** (reserve 516), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 8,123 ms (max module 46,872 B, guest peak 1532 MiB), J1 1161 tests /
  24 suites, dashboard 1105 tests, audit 240/240, dist **31,546,531 B** (SHA
  `18644d65…`), gate `--extended` **GATE OK**.

## v2.855 — for loops over filter+rev+enumerate/step_by

- **Combinations:** `for (i, x) in v.iter().filter(|y| **y > 0).rev().enumerate()`
  (descending filter order, indices 0.. in traversal order),
  `rev().filter(..).enumerate()`, `filter(..).rev().skip(1).enumerate().take(2)`
  (enumerate after skip, labels from 0), `filter(..).rev().enumerate().take(2)`,
  `rev().filter(..).enumerate().skip(1)` (labels from 1),
  `filter(even).rev().step_by(2)` = 62, `rev().filter(>2).step_by(2)` = 64.
- **Boundaries:** `filter(...).enumerate().rev()`/`step_by(...).rev()` remains
  rejected (`for-iter: 'rev' nach 'enumerate'/'step_by' mit filter nicht unterstützt`;
  rustc requires `ExactSizeIterator` there); unannotated Vec let, tuple target,
  custom-payload option adapters, `duration_since` guards and D4 host
  imports/lazy mount stay open.
- **Implementation/frames:** `check_for_iter` (4,658 -> **4,663**) replaces the
  general `rev && (enumerate || has_step)` error with a position scan in
  `peel_seq`: only rejected when `enumerate`/`step_by` is inside `rev`
  (`pk_e == 1 || pk_e == 5` with `pi_e > rev_pos`). Valid cases go through the
  existing runtime stage model (`for_runtime_stages_build` 58,
  `for_runtime_wrap` 302, `for_runtime_take_checks` 72 unchanged) and the
  descending loop head. The compile_fail boundary was replaced by
  `for_filter_enumerate_rev_lehnt_ab` (compile_fail stays **157**). Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,663; browser `big ok` (Chrome 159, gz **3.67 MB**); guest
  **1152/1531 MiB** (reserve **517**).
- **Regression:** `for_filter_rev_enumerate_step_rustc_parity`: `run` **127**
  (7 checks: `filter(>0).rev().enumerate()` sum 1521,
  `rev().filter(even).enumerate()` 312,
  `filter(even).rev().skip(1).enumerate().take(2)` 106,
  `filter(even).rev().step_by(2)` = 62, `rev().filter(>2).step_by(2)` = 64,
  `filter(>0).rev().enumerate().take(2)` 111,
  `rev().filter(>0).enumerate().skip(1)` 1515) — rustc identical (n=0 and
  n=5) — plus two trap parities (`boom1` panic in filter closure during
  reverse scan, `boom2` panic in enumerate body; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1093 tests (compile_fail **157**, regressions **734**), selfhost
  **9/9** (`whole` **31,517,146 B**, valid; `selfhost_run_smoke` 31,057,359 B),
  fixpoint **c2 == c3 = 31,522,141 B** (c1 31,522,803; 84.6 s), guest
  **1152/1531 MiB** (reserve 517), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 8,569 ms (max module 46,872 B, guest peak 1531 MiB), J1 1160 tests /
  24 suites, dashboard 1104 tests, audit 240/240, dist **31,522,803 B** (SHA
  `7d0226e2…`), gate `--extended` **GATE OK**.

## v2.854 — Inline/unannotated Option<Struct>::and_then with conditional bodies

- **Unannotated:** `let r = o.and_then(|p| if p.x > 2 { Some(P { x: p.x + 3, y: p.y }) } else { None });`,
  block body with pre-statement/counter (`{ cnt += 1; if .. { Some(P { .. }) } else { None } }`),
  nested `match` body (`match p.x { 0 => None, _ => Some(P { x: p.x + 4, y: p.y }) }`),
  `Some`/`None` paths.
- **Inline `if let`:** `if let Some(q) = o.and_then(|p| if p.x > 2 { Some(P { x: p.x + 3, y: p.y }) } else { None }) { .. }`,
  also block body with pre-statements and `else` branch; `None` receiver keeps
  closure/pre-statements unexecuted (counter 0, panic laziness).
- **Boundaries:** `rev` with `filter` and `enumerate`/`step_by`, unannotated Vec
  let, tuple target, custom-payload option adapters, `duration_since` guards
  and D4 host imports/lazy mount stay open.
- **Implementation/frames:** new helper `opt_and_then_cond_make` (47) allocates
  result option slots (`__opt_<sfx>`) and calls existing
  `opt_and_then_cond_body` (270 unchanged). `option_custom_closure_make`
  (1,475 -> **1,484**) detects `Expr::If`/`Expr::MatchE`/`Expr::Block` in the
  `and_then` branch before the literal path, unbinds the already bound closure
  parameter and delegates (annotated lets already went through
  `check_let_opt`/`opt_and_then_cond_body`; unannotated via
  `try_let_option`/`option_closure_make`, inline via
  `iflet_opt_adapter`/`opt_ad_eval`). Top unchanged: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `opt_and_then_cond_body` 270;
  `opt_and_then_cond_make` 47; `option_custom_closure_make` 1,484; browser
  `big ok` (Chrome 159, gz **3.67 MB**); guest **1152/1531 MiB** (reserve
  **517**).
- **Regression:** `option_and_then_cond_bodies_rustc_parity`: `run` **255**
  (8 checks: unannotated `and_then` if body with field arithmetic, block body
  with counter/pre-statement, filter-false else branch, `None` receiver with
  counter 0/lazy, inline `if let` if body, `match` body, block body without
  pre, `mk(n)` receiver Some/None) — rustc identical (n=0 and n=5) — plus two
  trap parities (`boom1` panic in `and_then` if body, `boom2` division by zero
  in `and_then` body; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1092 tests (compile_fail **157**, regressions **733**), selfhost
  **9/9** (`whole` **31,516,945 B**, valid; `selfhost_run_smoke` 31,057,158 B),
  fixpoint **c2 == c3 = 31,521,940 B** (c1 31,522,602; 88.0 s), guest
  **1152/1531 MiB** (reserve 517), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 8,384 ms (max module 46,872 B, guest peak 1531 MiB), J1 1159 tests /
  24 suites, dashboard 1103 tests, audit 240/240, dist **31,522,602 B** (SHA
  `6331884f…`), gate `--extended` **GATE OK**.

## v2.853 — for loops over filter+rev+take/skip bounds

- **Combinations:** `for x in v.iter().filter(|y| **y > 0).rev().take(2)` (descending
  iteration, reverse filter, take counter + loop-top break),
  `filter(|y| **y % 2 == 0).rev().take(3)`, `filter(|y| **y > 1).rev().skip(2)`
  (skip in reverse direction), `filter(..).rev().skip(1).take(2)` (skip before
  take), `rev().filter(|y| **y % 2 == 1).take(2)` (order rev/filter),
  `filter(...).rev().take(0)` (body not executed).
- **Boundaries:** `rev` together with `filter` and `enumerate`/`step_by` remains
  rejected (`for-iter: 'rev' zusammen mit filter und enumerate/step_by nicht unterstützt`);
  inline `o.and_then(|p| if ..)` on Option<Struct>, unannotated Vec let, tuple
  target, custom-payload option adapters, `duration_since` guards and D4 host
  imports/lazy mount stay open.
- **Implementation/frames:** in `check_for_iter` (4,658 unchanged) the general
  `use_rt && rev` error is removed; only `rev` with `filter` and
  `enumerate`/`step_by` stays rejected. The existing runtime stage model
  (`for_runtime_stages_build` 58, `for_runtime_wrap` 302,
  `for_runtime_take_checks` 72 unchanged) carries filter/skip/take stages in
  reverse direction; the descending loop head (`for_map_loop_head` with `rev`)
  starts at `len-1` and checks `>= 0`. The old compile_fail boundary was
  replaced by `for_filter_rev_enumerate_lehnt_ab` (compile_fail stays **157**).
  Top unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `for_runtime_wrap` 302;
  `for_runtime_stages_build` 58; `for_runtime_take_checks` 72; browser
  `big ok` (Chrome 159, gz **3.67 MB**); guest **1152/1531 MiB** (reserve
  **517**).
- **Regression:** `for_filter_rev_bounds_rustc_parity`: `run` **63** (6 checks:
  `filter(>0).rev().take(2)` = 65, `filter(even).rev().take(3)` = 642,
  `filter(>1).rev().skip(2)` = 432, `rev().filter(odd).take(2)` = 53,
  `filter(<=4).rev().skip(1).take(2)` = 32, `filter(>0).rev().take(0)` empty)
  — rustc identical (n=0 and n=5) — plus two trap parities (`boom1` panic in
  filter closure during reverse scan, `boom2` panic in body; rustc true x2,
  WASM 2x unreachable).
- **Numbers:** 1091 tests (compile_fail **157**, regressions **732**), selfhost
  **9/9** (`whole` **31,504,050 B**, valid; `selfhost_run_smoke` 31,044,263 B),
  fixpoint **c2 == c3 = 31,509,045 B** (c1 31,509,707; 86.3 s), guest
  **1152/1531 MiB** (reserve 517), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 8,385 ms (max module 46,872 B, guest peak 1531 MiB), J1 1158 tests /
  24 suites, dashboard 1102 tests, audit 240/240, dist **31,509,707 B** (SHA
  `bff47819…`), gate `--extended` **GATE OK**.

## v2.852 — Option<E>::map with match over payload enum literals + enum value matches

- **Enum value match init:** `let y: E = match e { E::A(v) => E::A(v + 1), E::B => E::B };`
  (annotated enum let), incl. `if` arms
  (`E::A(v) => if v > 2 { E::A(v * 2) } else { E::B }`) and wildcard arm
  (`_ => E::B`).
- **`Option<E>::map` with match:**
  `let r: Option<E> = o.map(|e| match e { E::A(v) => E::A(v + 1), E::B => E::B });`
  for `Some(E::A(n))`, `Some(E::B)` and `None` receiver (lazy: closure/match
  only runs on Some); unannotated and with nested if arm.
- **Boundaries:** `for` `filter`+`rev`+bounds, inline
  `o.and_then(|p| if .. { Some(P{..}) } else { None })` on Option<Struct>,
  unannotated Vec let, tuple target, custom-payload option adapters,
  `duration_since` guards and D4 host imports/lazy mount stay open.
- **Implementation/frames:** new helper `enum_match_assign` (697) binds enum
  arm patterns like `option_match_assign` (scalar/string/custom binds, pre
  assignments, `env_restore`/`unbind`), builds the tag `If` chain backwards
  and uses the wild arm as else; arm values go through
  `enum_if_assign`/`enum_assign` into target slots. `enum_if_assign` (343 ->
  **350**) dispatches `Expr::MatchE` to the helper (recursive if arms).
  `check_let_tyname` accepts `MatchE` as init in the enum branch via
  `enum_if_assign`. `option_custom_closure_make` (1,237 -> **1,475**) handles
  `MatchE` bodies in the `map` branch: enum target from arm literals, temp
  enum slots + `enum_match_assign` in pending, payload `FieldGet`s to
  `opt_custom_lit_some_res`, `opt_closure_env_done`. Top unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `enum_match_assign` 697;
  `option_custom_closure_make` 1,475; `check_let_opt` 3,217;
  `try_let_option` 551; `option_zip_make` 863; `iflet_opt_adapter` 236;
  browser `big ok` (Chrome 159, gz **3.67 MB**); guest **1152/1531 MiB**
  (reserve **517**).
- **Regression:** `option_enum_match_literals_rustc_parity`: `run(0)` **14** /
  `run(5)` **31** (5 checks: enum value match init, `Option<E>::map` match on
  `Some(E::A(..))`, `Some(E::B)`, `None` receiver, nested if arm + wildcard
  `_ => E::B`) — rustc identical — plus two trap parities (`boom1` panic in
  enum match map closure, `boom2` division by zero in a match arm value; rustc
  true x2, WASM 2x unreachable).
- **Numbers:** 1090 tests (compile_fail **157**, regressions **731**), selfhost
  **9/9** (`whole` **31,504,042 B**, valid; `selfhost_run_smoke` 31,044,255 B),
  fixpoint **c2 == c3 = 31,509,037 B** (c1 31,509,699; 76.2 s), guest
  **1152/1531 MiB** (reserve 517), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 8,421 ms (max module 46,872 B, guest peak 1531 MiB), J1 1157 tests /
  24 suites, dashboard 1101 tests, audit 240/240, dist **31,509,699 B** (SHA
  `402fb1c2…`), gate `--extended` **GATE OK**.

## v2.851 — Inline if-let on var-rooted Option<Struct>/<Enum> map/filter->map chains

- **Map inline:** `if let Some(q) = o.map(|p| P { x: p.x + 1, y: p.y }) { .. }`,
  `o.map(|p| { cnt += 1; P { x: p.x * 2, y: p.y + cnt } })` (block body with
  counter), `oe.map(|_| E::A(7))` (`Option<E>` with match on payload), `None`
  receiver: closure (incl. `panic!`) is not executed.
- **Filter->map inline:** `if let Some(q) = o.filter(|p| p.x > 2).map(|p| { let k = 2; P { x: p.x + k, y: p.y + k } }) { .. }`;
  map closure runs only on a filter hit (panic/counter semantics checked).
- **Boundaries:** inline `if let Some(q) = o.and_then(|p| if p.x > 2 { Some(P { .. }) } else { None })`
  (option-and_then on Option<custom> only `Some(expression)`),
  `Option<E>::map` with match over payload enum literals, `for`
  `filter`+`rev`+bounds, unannotated Vec let, tuple target, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount stay
  open.
- **Implementation/frames:** `opt_ad_has_adapter` (36 -> **41**) also accepts
  `Expr::MethodCall` adapters; new helper `opt_ad_root_var` (46) finds the root
  variable of a var-rooted chain/method call recursively via `ast_of`.
  `iflet_opt_adapter` (228 -> **236**) extends the condition to var-rooted
  adapters only for custom payloads (`opt_custom_opt_suffix` non-empty) so
  scalar/string options stay on their existing special paths; `opt_ad_eval`
  (v2.849 MethodCall adapter conversion) materializes the chain into temp
  slots, binds the struct/enum payload and builds the if. Top unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `iflet_opt_adapter` 236; `opt_ad_has_adapter` 41;
  `opt_ad_root_var` 46; `check_let_opt` 3,217; `try_let_option` 551;
  `option_zip_make` 863; browser `big ok` (Chrome 159, gz **3.67 MB**); guest
  **1150/1528 MiB** (reserve **520**).
- **Regression:** `option_inline_iflet_map_rustc_parity`: `run` **31** (5
  checks: inline map struct literal, inline filter->map block body 2-field P,
  inline map block body with counter, inline `Option<E>` map with enum literal
  and match, `None` receiver without closure execution/panic) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1` panic in inline
  map closure, `boom2` panic in inline filter closure; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1089 tests (compile_fail **157**, regressions **730**), selfhost
  **9/9** (`whole` **31,435,363 B**, valid; `selfhost_run_smoke` 30,975,576 B),
  fixpoint **c2 == c3 = 31,440,358 B** (c1 31,441,020; 76.2 s), guest
  **1150/1528 MiB** (reserve 520), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 7,740 ms (max module 46,872 B, guest peak 1528 MiB), J1 1156 tests /
  24 suites, dashboard 1100 tests, audit 240/240, dist **31,441,020 B** (SHA
  `6d9ce325…`), gate `--extended` **GATE OK**.

## v2.850 — Option<String>::zip with clone/some-literal arguments

- **Annotated and unannotated forms:** `let r: Option<(String, String)> = a.zip(b);`,
  `let r: Option<(String, String)> = a.clone().zip(b);`, unannotated
  `let r2 = c.clone().zip(d.clone());`,
  `let r3 = a.clone().zip(Some(String::from("zz")));`.
- **Arguments/receivers:** `Option<String>` variables, `var.clone()`/`var.to_owned()`
  (receiver and argument), `Some(String::from(..))`/String literal arguments,
  `None` variable/receiver; `if let Some((x, y)) = r` with content/lengths/`None`
  paths, `r.is_none()`/`is_some()`.
- **Boundaries:** inline `if let Some((x, y)) = a.clone().zip(b)` (via local let
  only), `Option<E>::map` with match over payload enum literals, `for`
  `filter`+`rev`+bounds, unannotated Vec let, tuple target, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount stay
  open.
- **Implementation/frames:** `option_zip_make` (800 -> **863**) has a String
  branch: `b_elem=Ty::Str`/`pname=""` for `option_field_values`/`option_slot_types`,
  `rpayload`/`bpayload` are 2 slots (ptr/len from `rbase+1/+2` or `nb+1/+2`),
  `enc_a`/`enc_b="String"` build marker `@tup(String,String)` (5 slots),
  `bsfx` detection accepts var clones (`opt_ad_src_ok`) and string operands,
  `barg` clone via `bv_name`. `check_let_opt` (3,109 -> **3,217**) and
  `try_let_option` (492 -> **551**) normalize `Chain` clone `zip` to the
  original var receiver, `check_let_unnannotated` has a chain `zip` hook. Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `option_custom_closure_make` 1,237;
  `option_zip_make` 863; `try_let_option` 551; `check_let_opt` 3,217; browser
  `big ok` (Chrome 159, gz **3.67 MB**); guest **1150/1528 MiB** (reserve
  **520**).
- **Regression:** `option_string_zip_rustc_parity`: `run` **255** (8 checks:
  annotated `a.zip(b)` content, `a.clone().zip(b)` annotated,
  `Some(String::from("zz"))` argument, `None` receiver/variable unannotated
  with clone argument, `Option<(String, String)>` with `a.clone().zip(d)`
  lengths, `c.zip(Some(..))` None, clone receiver with `Some("k")` argument)
  — rustc identical (n=0 and n=5) — plus two trap parities (`boom1` panic in
  else branch on none zip, `boom2` division by zero in Some argument; rustc
  true x2, WASM 2x unreachable).
- **Numbers:** 1088 tests (compile_fail **157**, regressions **729**), selfhost
  **9/9** (`whole` **31,425,881 B**, valid; `selfhost_run_smoke` 30,966,094 B),
  fixpoint **c2 == c3 = 31,430,876 B** (c1 31,431,538; 83.4 s), guest
  **1150/1528 MiB** (reserve 520), browser gz 3.67 MB (big ok, Chrome 159),
  J5 454 / 7,382 ms (max module 46,872 B, guest peak 1528 MiB), J1 1155 tests /
  24 suites, dashboard 1099 tests, audit 240/240, dist **31,431,538 B** (SHA
  `f5f36f1f…`), gate `--extended` **GATE OK**.

## v2.849 — Option<Struct>/<Enum> block-body closures, chain unwrap lets and is_some_and/is_none_or

- **Block-body closures:** `o.map(|p| { cnt += 1; P { x: p.x + cnt, y: p.y } })`
  (Some counts, None does not), `let y = p.y + 1; P { x: p.x + y, y }`
  (field shorthand), `o.and_then(|p| { cnt += 1; Some(P { x: p.x + cnt, y: p.y + 2 }) })`,
  `filter(..).map(|p| { let k = 1; P { x: p.x * 2, y: p.y + k } })` (2-field P),
  `Option<String>::map(|s| { let t = format!("{}!", s); t })`, `Option<Q>`
  block with String field (`let nm = format!("{}!", q.name); Q { name: nm, v: q.v + 1 }`),
  `Option<E>` block with enum literal (`oe.map(|_| { let k = 3; E::A(k) })`,
  `oe.and_then(|e| { let k = 2; let _ = e; Some(E::A(k)) })`).
- **Struct/enum lets with chain receivers:** annotated
  `let p: P = mkp(1).filter(|p| p.x > 0).unwrap_or(P { x: 7, y: 8 })`,
  `mkp(2).unwrap()`, `mkp(0).unwrap_or(P { x: 4, y: 5 })`, var chain
  `o.filter(|p| p.x > 2).unwrap_or(P { x: 9, y: 9 })`, clone chain
  `o.clone().filter(..).unwrap_or(P { .. })`/`o.clone().unwrap_or(P { .. })`,
  enum `mke(2).filter(|_| true).unwrap_or(E::B)`, `mke(0).unwrap_or(E::B)`,
  `mke(4).unwrap()`; unannotated via literal default
  `let p = o.unwrap_or(P { x: 7, y: 8 })`,
  `let p = mkp(0).filter(|p| p.x > 2).unwrap_or(P { x: 9, y: 1 })`,
  `let e = mke(0).unwrap_or(E::B)`.
- **`is_some_and`/`is_none_or`:** `o.is_some_and(|p| { cnt += 1; p.x > 2 })`/
  `o.is_none_or(|p| ..)` for `Option<P>` (also `Option<Q>` with String field),
  `Option<E>` with `match e { E::A(v) => v > 2, E::B => false }`, `Option<U>`
  with `matches!(u, U::X)`, `o.clone().is_some_and/is_none_or` on
  `Option<P>`/`Option<E>`/`Option<String>`/`Option<i32>`/`Option<Q>`, call
  chains `mkp(2).is_some_and(|p| p.x == 2)`, `mkp(0).is_none_or(..)`,
  `mkp(2).filter(..).is_some_and(..)`; laziness checked (closure not executed
  on None for is_some_and / on Some for is_none_or, map/and_then on None).
- **Boundaries:** inline `if let Some(q)` directly on var map/filter-map with
  struct literal (pre-existing), `Option<E>::map` with match over payload enum
  literals, `Option<String>::zip`, `for` `filter`+`rev`+bounds, unannotated
  Vec let, tuple target, custom-payload option adapters, `duration_since`
  guards and D4 host imports/lazy mount stay open.
- **Implementation/frames:** new helper `opt_closure_tail_block` (122) with
  `opt_closure_body_prep` splits block closures (`pre` statements go into the
  then branch, `env_restore` via `opt_closure_env_done`, `expr_clone_of` for
  selfhost-safe enum copies); `option_custom_closure_make` (1,211 -> **1,237**)
  uses it for map/and_then and `option_closure_make` for `Option<String>::map`.
  `opt_ad_src_ok` + `opt_chain_term_prep` (244) synthesize var/call-chain
  terminals (`unwrap`/`unwrap_or`/`unwrap_or_else`/`expect`/`unwrap_or_default`,
  incl. `clone()` strip and method-call adapters); `opt_struct_unwrap_vals`/
  `opt_enum_unwrap_vals` delegate; `try_let_opt_lit_default` (198) derives
  unannotated struct/enum lets from the `unwrap_or` literal default.
  `opt_custom_pred_slots` (271) binds struct/enum payloads for
  `is_some_and`/`is_none_or` (block body via `opt_closure_tail_block`,
  `tx_ifelse_void` fill 0/1); `is_option_chain_terminal` now includes
  `is_some_and`/`is_none_or`, `opt_ad_terminal_chain` (216 -> **221**) also
  allows call-root predicate chains without adapter, `opt_ad_eval` handles
  method-call adapters/clone; `opt_pred_slots` 499 -> **538**;
  `closure_tail_ast` helps the filter->map literal check in `check_let_opt`
  (3,090 -> **3,109**). Top unchanged: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247; `check_for_iter` 4,658;
  `option_custom_closure_make` 1,237; `opt_ad_terminal_chain` 221;
  `opt_custom_pred_slots` 271; `opt_closure_tail_block` 122;
  `opt_chain_term_prep` 244; `try_let_opt_lit_default` 198; browser `big ok`
  (Chrome 159, gz **3.66 MB**); guest **1149/1527 MiB** (reserve **521**).
- **Regression:** `option_block_chains_predicates_rustc_parity`: `run`
  **67108863** (26 checks: map/and_then block bodies with counter/field
  shorthand/let/filter->map 2-field P, `Option<String>`/`Option<Q>` block with
  `format!`, `Option<E>` block map/and_then enum literal, call/var/clone chain
  unwrap lets for struct and enum (Some/default/unwrap), unannotated literal
  default lets, `is_some_and`/`is_none_or` on `Option<P>` (counter/laziness)/
  `Option<E>` match/`Option<Q>`/`Option<i32>`/`Option<String>` with and
  without `clone()`, call-chain predicates) — rustc identical (n=0 and n=5)
  — plus two trap parities (`boom1` `unwrap()` on `None` after filter chain,
  `boom2` panic in `is_some_and` closure on `Some`; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1087 tests (compile_fail **157**, regressions **728**), selfhost
  **9/9** (`whole` **31,411,627 B**, valid; `selfhost_run_smoke` 30,951,840 B),
  fixpoint **c2 == c3 = 31,416,622 B** (c1 31,417,284; 85.0 s), guest
  **1149/1527 MiB** (reserve 521), browser gz 3.66 MB (big ok, Chrome 159),
  J5 454 / 8,036 ms (max module 46,872 B, guest peak 1527 MiB), J1 1154 tests /
  24 suites, dashboard 1098 tests, audit 240/240, dist **31,417,284 B** (SHA
  `3d1604ff…`), gate `--extended` **GATE OK**.

## v2.848 — Option<Struct>/<Enum> map/and_then literals + clone() terminal chains

- **`Option<Struct>::map` with struct literal:** `let r: Option<P> = o0.map(|p| P { x: p.y, y: p.x });`
  (field swap), unannotated `let r = o0.map(|p| P { x: p.x + 10, y: p.y + 1 });`,
  `None` receiver -> `is_none()`, `Option<Q>` with String field
  (`Q { name: format!("{}!", q.name), v: q.v + 1 }`),
  `filter(..).map(|p| P { x: p.x + 1, y: 9 })` keeps both fields (2-field P).
- **`Option<Struct>::and_then` with `Some(StructLit)`:**
  `o0.and_then(|p| Some(P { x: p.x + 3, y: p.x * 2 }))`, `None` receiver ->
  `None`, `Option<P>` field arithmetic.
- **`Option<Enum>` literal results:** `o.map(|_| E::B)` (unit variant),
  `o.map(|_| E::A(9))` (payload variant),
  `o.and_then(|_| Some(E::A(7)))`, `o.and_then(|_| Some(E::B))`; `None`
  receiver for `map`/`and_then` -> `None`.
- **`clone()` terminal chains:** `ob1.clone().is_some()`/`.is_none()`,
  `oi1.clone().unwrap_or(-1)` (`Some(4)` -> `4`, `None` -> `-1`),
  `Option<String>` (`os1.clone().is_some()` with original use), `Option<E>`
  unit/payload variants (`oe1.clone().is_some()`, `oe2.clone().is_none()`).
- **Boundaries:** `o.map(|p| { cnt += 1; P { .. } })` (block body with struct
  literal), `let p: P = mk(...).filter(..).unwrap_or(P { .. })` (struct let
  with call-chain receiver), `o.clone().is_some_and`/`is_none_or`,
  `Option<E>::map` with match over payload enum literals
  (`match e { E::A(v) => E::A(v + 1), .. }`), `Option<String>::zip`, `for`
  `filter`+`rev`+bounds, unannotated Vec let, tuple target, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount
  stay open.
- **Implementation/frames:** new helper `opt_custom_lit_some_res` (156)
  builds `Option<__opt_name>` from `vals` (`composite_values` for structs,
  `enum_return_values` for enums): `ensure_opt_named(name)` gives the slot
  list [tag + payload], `pre` pending goes into the then branch, tag 1 +
  payload assignments run only when `rbase` tag==1, else `zero_texpr` for
  all slots (`tx_ifelse_void`). `option_custom_closure_make` (1,089 ->
  **1,211**) recognizes `Expr::StructLit`/`Expr::EnumLit` in `and_then`
  (`Some(arg)`) and in the `map` body, evaluates the fields/enum values with
  the bound closure param and delegates to the helper. `check_let_opt`
  (2,945 -> **3,090**) handles var `filter->map` with struct/enum literal
  body separately: `option_filter_then_map`, compare result enum with
  `__opt_<opt_name>` and copy all `info.slots` into the target.
  `opt_ad_terminal_chain` (135 -> **216**) recognizes
  `var.clone()`/`var.to_owned()` as terminal source for option variables and
  synthesizes the terminal `MethodCall` on the original variable. Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `check_let_opt` 3,090;
  `option_custom_closure_make` 1,211; `opt_custom_lit_some_res` 156;
  `opt_ad_terminal_chain` 216; browser `big ok` (Chrome 159, gz **3.66 MB**);
  guest **1146/1523 MiB** (reserve **525**).
- **Regression:** `option_literal_adapters_rustc_parity`: `run` **2097151**
  (21 checks: `Option<P>` map struct literal field swap/unannotated/`None`,
  `and_then` `Some(P{..})`/`None`/field arithmetic, `Option<Q>` String-field
  map with `format!`, `filter->map` struct literal keeps both fields,
  filter-false, `Option<E>` unit/payload map and `and_then` Some-enums, None
  receiver, `clone().is_some()/is_none()` on `Option<P>`/`Option<String>`/
  `Option<E>`, `clone().unwrap_or` on `Option<i32>` Some/None) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1` `unwrap()` on
  `None` after map struct literal, `boom2` `unwrap()` on `None` after
  and_then Some-struct-literal; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1086 tests (compile_fail **157**, regressions **727**), selfhost
  **9/9** (`whole` **31,294,805 B**, valid; `selfhost_run_smoke` 30,835,018 B),
  fixpoint **c2 == c3 = 31,299,800 B** (c1 31,300,462; 83.1 s), guest
  **1146/1523 MiB** (reserve 525), browser gz 3.66 MB (big ok, Chrome 159),
  J5 454 / 7,893 ms (max module 46,872 B), J1 1153 tests / 24 suites,
  dashboard 1097 tests, audit 240/240, dist **31,300,462 B** (SHA
  `b11d6380…`), gate `--extended` **GATE OK**.

## v2.847 — Option-returning call adapters: map/filter/unwrap/comparison

- **Map/filter on call receivers:** `let r: Option<i32> = mk(n + 1).map(|p| p.x * 2);`,
  `let r: Option<P> = mk(n + 1).filter(|p| p.x > 2);`, unannotated
  `let r = mk(...).map(...)`/`let r = mk(...).filter(...)`,
  `let r: Option<i32> = mk(...).filter(..).map(..)`, `let r = mk(...).filter(..).map(..)`,
  `Option<P>` map with String result (`format!("v{}", p.x)`), `Option<Q>`
  String-field filter+map (`q.name.len() as i32 + q.v`), `Option<E>`
  enum-match map.
- **Terminal chains:** `mk(...).map(..).unwrap()`, `.expect("ok")`,
  `.unwrap_or(-1)` (Some value and None default), `.unwrap_or_else(|| -5)`
  (lazy default), `.is_some()`/`.is_none()`,
  `mk(...).filter(..).map(..).unwrap_or(-9)`, `filter(..).is_some()`;
  `Option<P>` filter chain with `.is_none()`.
- **`if let Some`:** `if let Some(v) = mk(...).map(..) { .. }`,
  `if let Some(p) = mk(...).filter(..) { .. } else { .. }`,
  `if let Some(v) = mk(...).filter(..).map(..) { .. }` with then/else binding
  (struct fields/String/enum/scalar).
- **Comparisons:** `mk(...).map(..) == Some(4)`,
  `Some(6) == mk(...).filter(..).map(..)`, `mk(...).map(..) == None`,
  `mk(...).filter(..).map(..) == None` (adapter on left or right).
- **Laziness:** on `None` result neither map nor filter closure runs (counter
  0); on `Some` the map closure runs exactly once; on filter-false the
  predicate runs once and map not at all;
  `mk(...).filter(...).map(...).unwrap_or(-1)` calls closures only on Some.
- **Boundaries:** `let p: P = mk(...).filter(..).unwrap_or(P { .. })` (struct
  let with chain receiver) stays open; `and_then` with if body on custom
  option stays rejected; `o.clone().is_some()` chains, `Option<P>`
  map/and_then with struct literal, `Option<String>::zip`, `for`
  `filter`+`rev`+bounds, unannotated Vec let, tuple target, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount
  stay open.
- **Implementation/frames:** `opt_ad_eval` (412) evaluates a call-rooted
  adapter chain: a call to a function returning `Option<Named>` is
  materialized via `infer` + `CallStore` into temp slots and registered as a
  synthetic env variable (`\u{1}opta<base>`); each adapter
  (`filter`/`or`/`and`/`xor` via `option_or_and_xor_make`,
  `map`/`and_then`/`or_else` via `option_closure_make`) runs on that variable
  with isolated pending (`src_stmts` before the adapter If, `adapter_stmts`
  after) and yields the next temp variable; `opt_ad_cleanup` unbinds all
  synthetic names in reverse order. `opt_ad_terminal_chain` (135) is called
  from `checked_duration_since_chain` (722 -> **726**) and synthesizes a
  `MethodCall` on the result temp variable for terminal methods — this keeps
  `FnCx::infer_chain` at exactly **14,114** locals (frame limit held).
  `check_let_opt` (2,858 -> **2,945**) copies the evaluated slots into the
  annotated target block, `try_let_option` (425 -> **492**) adopts
  unannotated results, `iflet_opt_adapter` (228, in `check_stmt` 888 -> **896**)
  binds `Some(v)` to the payload slots and builds `If` with then/else — the
  materialization statements are returned as prefix before the `If` (no
  leaking into the then branch). `infer_binary` (3,194 -> **3,462**)
  materializes adapter operands on `==`/`!=` into temp variables and
  evaluates the comparison on the variables; `check_let_unnannotated`
  2,660 -> **2,666**. Top unchanged: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247; `check_for_iter` 4,658; `check_let_opt` 2,945;
  `try_let_option` 492; `opt_ad_eval` 412; `iflet_opt_adapter` 228; browser
  `big ok` (Chrome 159, gz **3.65 MB**); guest **1144/1520 MiB** (reserve
  **528**).
- **Regression:** `option_call_adapter_rustc_parity`: `run` **8388607** (23
  checks: annotated map let, filter let with if-let, filter-false+map,
  inline unwrap_or Some/None, filter->map inline, unwrap/expect,
  unwrap_or_else Some/None, if-let Some, unannotated map let, comparison ==
  Some left, comparison Some == filter->map right, is_none/is_some, map
  laziness counter None/Some, filter laziness counter None/false, Q
  String-field filter+map, E enum map Some/None, if-let else branch, if-let
  hit, String map result, n-dependent map) — rustc identical (n=0 and n=5) —
  plus two trap parities (`boom1` `.unwrap()` on `mkp(0).map(..)` -> None
  trap, `boom2` panic in the map closure of `mkp(2).map(|p| { panic!(..); p.x })`;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1085 tests (compile_fail **157**, regressions **726**), selfhost
  **9/9** (`whole` **31,231,735 B**, valid; `selfhost_run_smoke` 30,771,948 B),
  fixpoint **c2 == c3 = 31,236,730 B** (c1 31,237,392; 77.4 s), guest
  **1144/1520 MiB** (reserve 528), browser gz 3.65 MB (big ok, Chrome 159),
  J5 454 / 7,773 ms (max module 46,872 B), J1 1152 tests / 24 suites,
  dashboard 1096 tests, audit 240/240, dist **31,237,392 B** (SHA
  `f79afe6e…`), gate `--extended` **GATE OK**.

## v2.846 — Option<T>::clone and Option<Struct>/<Enum>::zip

- **`Option<T>::clone`:** `let r: Option<P> = o.clone();` (annotated) and
  `let r = o.clone();` (unannotated) for structs, `Option<Q>` with String
  field (original stays usable after the clone; `Q` is non-Copy),
  `Option<String>` (annotated/unannotated), `Option<E>` (payload enum) and
  `Option<i32>`; `None` options clone to `is_none()`; inline as function
  argument `f(o.clone())` (incl. `Option<P>` parameter).
- **`Option<P>/Option<E>::zip`:** `let r: Option<(P, P)> = a.zip(b);` with
  two option variables (`if let Some((p, q)) = r` sums fields), with
  `Some(P { x: 9, y: 3 })` literal, `None` variable (`is_none()`), `None`
  receiver (`an.zip(b)` -> `None`), unannotated `let r = a.zip(b);`,
  `Option<Q>` with String fields (lengths/values of both Q), `Option<E>` with
  enum payloads (match on both elements) and `Option<i32>` regression;
  `qa.zip(qn)` with `None` variable too.
- **Boundaries:** `o.clone().is_some()` (clone directly in a variable
  chain), `o.clone()` in chain `map` receivers, `mk(...).map(|p| ...)`
  adapters directly on an option-returning call (next wave), `Option<P>`
  `map`/`and_then` with struct literal, `if let Some((x, y)) = a.zip(b)`
  inline (only via local let), `Option<String>::zip`,
  `split_once.map.filter` on scalar, `unwrap()` on `Option<(&str,&str)>`
  with tuple let, `for` `filter`+`rev`+bounds, unannotated Vec let, tuple
  target, custom-payload option adapters, `duration_since` guards and D4
  host imports/lazy mount stay open.
- **Implementation/frames:** `check_let_opt` (2,776 -> **2,858**) treats
  `MethodCall { method: clone/to_owned, args: [] }` like the existing
  `Chain` clone and delegates to the receiver (variable copy with type
  check). `try_let_option` (364 -> **425**) allocates new slots for
  unannotated `let r = o.clone();` on a `__opt_*` variable and copies them
  via `FieldGet`/`Assign`; `infer_call` (9,433 -> **9,451**) recognizes
  `var.clone()` as variable source in the `ArgKind::Opt` non-literal branch
  (`opt_arg_from_var`). `option_zip_make` (422 -> **800**) has a custom
  branch: determines the b type suffix from option variable,
  `Some(StructLit)`/`Some(EnumLit)` or `Some(option variable)`, loads
  `bvals` via `option_field_values(arg, Ty::I32, &bsfx)`, checks `b_slots`
  via `option_slot_types`, builds marker `@tup(enum:<a>,enum:<b>)` (scalars
  stay `@tup(i32,i32)`), allocates temp slots for b option and result
  option, copies `bvals` into b slots and creates the result slots via
  `tx_ifelse_void` (tag 1, receiver payload, b payload) or `zero_texpr` in
  the else branch; `ensure_opt_named(&marker)` synthesizes `__opt_@tup(...)`.
  Top unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `check_let_opt` 2,858; `try_let_option` 425;
  `infer_call` 9,451; `option_zip_make` 800; browser `big ok` (Chrome 159,
  gz **3.64 MB**); guest **1141/1515 MiB** (reserve **533**).
- **Regression:** `opt_clone_zip_rustc_parity`: `run` **2047** (11 checks:
  `Option<P>` clone annotated/unannotated/call argument, `Option<String>`
  clone annotated/unannotated with original use, `Option<Q>` non-Copy clone
  with original use, `Option<E>` clone, `Option<i32>` clone, `None` clone)
  and `run2` **1023** (10 checks: `Option<P>` zip variables/literal/`None`
  variable/`None` receiver, `Option<Q>` String-field zip, `Option<E>` zip,
  unannotated zip let, `Option<i32>` zip) — rustc identical (n=0 and n=5) —
  plus two trap parities (`boom1` `unwrap()` on cloned `None`, `boom2` panic
  in `fzip_boom` on `Some(P{x:2})` zip pair; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1084 tests (compile_fail **157**, regressions **725**), selfhost
  **9/9** (`whole` **31,063,141 B**, valid; `selfhost_run_smoke` 30,603,354 B),
  fixpoint **c2 == c3 = 31,068,136 B** (c1 31,068,798; 85.9 s), guest
  **1141/1515 MiB** (reserve 533), browser gz 3.64 MB (big ok, Chrome 159),
  J5 454 / 8,656 ms (max module 46,872 B), J1 1151 tests / 24 suites,
  dashboard 1095 tests, audit 240/240, dist **31,068,798 B** (SHA
  `cbb472c4…`), gate `--extended` **GATE OK**.

## v2.845 — Option<Struct> parameters: free functions, methods, mut params, call arguments

- **`Option<Struct>` parameters:** `fn fp0(o: Option<P>) -> i32` with
  `if let Some(p) = o { p.x } else { -1 }`, fields `p.x*10+p.y`,
  `match o { Some(p) => .., None => .. }`, adapters inside the body
  (`o.is_some()`, `o.map(|p| p.x+p.y).unwrap_or(-5)`), struct with String
  field `Option<Q>` (`q.name.len() as i32 + q.v`), `or_else(|| Some(Q {..}))`
  in the parameter body, multiple option parameters
  `fp_two(a: Option<P>, b: Option<P>)`, `mut o: Option<P>` with `or_else`,
  pass-through return `fn passp(o: Option<P>) -> Option<P> { o }`, method
  parameter `s.take(o: Option<P>)` with `&self` field.
- **Call arguments:** `Some(P { x: 4, y: 3 })`, `None`, option variable
  `f(op)`/`f(on)`, struct field `f(h.o)`/`f(h2.o)`, call `f(mkp(5))`, nested
  call `fp0(passp(op))`; variable arguments now work for `Option<Enum>`
  (`f(oe1)`/`f(oe2)`) as well — previously `'o' hat anderen option-typ` was
  reported.
- **`Option<Enum>`/`Option<U>` parameters:** `fn fe0(o: Option<E>) -> i32`
  (if-let + match `E::A(v)`/`E::B`), `fn fu0(o: Option<U>) -> i32` (unit
  enum `U::X`/`U::Y`), variable arguments and `None`.
- **Boundaries:** `o.clone()` on `Option<P>` (method `clone` on `__opt_P`),
  `mk(...).map(|p| ...)` directly on an option-returning call, `Option<P>`
  returns with `map` struct literal, `Option<P>::zip`, `Option<Struct>` with
  `and_then`/`map` struct literal, `split_once.map.filter` on scalar,
  `unwrap()` on `Option<(&str,&str)>` with tuple let, `for`
  `filter`+`rev`+bounds, unannotated Vec let, tuple target,
  `step_by`+`skip`/`take`, custom-payload option adapters, `duration_since`
  guards and D4 host imports/lazy mount stay open.
- **Implementation/frames:** the signature builder (`check` loop) recognizes
  named options as structs too (`name_pos_in(&enum_names_all)` else
  `struct_pos_in(&structs_out)` + `struct_slots_at`); parameter slots are
  `[I32] + struct_slots` (incl. String slots for String fields).
  `arg_kind_slots` grew 73 -> **116** (struct branch `1 + struct_slots`),
  `sig_arg_width` 38 -> **41** (`1 + self.structs[si].slots.len()`). In the
  call-argument path `ArgKind::Opt` uses `ensure_opt_named(optname)` for the
  expected slot list and this is exactly `enum_slots_idx(pe)` — previously an
  extra tag was prepended (only correct for the earlier inner-enum lookup and
  wrong for variable arguments of `Option<E>`/`Option<P>`). `check_fn` (763),
  `opt_param_parts` and `opt_arg_from_var` (80) stayed unchanged. Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `check_let_opt` 2,776;
  `option_custom_closure_make` 1,089; `option_custom_and_or_xor_make` 349;
  `check_inner` 6,031 -> 6,050; browser `big ok` (Chrome 159, gz **3.64 MB**);
  guest **1139/1513 MiB** (reserve **535**).
- **Regression:** `opt_struct_param_rustc_parity`: `run` **524287** (19
  checks: `fp0`/`fp1`/`fp_match`/`fp_adapt` with `Some(P{..})` and `None`,
  option variable `op`/`on` as argument, `fp_two` all combinations,
  `mkp(5)`/`mkp(0)` call arguments, struct field `h.o`/`h2.o`, method
  `s.take`, mut parameter `mutp(None)`/`mutp(Some)`, `Option<Q>` String field
  `fq0`, `fq_oe` with `or_else`, `Option<E>` `fe0` incl. variable
  `oe1`/`oe2`, `Option<U>` `fu0`, `passp` pass-through incl.
  `fp0(passp(op))`/`fp0(passp(None))`) — rustc identical (n=0 and n=5) —
  plus two trap parities (`boom1` panic in `fboom(None)` with `Option<P>`
  param, `boom2` panic in the `map` closure of an `Option<P>` parameter;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1083 tests (compile_fail **157**, regressions **724**), selfhost
  **9/9** (`whole` **31,018,343 B**, valid; `selfhost_run_smoke` 30,558,556 B),
  fixpoint **c2 == c3 = 31,023,338 B** (c1 31,024,000; 110.3 s), guest
  **1139/1513 MiB** (reserve 535), browser gz 3.64 MB (big ok, Chrome 159),
  J5 454 / 10,594 ms (max module 46,872 B), J1 1150 tests / 24 suites,
  dashboard 1094 tests, audit 240/240, dist **31,024,000 B** (SHA
  `87861a1f…`), gate `--extended` **GATE OK**.

## v2.844 — Option<Struct>/Option<Enum> logical adapters: or, or_else, and, xor

- **`or_else`:** `o.or_else(|| Some(P { x: 4 }))` yields the default on
  `None`, `|| None` yields `None`, `|| d` (option variable) yields its slots,
  block closures with capture/if (`|| { c3 += 1; if c3 > 0 { Some(P { x: 11 }) } else { None } }`)
  and counters; on a `Some` receiver the closure is lazy: a panic closure
  stays unreached and counters stay 0; on `None` a panic closure traps
  (rustc panic parity). Unannotated `let r = o.or_else(...)` works too.
- **`or`:** `o.or(d)` (option variable), `o.or(Some(P { x: 5 }))` (literal
  argument), `o.or(mkopt())` (call argument) — a `Some` receiver wins over
  the default argument, `None` takes the argument (evaluated eagerly);
  equally for `Option<E>`/`Option<ES>`.
- **`and`:** `a.and(b)` yields `b` if `a` is Some, else `None`
  (`a1.and(b1)` -> `Some(6)`, `a1.and(None)`/`None.and(a1)` -> `None`); for
  struct and enum.
- **`xor`:** exactly one `Some` yields its payload (`Some(2).xor(None)` and
  `None.xor(Some(2))` -> `Some(2)`), `Some.xor(Some)` and `None.xor(None)`
  yield `None`; for struct and enum.
- **Boundaries:** inline chaining `de.and(oe).is_none()` on enum options or
  `o.or_else(...)` in `if let` needs a local intermediate;
  `Option<Struct>`/`Option<Enum>` as parameter/return,
  `split_once.map.filter` on the scalar result, `unwrap()` on
  `Option<(&str, &str)>` with tuple let, `for` `filter`+`rev`+bounds,
  unannotated Vec let, tuple target, `step_by`+`skip`/`take`, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount
  stay open.
- **Implementation/frames:** new helper `option_custom_and_or_xor_make`
  (349) called from `option_and_or_make` (408 -> **415**) and
  `option_xor_make` (472 -> **473**) for non-scalar suffixes: pulls the
  argument via `option_field_values(arg, Ty::I32, sfx)` (tags + payload
  slots incl. `Some(P{..})`/`None`/variable/call), allocates temp slots for
  argument and result (slot types from `enum_slots_idx`), pushes `bpre` +
  argument assignments eagerly and builds slot copies via `tx_ifelse_void`
  (or: recv/arg; and: arg/zeros; xor: nested Ifs over both tags). `or_else`
  lives in `option_custom_closure_make` (902 -> **1,089**): validates a
  zero-parameter closure, fetches `__opt_<sfx>` slots and target temp slots,
  isolates pending with `saved_outer`, evaluates the body via
  `option_field_values(body, Ty::I32, sfx)` (OptionLit/variable/block/if
  incl. String fields/payloads), places default pending only in the else
  branch and copies receiver slots in the then branch — keeping the closure
  unexecuted on `Some`. `check_let_opt` (2,776) and `try_let_option`
  (unannotated lets) reuse the existing slot copy. Top unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `for_map_stage_prep` 346; `split_once_map_temp`
  598; browser `big ok` (Chrome 159, gz **3.64 MB**); guest
  **1139/1513 MiB** (reserve **535**).
- **Regression:** `opt_struct_logic_rustc_parity`: `run` **134217727** (27
  checks: `Option<P>` or_else Some-lazy/None/literal/None-closure/capture+
  counter/option-variable/block+if, or variable/literal/call/Some-wins, and
  all combinations, xor all combinations, `Option<E>` or_else/or/and/xor,
  `Option<U>` unit-enum or_else, `Option<Q>` with String field or_else,
  `Option<ES>` String-payload or_else/or, unannotated let forms, inline
  `or_else().is_some()`, block closure with counter) — rustc identical (n=0
  and n=5) — plus two trap parities (`boom1` panic in or_else closure on
  `None`, `boom2` `xor(Some,Some)` -> `None` with `.unwrap()` trap; rustc
  true x2, WASM 2x unreachable).
- **Numbers:** 1082 tests (compile_fail **157**, regressions **723**), selfhost
  **9/9** (`whole` **31,015,423 B**, valid; `selfhost_run_smoke` 30,555,636 B),
  fixpoint **c2 == c3 = 31,020,418 B** (c1 31,021,080; 107.6 s), guest
  **1139/1513 MiB** (reserve 535), browser gz 3.64 MB (big ok, Chrome 159),
  J5 454 / 10,540 ms (max module 46,872 B), J1 1149 tests / 24 suites,
  dashboard 1093 tests, audit 240/240, dist **31,021,080 B** (SHA
  `3e4b7471…`), gate `--extended` **GATE OK**.

## v2.843 — split_once/rsplit_once with map/filter chains

- **`map`:** `let r: Option<i32> = s.split_once('=').map(|(k, v)| (k.len() + v.len()) as i32);`
  (`Some(2)`), unannotated `let r = ...` (`r.unwrap() == 11`), `Option<String>`
  annotated and unannotated (`format!("{}-{}", k, v)` -> `Some("a-b")`,
  `format!("{}{}", v, k)` -> `Some("ba")`), wildcard closures `|(k, _)|`,
  `|(_, v)|`, `|_|`, bool/i64 results (`k.len() < v.len()` -> `Some(false)`,
  `as i64` -> `Some(2)`), field receiver `bs.s.split_once('=')`, `rsplit_once`.
  String `format!` bodies become 3-slot String options.
- **Inline map terminals:** `.unwrap()`, `.expect("ok")`, `.unwrap_or(-7)` on
  missing separator (`-7`), `.expect` on `None` traps; comparison
  `== Some(1)`/`== None`, `.is_some()`/`.is_none()`,
  `if let Some(x) = s.split_once('=').map(...)`.
- **`filter`:** `let r: Option<(&str, &str)> = s.split_once('=').filter(|(k, v)| k.len() == 1);`
  annotated/unannotated, then `if let Some((k, v)) = r` with content check
  (`k == "a" && v == "b"`); inline `.filter(..).is_some()`/`.is_none()`;
  missing separator (`"abc"`) -> `None`; empty filter result zeroes tag and
  payload slots.
- **`filter` -> `map`:** `let rfm: Option<i32> = s.split_once('=').filter(|(k, v)| k.len() == 1).map(|(k, v)| (k.len() + v.len()) as i32);`
  (`Some(2)`), inline `.filter(..).map(..).unwrap()` (`11`),
  `rsplit_once('=').filter(..).map(..)` (`31`).
- **Laziness:** on missing separator neither map nor filter closure runs
  (`cnt == 0`, panic in map closure unreached, `unwrap_or` default applies);
  on filter-false the predicate runs once (`cnt == 1`/10) and map not at all
  (`cnt == 10`, not 11); filter chain with `None` receiver does not trap.
- **Boundaries:** `Option<Struct>`/`Option<Enum>` as parameter/return,
  `split_once(...).map(...).filter(...)` on the scalar result, `unwrap()` on
  `Option<(&str, &str)>` with tuple destructuring in `let`, `for` with
  `filter`+`rev`+bounds, unannotated Vec let, tuple target,
  `step_by`+`skip`/`take`, custom-payload option adapters, `duration_since`
  guards and D4 host imports/lazy mount stay open.
- **Implementation/frames:** `split_once_closure_parts` (102) validates
  `|(k, v)|` or `|_|` and binds `k`/`v` as `CompositeId::Str` at
  `base+1`/`base+3` (or `_`). `split_once_filter_emit` (323) materializes the
  base `split_once` into 5 slots, evaluates the predicate only in the
  `tag==1` branch (`saved_outer` pending isolation,
  `tx_ifelse_void(tag==1, bpre+NestedIf(pred, keep, drop), zeros)`) and
  writes into 5 destination slots. `split_once_map_temp` (598) recognizes
  `map` on `split_once`/`rsplit_once` or on a filter chain, materializes the
  receiver option into 5 slots (`split_once_opt_emit`/`split_once_filter_emit`),
  binds `k`/`v`, evaluates the body (String via `is_str_operand`/`str_slots`,
  else `infer` scalar/bool) in the then branch and builds a 2-slot scalar or
  3-slot String option; pending is isolated around `saved_outer`.
  `opt_method_temp` (1,774 -> **1,779**) dispatches `split_once.map` for
  `.unwrap`/`.expect`/`.unwrap_or`/comparisons; `split_once_opt_chain`
  (352 -> **472**) answers `.filter(..).is_some()`/`.is_none()`;
  `check_let_opt` (2,618 -> **2,776**) copies annotated map results (String
  with 3 slots + pad) or materializes filter tuples directly into the
  target slots; `try_let_split_once_map_opt` (309) creates unannotated
  `Option<scalar>`/`Option<String>`/tuple-filter locals
  (`check_let_unnannotated` 2,654 -> 2,660). Top unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `for_map_stage_prep` 346; browser `big ok`
  (Chrome 159, gz **3.63 MB**); guest **1138/1512 MiB** (reserve **536**).
- **Regression:** `split_once_map_filter_rustc_parity`: `run` **1073741823**
  (30 checks: annotated/unannotated map let scalar/String, inline
  unwrap/expect/unwrap_or/comparison/is_some/is_none, wildcard closures,
  bool/i64, map laziness None/Some, filter annotated/unannotated/if-let/
  inline is_some/is_none, filter laziness None/false with counters,
  filter->map annotated/inline, filter+map laziness None/false, rsplit_once
  filter+map, field receiver, filter without separator, map+expect) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1` panic in map
  closure with existing separator, `boom2` panic in filter closure with
  existing separator; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1081 tests (compile_fail **157**, regressions **722**), selfhost
  **9/9** (`whole` **30,976,020 B**, valid; `selfhost_run_smoke` 30,516,233 B),
  fixpoint **c2 == c3 = 30,981,015 B** (c1 30,981,677; 133.0 s), guest
  **1138/1512 MiB** (reserve 536), browser gz 3.63 MB (big ok, Chrome 159),
  J5 454 / 10,579 ms (max module 46,872 B), J1 1148 tests / 24 suites,
  dashboard 1092 tests, audit 240/240, dist **30,981,677 B** (SHA
  `8d8e6a5d…`), gate `--extended` **GATE OK**.

## v2.842 — For pipeline map/filter over Vec<Named> (struct/enum elements)

- **`map` on named elements:** `for x in v.iter().map(|p| p.x * 10 + p.y) { .. }`
  (`154`), struct with String field (`|p| p.name.len() as i32 * 10 + p.v`,
  `2235`), enum vec with `match e { E::A(v) => *v, E::B => 0 }` (`205`),
  field vec `b.ps.iter().map(|p| p.x + 1)` (`35`), `map->map`
  (`map(|p| p.x * 2).map(|x| x + 1)` -> `57`).
- **`filter` on named elements:** `for p in v.iter().filter(|p| p.x > 2) { r = r * 100 + p.x; }`
  (`305`) — `filter` keeps the named element, the loop body can read
  fields; enum filter with `match e { E::A(v) => *v > 3, E::B => false }`
  and body `match` (`5`), field-vec filter (`7` with `p.x + p.y`).
- **Combinations:** `filter->map` (`70`), `map->filter` (`70`), enum
  `filter->map` (`25`), `filter`+`take(2)` (`35`),
  `filter->map->take(2)` (`70`), `filter->enumerate()` with `(i, p)` body
  (`315`), `filter->enumerate()->take(2)` (`315`),
  `map->enumerate()->skip(1)` (`1832`), `filter.rev()` (`42`),
  `skip(1).map(..).take(2)` (`2131`), `take(3).filter(..)` (`13`);
  `n`-capture in `map` (`n + 1`).
- **Laziness:** `map(|p| { cnt += 1; p.x * 10 }).take(2)` calls the closure
  only twice (`cnt == 2`) and yields `1020`.
- **Boundaries:** `filter` with `rev` plus `take`/`skip`/`enumerate`/
  `step_by` stays rejected; `Option<Struct>`/`Option<Enum>` as
  parameter/return, `split_once().map/filter`, unannotated Vec let, tuple
  target, `for` `map`/`filter` with `step_by`+`skip`/`take`, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount
  stay open.
- **Implementation/frames:** `for_map_stage_prep` (303 -> **346**) loads
  `VecElem::Named(id)` into temp slots (`named_elem_slots`/`named_offs_ok`,
  `LoadAt` with stride and offsets) and tracks
  `cur_named`/`cur_named_base`/`cur_named_id`/`cur_named_slots`; the closure
  param is bound multi with `env_define_multi(..., composite_of_named_id(id))`
  (struct/enum), `infer_value_closure`/`infer_bool_closure_pred` run with
  that env. The `map` branch sets `cur_named = false` and binds the scalar
  slot, the `filter` branch keeps the named state; at the end `bname` is
  bound multi (named) or single/String. Top unchanged: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; browser `big ok` (Chrome 159, gz **3.62 MB**);
  guest **1134/1505 MiB** (reserve **543**).
- **Regression:** `for_iter_named_pipeline_rustc_parity`: `run` **2097151**
  (21 checks: map/filter/filter->map/map->filter on `Vec<P>`, String-field
  struct, enum vec map+filter+filter->map, field-vec map/filter,
  filter+take, filter+enumerate, filter->map->take, filter+enumerate+take,
  map+enumerate+skip, filter+rev, skip+map+take, take+filter, map->map,
  map counter laziness, n capture) — rustc identical (n=0 and n=5) — plus
  two trap parities (`boom1` panic in map closure on named at x==5,
  `boom2` panic in filter closure on named at x==3 with take(2); rustc true
  x2, WASM 2x unreachable).
- **Numbers:** 1080 tests (compile_fail **157**, regressions **721**), selfhost
  **9/9** (`whole` **30,822,045 B**, valid; `selfhost_run_smoke` 30,362,258 B),
  fixpoint **c2 == c3 = 30,827,040 B** (c1 30,827,702; 117.9 s), guest
  **1134/1505 MiB** (reserve 543), browser gz 3.62 MB (big ok, Chrome 159),
  J5 454 / 11,268 ms (max module 46,872 B), J1 1147 tests / 24 suites,
  dashboard 1091 tests, audit 240/240, dist **30,827,702 B** (SHA
  `7aab56dc…`), gate `--extended` **GATE OK**.

## v2.841 — Option<Struct>/Option<Enum> rest: unwrap_or_else, Option<Enum>::unwrap_or/unwrap_or_default, and_then with if/match/block

- **`Option<Struct>::unwrap_or_else`:** zero-parameter closure (`|| ..`) is
  evaluated only on `None`: expression (`o.unwrap_or_else(|| P { x: 9, y: 3 })`),
  struct variable (`|| d`), helper call (`|| mkp(5, 6)`), block with locals,
  side effects and panic (`|| { cnt += 1; P { x: n + 2, y: 1 } }` — `cnt`
  increments once on `None`, zero on `Some`); a panic closure on `Some`
  stays unreached (lazy), on `None` it traps (rustc panic parity). String
  fields work in default and Some payload.
- **`Option<Enum>::unwrap_or`/`unwrap_or_default`/`unwrap_or_else`:**
  `unwrap_or(E::A(7))` (payload literal), `unwrap_or(d)` (enum variable),
  `Some` beats default; enums with String payload (`ES::S(..)`/`ES::N`)
  included. `unwrap_or_default()` uses `#[derive(Default)]` + `#[default]`
  variant (unit enum and payload enum; `Some` keeps its value); without
  `#[default]` the German diagnostic `enum 'K' hat kein #[default]-attribut`
  is emitted. `unwrap_or_else(|| E::A(6))`/`|| d`/block is lazy: panic on
  `Some` unreached, counter on `None` exactly once.
- **`and_then` with `if`/`match`/block body:** beyond `Some(expr)`/`None`,
  bodies `if cond { Some(..) } else { None }` (also `Option<String>` with
  `format!`), `match` bodies (enum param
  `match k { K::A(v) => Some(v * 2), K::B => None }`, int field
  `match p.x { 5 => Some(10), _ => None }`, Some/None arms) and block bodies
  with locals (`{ let y: i32 = p.x + 1; Some(y) }`) are supported. On a
  `None` receiver neither body nor side effects/panic run (counter 0); on
  `Some` body/side effects run exactly once (panic in body traps with rustc
  parity).
- **Boundaries:** `Option<Struct>`/`Option<Enum>` as parameter/return stay
  rejected; `split_once().map/filter`, `for` with `filter`+`rev`+bounds,
  unannotated Vec let, tuple target, `for` `map`/`filter` on Vec<Named>,
  custom-payload option adapters, `duration_since` guards and D4 host
  imports/lazy mount stay open.
- **Implementation/frames:** `opt_closure_body_prep` (200) separates block
  pre-statements (via `check_stmt` + `take_pending_from`) from the tail
  expression and records `env_mark`/`pending_mark`.
  `opt_unwrap_else_struct_vals` (217) and `opt_unwrap_else_enum_vals` (217)
  build the default lazily: `composite_values`/`enum_return_values` in the
  else branch, temp slots + `tx_ifelse_void(tag==1, payload, pre+defaults)`,
  then FieldGets as `out` — default pending runs only on `None`.
  `opt_enum_unwrap_vals` grew 132 -> **300** (`unwrap_or` via
  `enum_return_values`, `unwrap_or_default` via `default_variant` +
  `zero_texpr`, `unwrap_or_else` delegated to the enum helper; missing
  `#[default]` gives a clear German message), `opt_struct_unwrap_vals`
  207 -> **265** (`unwrap_or_else` closure validation + delegation).
  `opt_and_then_cond_body` (270) binds the closure param to the payload
  (`Struct`/`Enum` via `CompositeId`/`enum_hint`), calls `option_if_assign`
  for the `if`/`match`/block tail into the target slots
  (`Option<String>`/`Option<scalar>`), collects pending into the then
  branch and fills the else slots with `zero_texpr`, all in an outer
  `tx_ifelse_void(tag==1, ...)`; `check_let_opt` 2,602 -> **2,618**. Top
  unchanged: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall`
  **13,045**, `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt`
  4,247; `check_for_iter` 4,658; `option_filter_then_map` 78,
  `option_custom_closure_make` 902, `option_scalar_parts` 1,050,
  `opt_method_temp` 1,774, `infer_opt_map_terminal` 234,
  `check_let_tyname` 2,047. Browser `big ok` (Chrome 159, gz **3.62 MB**);
  guest **1134/1505 MiB** (reserve **543**).
- **Regression:** `opt_struct_adapters3_rustc_parity`: `run` **511** (9
  checks: `Option<P>` unwrap_or_else Some/None with struct literal, default
  variable, helper call, block with counter and `n` capture, lazy
  counter/panic on `Some`, `Option<Q>` with String field None/Some), `run2`
  **8191** (13 checks: `Option<E>` unwrap_or literal/variable/Some,
  unwrap_or_else block+counter/lazy panic/expression/variable,
  unwrap_or_default None/Some, `Option<ES>` String-payload enum None/Some,
  `Option<U>` unit-enum unwrap_or_default), `run3` **32767** (15 checks:
  `and_then` if true/false/None receiver, match on int field hit/miss, block
  with `let`, `Option<E>` match A/B/None, if with match scrutinee,
  `Option<String>` if with `format!`, counter None receiver 0 / Some 1,
  block/if panic lazy on None) — rustc identical (n=0 and n=5) — plus two
  trap parities (`boom1` panic in unwrap_or_else closure on `None`, `boom2`
  panic in and_then block on `Some`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1079 tests (compile_fail **157**, regressions **720**), selfhost
  **9/9** (`whole` **30,815,962 B**, valid; `selfhost_run_smoke` 30,356,175 B),
  fixpoint **c2 == c3 = 30,820,957 B** (c1 30,821,619; 105.0 s), guest
  **1134/1505 MiB** (reserve 543), browser gz 3.62 MB (big ok, Chrome 159),
  J5 454 / 10,588 ms (max module 46,872 B), J1 1146 tests / 24 suites,
  dashboard 1090 tests, audit 240/240, dist **30,821,619 B** (SHA
  `7d398f2d…`), gate `--extended` **GATE OK**.

## v2.840 — Option<Struct> adapter rest: inline filter().map(), and_then String/None, Option<Enum>::unwrap/expect

- **Inline `filter().map()` chains:** `o.filter(|p| p.x > 3).map(|p| p.x * 2).unwrap()`
  (`10`), `.unwrap_or(-1)` on filter-false (`-1`), comparisons
  `== Some(10)`/`== None`, `.is_some()`/`.is_none()`, followed by field map
  (`o.filter(|p| p.x > 1).map(|p| p.x + p.y)` -> `Some(5)`), `Option<Enum>`
  inline (`ok.filter(|k| match ..).map(|k| match ..).unwrap() == 12`).
  Laziness: on filter-false the map closure is not executed (`cntf == 0`,
  map panic behind a false filter unreached); on `None` neither filter nor
  map closure runs (filter panic unreached, `unwrap_or(3)` -> 3).
- **`and_then` extensions:** `let r: Option<i32> = o.and_then(|_| None);`
  and `|p| None` yield `None` (annotated let; zero assigns to the target
  slots in `check_let_opt`); `o.and_then(|p| Some(format!("{}!", p.name)))`
  and `Some(p.name.clone())` yield `Option<String>` (String slots via
  `str_slots`), `None` receiver short-circuited;
  `let rs3: Option<String> = q3.and_then(|_| None);` -> `None`.
- **`Option<Enum>::unwrap`/`expect` in let init:** `let k: K = o.unwrap();`/
  `let k: K = o.expect("e");` for named enums (e.g.
  `enum K { A(i32), B }`); on `None` the guard traps per payload slot
  (rustc panic parity), on `Some` the enum value incl. payload is taken over.
- **Boundaries:** `and_then` with block body (`|p| { .. }`) and `and_then`
  with `match` body stay rejected (`option-and_then auf Option<custom> nur
  mit Some(ausdruck) unterstuetzt`); `unwrap_or_else`/struct literal as
  argument, `Option<P>` parameter/return, `Option<Enum>::unwrap_or_default`,
  `split_once().map/filter`, `for` with `filter`+`rev`+bounds, unannotated
  Vec let, tuple target, match bodies in option adapters, custom-payload
  option adapters, `duration_since` guards and D4 host imports/lazy mount
  stay open.
- **Implementation/frames:** new helper `option_filter_then_map` (78 locals)
  runs filter and map in one expression: `option_filter_make` builds the
  filter temp, the filter pre-statements are taken from `pending` (`fpre`),
  then `option_custom_closure_make` builds the map (incl. String path), and
  finally `pending` is set to `[fpre + mpost]` — otherwise the filter If
  would move into the map then-branch and map closures would run on
  filter-false. Wired at three sites: `option_scalar_parts` (989 -> 1,050),
  `opt_method_temp` (chain `map`, 1,716 -> 1,774) and
  `infer_opt_map_terminal` (119 -> 234) for the terminal forms
  `.unwrap()`/`.unwrap_or()`/comparison/`.is_some()`/`.is_none()`.
  `option_custom_closure_make` grew from 715 to **902** (String branch in
  `and_then`: `is_str_operand`/`str_slots`, temp option [tag, ptr, len] with
  `tx_ifelse_void`; `and_then` Some branch). `check_let_opt` (2,524 ->
  2,602) recognizes `and_then(|_| None)`/`|p| None` in the annotated let and
  fills the target slots with `zero_texpr`. New helper
  `opt_enum_unwrap_vals` (132) in `check_let_tyname` (2,020 -> 2,047) for
  `Option<Enum>::unwrap`/`expect` (check `__opt_<T>` enum name, per slot
  `If(tag==1, FieldGet, Unreachable)`). Top unchanged: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247;
  `check_for_iter` 4,658; `option_filter_make` 677,
  `option_closure_make` 947, `opt_struct_unwrap_vals` 207,
  `opt_custom_filter_terminal` 175 in `split_once_opt_chain` 352,
  `opt_local_adapter_temp` 151. Browser `big ok` (Chrome 159, gz
  **3.61 MB**); guest **1131/1502 MiB** (reserve **546**).
- **Regression:** `opt_struct_adapters2_rustc_parity`: `run` **4095** (12
  checks: Option<P> is_some, inline `filter().map().unwrap()` (`10`),
  filter-false `unwrap_or(-1)` (`-1`), comparison `== Some(10)`/`== None`,
  `.is_none()`/`.is_some()`, map closure side effect on filter-false
  (`cntf == 0`), panic filter closure on `None` unreached, `Option<Enum>`
  inline filter+map+match `== 12`, `Option<Enum>` unwrap/expect), `run2`
  **127** (7 checks: `and_then(|_| None)`/`|p| None` for Option<i32>,
  `and_then(|p| Some(format!..))` -> Some("hi!"), String-None receiver,
  `Some(p.name.clone())` -> Some("ab"), `Option<String>` `and_then(|_| None)`,
  `filter().map()` sum) — rustc identical (n=0 and n=5) — plus two trap
  parities (`boom1` `Option<Enum>::unwrap` on `None`, `boom2` panic in the
  map closure of the inline `filter().map()` chain on `Some`; rustc true x2,
  WASM 2x unreachable).
- **Numbers:** 1078 tests (compile_fail **157**, regressions **719**), selfhost
  **9/9** (`whole` **30,711,174 B**, valid; `selfhost_run_smoke` 30,251,387 B),
  fixpoint **c2 == c3 = 30,716,169 B** (c1 30,716,831; 92.3 s), guest
  **1131/1502 MiB** (reserve 546), browser gz 3.61 MB (big ok, Chrome 159),
  J5 454 / 8,423 ms (max module 46,872 B), J1 1145 tests / 24 suites,
  dashboard 1089 tests, audit 240/240, dist **30,716,831 B** (SHA
  `5e35bf2b…`), gate `--extended` **GATE OK**.

## v2.839 — Option<Struct>/Option<Enum> adapters: unwrap/expect/unwrap_or/unwrap_or_default, map, filter, and_then

- **Unwrap family in let init:** `let p: P = o.unwrap();`, `let p: P =
  o.expect("msg");`, `let p: P = o.unwrap_or(d);` (default as variable/struct
  value), `let p: P = o.unwrap_or_default();` (centered default fields:
  0/empty String/empty Vec). Works for struct fields scalar/i64/f64/String/
  Vec/Enum; `unwrap`/`expect` on `None` trap (per-slot `If` guard with
  `Unreachable`, rustc panic parity); `unwrap_or`/`unwrap_or_default` yield
  the default; String fields survive unwrap.
- **`map`:** `let r: Option<i32> = o.map(|p| p.x + p.y);` (scalar i32/i64/f32/
  f64/bool), field methods (`|q| q.name.len() as i32`), `format!`/`.clone()`
  for `Option<String>`, `match` on `Option<Enum>`
  (`o.map(|k| match k { K::A(v) => v*2, K::B => 0 })`), unannotated
  `let r = o.map(..);`, inline `.unwrap()`, comparison `== Some(5)`/`None`;
  on `None` the closure is not evaluated (side effects/panics only on `Some`).
- **`filter`:** `let r: Option<P> = o.filter(|p| p.x > 3);` (keeps all
  payload slots incl. String fields), `Option<Enum>`
  (`o.filter(|k| match k { K::B => true, _ => false })`), unannotated
  `let r = o.filter(..);`, inline `.is_some()`/`.is_none()`
  (`if o.filter(|p| p.x == 5).is_some()`, also multi-field structs), filter
  result in `if let Some(p2)`/`match` and local intermediate chain
  `filter` -> `map` -> `unwrap`. Closure runs only on `Some`; block-closure
  side effects run exactly once even when the predicate is false
  (pre-statements before the inner If).
- **`and_then`:** `let r: Option<i32> = o.and_then(|p| Some(p.x + 1));`
  (Some-expression scalar; short-circuits on `None`; Option<Enum>/Option<Struct>
  receivers; closure body `Some(..)` evaluated only on `Some`).
- **Boundaries:** inline chain `o.filter(..).map(..)` in one expression stays
  rejected (use a local intermediate); `and_then(|_| None)`/`Option<String>`
  result of `and_then` stays rejected; `unwrap_or_else` and struct literal as
  `unwrap_or` argument stay outside (use a variable); `Option<P>` as
  parameter/return stays rejected; `Option<Enum>::unwrap` in let init stays
  open.
- **Implementation/frames:** new helper `opt_struct_unwrap_vals` (207 locals,
  hooked into `check_let_tyname` 1,991 -> 2,020): recognizes
  `MethodCall { unwrap | expect | unwrap_or | unwrap_or_default }` on
  `__opt_<Struct>`, checks the payload enum name and builds per slot
  `If(tag==1, FieldGet, Unreachable/default)`; `unwrap_or` pulls default slots
  via `composite_values`, `unwrap_or_default` uses `zero_texpr`.
  `option_custom_closure_make` (715) implements `map`/`and_then` on named
  options (Struct via `CompositeId::Struct`, Enum via `CompositeId::Enum`/
  `enum_hint` on the payload slot): `map` binds the closure param to the
  payload, infers the body (String via `is_str_operand`/`str_slots`) and
  builds a temp option [tag, payload] with `tx_ifelse_void`; `and_then`
  accepts a `Some(expr)` body and builds Option<scalar>. `option_closure_make`
  (935 -> 947) dispatches non-scalar suffixes to this helper.
  `option_filter_make` (396 -> 677) builds the custom filter path: copies all
  source slots on `tag==1 && pred`, else zero; pre-statements run in the
  `Some` branch before the predicate If. `opt_custom_filter_terminal` (175)
  is called from `split_once_opt_chain` (332 -> 352) (not from `infer_chain`,
  keeping its frame at **14,114**) and answers inline
  `filter(..).is_some()`/`.is_none()`. `opt_local_adapter_temp` (109 -> 151)
  and `opt_method_temp` (1,653 -> 1,716) recognize custom `map`/`and_then` in
  adapter chains (e.g. `== Some(5)`/`None`). Top unchanged: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr`
  **2,787**, `Parser::parse_stmt` 4,247; `check_for_iter` 4,658; browser
  `big ok` (Chrome 159, gz **3.61 MB**); guest **1129/1499 MiB**
  (reserve **549**).
- **Regression:** `opt_struct_adapters_rustc_parity`: `run` **4095** (12
  checks: `Option<P>` unwrap/expect on `Some`, `unwrap_or` default/Some,
  `unwrap_or_default` for P/Q incl. String fields, `Option<Q>` unwrap,
  `Option<P64>`/`Option<PF>` fields, helper function with unwrap, filter on
  `Option<Q>` with String field), `run2` **16383** (14 checks: map i32/i64/
  bool/String/format/clone/len, map None, unannotated let, filter true/false/
  unannotated/inline is_some/is_none, inline map unwrap, option comparison
  `== Some/None`), `run3` **1023** (10 checks: Option<Enum> map/match +
  filter/match, and_then Some/None, filter/map laziness on None with closure
  counters and background panic, filter-false side-effect counter, local
  filter->filter->map->unwrap chain) — rustc identical (n=0 and n=5) — plus
  two trap parities (`boom1` `o.unwrap()` on `None`, `boom2` panic in the
  `map` closure on `Some`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1077 tests (compile_fail **157**, regressions **718**), selfhost
  **9/9** (`whole` **30,643,774 B**, valid; `selfhost_run_smoke` 30,183,987 B),
  fixpoint **c2 == c3 = 30,648,769 B** (c1 30,649,431; 102.0 s), guest
  **1129/1499 MiB** (reserve 549), browser gz 3.61 MB (big ok, Chrome 159),
  J5 454 / 9,160 ms (max module 46,872 B), J1 1144 tests / 24 suites,
  dashboard 1088 tests, audit 240/240, dist **30,649,431 B** (SHA
  `e9e1be65…`), gate `--extended` **GATE OK**.

## v2.838 — For pipeline: filter with take/skip/enumerate/step_by

- **`filter` with `take`/`skip`:** `filter(p).take(2)` (`13`),
  `take(3).filter(p)` (`13`), `skip(1).filter(p)` (`35`),
  `filter(p).skip(1)` (`35`), `filter(p).skip(1).take(2)` (`35`),
  `take(5).filter(p).take(2)` (`13`), `filter(p).skip(1).skip(2)`,
  `filter(p).take(4).take(2)`, `filter(gt1).skip(1).filter(odd)` (`357`),
  `filter(even).filter(gt1).skip(1).take(2)`; edges `take(0)`, `take(10)`
  (`135`), `skip(9)`; `filter`+`map`+`skip`+`map`
  (`filter(gt1).map(mul 2).skip(1).map(add 1)`,
  `map(mul 10).filter(mod20eq10).skip(1)`, `filter(even).map(mul 10).take(2)`).
- **`filter` with `step_by` (incl. semantics fix):** `filter(p).step_by(2)`
  now yields `1,5` (`15`) per rustc (every 2nd match of the filtered
  stream); previously the source index was strided (`135`).
  `step_by(2).filter(gt1)` (`35`) and
  `step_by(2).map(mul 10).filter(gt10)` stay correct.
- **`filter` with `enumerate`:** `filter(p).enumerate()` counts matches 0..
  (`filter(mod20).enumerate()` -> `(0,20),(1,40),(2,60)`), also with outer
  skip/take (`filter(mod20).enumerate().skip(1)` -> labels 1,2; `.take(2)`;
  `.take(2).skip(1)` -> label 1), `take(4).filter(mod20).enumerate()`,
  `filter(even).map(add 1).enumerate()`,
  `filter(even).map(mul 10).enumerate().take(2)`,
  `filter(mod20).map(add 5).take(2).enumerate()`,
  `filter(mod20).step_by(2).enumerate()`. `enumerate` inside
  `filter`/`map` (tuple closure) stays rejected.
- **Laziness/side effects:** `filter(p).take(2)` stops after 2 matches —
  the filter closure is not called for further elements (`cnt == 3` on
  `[1..6]`), map/filter closures are not polled after the take limit
  (`map(..).filter(..).take(1)` -> `cnt2 == 4`), a panic in the filter
  closure behind the take limit is not reached; `map(mul 10).filter(
  mod20eq10).skip(1)` still calls `map` for all elements (`cnt3 == 6`).
- **Other sources/types:** chain source
  `a.iter().chain(b.iter()).filter(odd).skip(1)` (`35`), `Vec<String>`
  `filter(|s| s.len() > 1).take(2)` (`23`), field Vec
  `st.xs.iter().filter(mod10eq5).enumerate().skip(1)` (`35`),
  `st.names.iter().filter(|s| s.len() >= 2).take(1)` (`2`); `break`/
  `continue` in filtered loops, `enumerate` with `break`.
- **Boundaries:** `filter` with `rev` plus `take`/`skip`/`enumerate`/
  `step_by` is rejected with the German diagnostic
  (`for-iter: 'rev' zusammen mit filter und take/skip/enumerate/step_by
  nicht unterstützt`); `filter`+`rev` alone (no bounds/enumerate/step)
  works unchanged (`531`), as does `rev().filter`. `enumerate` inside
  `map`/`filter` stays rejected. `step_by`+`skip`/`take` and `rev` after
  `step_by` stay rejected; `map`/`filter` on `Vec<Named>` stays rejected.
  compile_fail: `for_filter_mit_take_lehnt_ab` replaced by
  `for_filter_rev_take_lehnt_ab` (expects the new message).
- **Implementation/frames:** for `has_filt && (has_bounds || enumerate ||
  has_step)` (without `rev`) the pipeline executes as a runtime stage model:
  the peel loop allocates parallel counter slots in `peel_ctrs` for each
  `skip`/`take`/`step_by` stage (zero-init via `pending`), and `peel_slots`
  stores the argument slot for `step_by`. New struct `ForRuntimeStage
  {kind, j2, arg, ctr, lbl}`; `for_runtime_stages_build` (58 locals) merges
  peel operations and map/filter stages via `a_peel_pos` in exact
  inner->outer order (stage kinds: 0 map, 1 filter, 2 enumerate, 3 skip,
  4 take, 5 step_by). `for_runtime_wrap` (302) nests the stages around the
  body: map/filter as before, enumerate `lbl=ctr; ctr++`, skip
  `If(ctr < arg){ctr++} else {rest}`, take `ctr++; rest`, step_by
  `If(ctr % arg == 0){ctr++; rest} else {ctr++}`.
  `for_runtime_take_checks` (72) prepends `If(take_ctr >= take_arg){ Break }`
  at loop start so inner stages are not polled after the take limit (rustc
  laziness). Enumerate label/counter slots for `use_rt` are initialized in
  `pre_loop` (not in `pending`, which would be absorbed by the body check).
  `check_for_iter` grew from 4,547 to **4,658** (+111); `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.59 MB**); guest **1125/1494 MiB**
  (reserve **554**).
- **Boundaries:** `filter` with `rev` plus bounds/enumerate/step rejected;
  `enumerate` inside `filter`/`map` (tuple closure) rejected; `step_by` with
  `skip`/`take`, `enumerate` before `step_by`, `rev` after `step_by`
  rejected; `map`/`filter` on `Vec<Named>` rejected; Option<Struct>
  adapters; `split_once().map/filter`; unannotated Vec let; tuple target
  collect; MatchCall statement arms must diverge or yield a value; match
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; D4 host imports/lazy mount open.
- **Regression:** `for_iter_filter_bounds_rustc_parity`: `run` **1048575**
  (20 checks: 12 filter+take/skip orders incl. edges/multiple bounds, 8
  filter+map/skip/map and enumerate+skip/take/take combinations), `run2`
  **65535** (16 checks: filter+map+enumerate/step_by combinations,
  `step_by`+`filter`/`map`, `filter`+`rev` baselines, nested filters), `run3`
  **8191** (13 checks: side-effect/laziness checks with closure counters and
  panic-behind-take-limit, chain/String/field Vec sources, `continue`/
  `break`, `enumerate`+`break`, `filter().step_by(2)` vs
  `step_by(2).filter`, map+filter+skip side effects) — rustc identical (n=0
  and n=5) — plus two trap parities (`boom1` panic in the filter closure at
  x==3 before the take limit, `boom2` panic in the body of the
  `filter().enumerate().take(3)` loop at i==1; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1076 tests (compile_fail **157**, regressions **717**), selfhost
  **9/9** (`whole` **30,504,151 B**, valid; `selfhost_run_smoke` 30,044,364 B),
  fixpoint **c2 == c3 = 30,509,146 B** (c1 30,509,808; 104.1 s), guest
  **1125/1494 MiB** (reserve 554), browser gz 3.59 MB (big ok, Chrome 159),
  J5 454 / 8,560 ms (max module 46,872 B), J1 1143 tests / 24 suites,
  dashboard 1087 tests, audit 240/240, dist **30,509,808 B** (SHA
  `3a2210c4…`), gate `--extended` **GATE OK**.

## v2.837 — For iterator pipeline: multiple skip/take and map with skip/take/enumerate

- **Multiple `skip`/`take` per chain:** `skip(1).skip(2)` (`456`),
  `take(5).skip(1).take(3)` (`234`), `skip(1).take(2).skip(1)` (`34`),
  `take(4).take(2)` (`12`), `skip(1).rev().skip(2)` (`32`),
  `skip(2).rev().skip(1)` (`43`), `take(4).skip(1).rev()` (`432`), edges
  `skip(9)`, `take(0)`, triple `skip(1).skip(1).skip(1).take(2)` and
  `skip(1).take(4).rev().skip(1).take(2)`, plus combinations with
  `enumerate` (`skip(1).enumerate().skip(2)`, `enumerate().skip(1).skip(2)`,
  `take(5).enumerate().take(2)`, `skip(1).rev().enumerate().skip(1)`,
  `take(4).enumerate().rev().skip(1)`,
  `take(5).skip(1).enumerate().rev().skip(1)`). `rev().rev()` is identity.
- **`map` with `take`/`skip`/`rev` in any order:** `map(f).take(2)` (`24`),
  `map(f).skip(1).take(2)` (`46`), `take(3).map(f)` (`246`),
  `skip(1).map(f)` (`4690`), `map(f).skip(1).rev()` (`10864`),
  `map(f).rev().take(2)` (`108`), `take(3).map(f).rev()`,
  `skip(2).rev().map(f).take(2)`, `take(4).skip(1).map(f).take(2)`,
  `map(f).take(0)`, `map(f).skip(9)`, double
  `map(|x| *x * 2).map(|x| x * 3).skip(1).take(2)` (second map binds the
  scalar value), `map(f).skip(1).skip(1).take(2).rev()` (`860`),
  `rev().skip(1).map(f).take(2)`.
- **`map` with `enumerate` (map inside, count-preserving):**
  `map(f).enumerate()` (`205080`), `map(f).enumerate().skip(1)` (`508110`),
  `map(f).enumerate().take(2)`, `take(3).map(f).enumerate().rev()`,
  `map(f).skip(1).enumerate()`, `map(f).enumerate().skip(1).take(2)`,
  `skip(1).map(f).enumerate().rev()`, `rev().map(f).enumerate().take(2)`.
  Enumerate labels use the plan snapshots (`e_lo`/`e_hi`/`e_dir`); pipeline
  intervals `lo`/`hi` apply unchanged because `map` does not change the
  element count.
- **Other sources/types:** chain sources with multiple skip/take/map/enumerate
  (`chain().skip(1).skip(2)`, `chain().take(4).skip(1).take(2)`,
  `chain().rev().skip(1).skip(2)`, `chain().map(f).skip(1).take(2)`,
  `chain().map(f).enumerate().skip(2)`), `Vec<String>`
  (`skip(1).skip(1).take(2)`, `enumerate().skip(1).take(2)`) and field Vecs
  (`xs.iter().skip(1).take(2)`, `xs.iter().map(f).skip(1).enumerate().rev()`,
  `names.iter().skip(1).rev()`, `xs.iter().rev().skip(1).map(f).take(2)`,
  `xs.iter().map(f).skip(1).skip(1).take(2).rev()`).
- **Boundaries/diagnostics:** `filter` with `take`/`skip` stays rejected
  (`for-iter: take/skip zusammen mit filter nicht unterstützt`), `enumerate`
  with `filter` stays rejected
  (`for-iter: 'enumerate' zusammen mit 'filter' nicht unterstützt`),
  `enumerate` inside `map`/`filter` (e.g. `enumerate().map(|(i, x)| ..)` or
  the rustc-invalid `enumerate().map(|y| *y)`) stays rejected
  (`for-iter: 'enumerate' zusammen mit map/filter nicht unterstützt
  (enumerate innen)`). `filter` with `map` only (no bounds/enumerate) works
  unchanged. compile_fail `for_filter_mit_take_lehnt_ab` expects the new
  message; `for_map_mit_enumerate_lehnt_ab` stays valid.
- **Implementation/frames:** the previously separate peel and map/filter loops
  in `check_for_iter` are merged into one loop: `take`/`skip` no longer have
  a single-use guard and store their argument slots in parallel `peel_slots`;
  `map`/`filter` are recorded in the same peel and checked via `a_peel_pos`
  against `enumerate` nested inside. `for_iter_plan` takes `peel_slots`,
  reverses it to `fslots` and uses `fslot = fslots[fi0]` per occurrence
  instead of fixed `isk`/`itk` slots (405 -> 412 locals). The `map` path uses
  `has_filt`/`has_bounds` validation, `for_map_enum_setup` (168; enumerate
  label/step counter), `for_map_loop_head` (66; bounds loop head),
  `for_peel_map_closure` (79; closure parsing) and `for_map_stage_prep`
  (303; element load + stage preparation + binding) instead of inline code.
  `check_for_iter` dropped net from 4,752 to **4,547** (-205) and stays
  below the browser stack limit (the first interim state with 4,966 locals
  caused a browser `big` stack overflow); `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged. Browser `big ok` (Chrome 159, gz
  **3.59 MB**); guest **1123/1492 MiB** (reserve **556**).
- **Boundaries:** `filter` with `take`/`skip` and `enumerate` with `filter`
  stay rejected; `enumerate` inside `map`/`filter` (tuple closure) stays
  rejected; `step_by` with `skip`/`take` and `rev` after `step_by` stay
  rejected; `map`/`filter` on `Vec<Named>` stays rejected; Option<Struct>
  adapters; `split_once().map/filter`; unannotated Vec let; tuple target
  collect; MatchCall statement arms must diverge or yield a value; match
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; D4 host imports/lazy mount open.
- **Regression:** `for_iter_multi_bounds_map_rustc_parity`: `run` **1048575**
  (20 checks: 12 multiple skip/take and rev combinations, 8 enumerate +
  multiple bounds combinations incl. edges), `run2` **1048575** (20 checks:
  12 map+take/skip/rev orders incl. edges/double map, 8 map+enumerate/bounds/
  rev combinations), `run3` **8191** (13 checks: chain sources with multiple
  bounds/map/enumerate, String Vec and field Vecs with multiple bounds/map/
  enumerate/rev) — rustc identical (n=0 and n=5) — plus two trap parities
  (`boom1` panic in the map closure of a `skip(1).skip(2).map(..)` loop at
  x==5, `boom2` panic in the `take(3).map(..).enumerate().rev()` body at
  i==1; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1075 tests (compile_fail **157**, regressions **716**), selfhost
  **9/9** (`whole` **30,481,421 B**, valid; `selfhost_run_smoke` 30,021,634 B),
  fixpoint **c2 == c3 = 30,486,416 B** (c1 30,487,078; 85.6 s), guest
  **1123/1492 MiB** (reserve 556), browser gz 3.59 MB (big ok, Chrome 159),
  J5 454 / 10,014 ms (max module 46,872 B), J1 1142 tests / 24 suites,
  dashboard 1086 tests, audit 240/240, dist **30,487,078 B** (SHA
  `5a8600bc…`), gate `--extended` **GATE OK**.

## v2.836 — if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied()

- **If-let statement/expression:** `if let Some(c) = s.chars().next() { .. }
  else { .. }` (also `last()`, `next_back()`, `rev().next()`, `bytes().next()`,
  `bytes().last()`), with payload binding, else branch and value if-let
  `let v = if let Some(c) = s.chars().next() { .. } else { .. }`.
- **Match on chains:** `match s.chars().next() { Some(c) => .., None =>
  .. }` as value expression, with guards (`Some(c) if c == 'h'`),
  `Some('h')` literal patterns, wildcard `_`, block arms with value, empty
  strings (`None`), `chars().last()`, `bytes().next()`; also match on scalar
  option adapter chains (`s.chars().next().map(..)`, `.filter(..).map(..)`,
  `.is_some_and(..)` as bool match, `.or(..)`, `c.map(..)` on Option<char>
  locals).
- **`split_once`/`rsplit_once` with `cloned()`/`copied()`:**
  `let r: Option<(&str, &str)> = s.split_once('=').cloned()`, `if let
  Some((k, v)) = s.split_once('=').copied()`, field receivers
  (`f.name.rsplit_once('=')`), `is_some_and`/`is_none`/`is_none_or` on the
  chain, empty/missing separators. (Identity in the subset; rustc rejects
  `.cloned()` on value `Option<char>`/`Option<(&str, &str)>`, so not in the
  rustc oracle.)
- **Implementation/frames:** new helper `iflet_chars_opt` (128 locals, wired
  in `check_stmt`) handles statement `if let Some(c)` on
  `str_chars_next_expr`. `scalar_opt_match_build` (737 locals) encapsulates
  the previous scalar option MatchCall arm builder; `infer_matchcall` shrank
  from 3,261 to **2,599** (-662). `infer_matchcall_scalar_opt` (77) tries
  `opt_method_temp` for chars/bytes-next and scalar option adapter chains and
  builds the match arms via it. `split_once_expr_parts` (283 -> 351) unwraps
  `cloned`/`copied`; `Parser::parse_if_let` (2,147 -> 2,196) unwraps them for
  the tuple if-let rewrite. `check_stmt` 880 -> 888; top unchanged:
  `infer_chain` **14,114**, `infer_methodcall` **13,045**,
  `check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247; browser `big ok`
  (Chrome 159, gz **3.58 MB**); guest **1122/1490 MiB** (reserve 558).
- **Boundaries:** `cloned()/copied()` on value options (`chars().next()`,
  `split_once(..)`) are subset identities (rustc-invalid); `Option<Struct>`
  adapters (`Option<P>::map/filter/and_then`, `unwrap`/`expect` on
  `Option<P>`); `split_once(...).map/filter`; for with map/filter +
  enumerate/skip/take; multiple skip/take; MatchCall statement arms must
  diverge or yield a value; unannotated Vec let; tuple target collect;
  match bodies in option adapters; custom-payload option adapters;
  duration_since guards; D4 host imports/lazy mount open.
- **Regression:** `char_match_iflet_split_once_rustc_parity`: `run` **2047**
  (11 checks: if-let statement/expression on chars next/last/next_back/
  rev-next/bytes next/last, else branch, value if-let, Option local), `run2`
  **262143** (18 checks: match on chars/bytes next, Some/None/guard/SomeLit/
  wild, block arm, map/filter/is_some_and/or chains, Option local adapters,
  bool match, empty strings), `run3` **1023** (10 checks: split_once/
  rsplit_once as Option local, inline if-let, else/None, field receiver,
  is_some_and/is_none/is_none_or, unwrap_or tuple) — rustc identical (n=0 and
  n=5) — plus two trap parities (`boom1` panic in map closure under match,
  `boom2` panic in if-let body; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1074 tests (compile_fail **157**, regressions **715**), selfhost
  **9/9** (`whole` **30,460,765 B**, valid; `selfhost_run_smoke` 30,000,978 B),
  fixpoint **c2 == c3 = 30,465,760 B** (c1 30,466,422; 93.7 s), guest
  **1122/1490 MiB** (reserve 558), browser gz 3.58 MB (big ok, Chrome 159),
  J5 454 / 8,480 ms (max module 46,872 B), J1 1141 tests / 24 suites,
  dashboard 1085 tests, audit 240/240, dist **30,466,422 B** (SHA
  `89266d7f…`), gate `--extended` **GATE OK**.

## v2.835 — Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain

- **Option locals:** `let c: Option<char> = s.chars().next();` (also `last()`,
  `next_back()`, `rev().next()`), `let b: Option<u8> = s.bytes().next()` /
  `bytes().last()`, comparison `== Some(..)`/`== None`/`!= ...`,
  `if let Some(ch) = c`, `match c { Some(ch) => .., None => .. }`.
- **Adapters on chains and locals:** `is_some_and(|c| ..)`/`is_none_or(|
  c| ..)` (closure runs only on Some or not on None, side-effect parity),
  `map`, `filter`, `or`, `and`, `xor`, `or_else`, `and_then`, `map_or`,
  `map_or_else`, `unwrap_or_else`, `unwrap`/`expect` (trap on None),
  `cloned()`/`copied()` (identity in the subset; rustc rejects `.cloned()`
  on value `Option<char>`).
- **Examples:** `s.chars().next().filter(|c| *c == 'h').map(|c| (c as i32) -
  100) == Some(4)`, `c.map_or(0, |ch| (ch as i32) - 100)`,
  `e.chars().next().is_none_or(|c| true)`,
  `s.bytes().next().filter(|b| *b == 65).map(|b| b + 1) == Some(66)`.
- **Implementation/frames:** `check_let_opt` has a branch for
  `str_chars_next_expr(init)` (copies tag/payload from the
  `str_chars_next_parts` temp into the Option slots). `option_scalar_parts`,
  `opt_method_temp` and `is_scalar_opt_lookup_expr` recognize chars/bytes-next
  (incl. `cloned`/`copied` wrappers). `str_chars_opt_chain` (238 -> 429
  locals) additionally handles `is_some_and`/`is_none_or` with the closure
  parameter on the payload slot (`If` assignment to a result slot, similar to
  `split_once_opt_chain`). `split_once_opt_chain` (328 -> 332) delegates to
  the chars chain on no hit; `str_chars_next_expr` (127 -> 150) and
  `str_chars_next_parts` (227 -> 257) unwrap `cloned`/`copied`. Further frame
  changes: `check_let_opt` 2,458 -> 2,524, `opt_method_temp` 1,645 -> 1,653,
  `option_scalar_parts` 983 -> 989; `infer_chain` **14,114**,
  `infer_methodcall` **13,045**, `check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged. Browser `big ok` (Chrome 159, gz
  **3.58 MB**); guest **1121/1488 MiB** (reserve 560).
- **Boundaries:** `if let Some(c) = s.chars().next()` and `match
  s.chars().next()` directly on the chain (without Option local) stay
  rejected (`verkettete methode 'next'`); `Option<Struct>` adapters
  (`Option<P>::map/filter/and_then`, `unwrap`/`expect` on `Option<P>`) stay
  open; `split_once(...).map/cloned` open; for with `map`/`filter` +
  `enumerate`/`skip`/`take` and multiple `skip`/`take` open; unannotated Vec
  let; tuple target collect; `match` bodies in option adapters; custom-payload
  option adapters; duration_since guards; D4 host imports/lazy mount open.
- **Regression:** `char_option_adapters_rustc_parity`: `run` **2097151** (21
  checks: Option<char>/<u8> locals from next/last/next_back/rev-next/
  bytes-next/bytes-last, Some/None/!=, if-let, match, unwrap/unwrap_or,
  is_some/is_none, Option-less if-let branch), `run2` **2147483647** (31
  checks: is_some_and/is_none_or incl. side-effect counters and laziness,
  map/map-local/filter/filter-map/map-filter, or/and/xor/or_else/and_then/
  map_or/map_or_else/unwrap_or_else on empty and non-empty strings), `run3`
  **1048575** (20 checks: Option<char> local adapters map/filter/is_some_and/
  is_none_or/unwrap/expect/map_or/and_then/or/xor, bytes chain filter-map/or,
  map_or, empty options) — rustc identical (n=0 and n=5) — plus two trap
  parities (`boom1` `c.unwrap()` on empty string, `boom2` panic in
  `is_some_and` closure; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1073 tests (compile_fail **157**, regressions **714**), selfhost
  **9/9** (`whole` **30,413,417 B**, valid; `selfhost_run_smoke` 29,953,630 B),
  fixpoint **c2 == c3 = 30,418,412 B** (c1 30,419,074; 99.8 s), guest
  **1121/1488 MiB** (reserve 560), browser gz 3.58 MB (big ok, Chrome 159),
  J5 454 / 8,650 ms (max module 46,872 B), J1 1140 tests / 24 suites,
  dashboard 1084 tests, audit 240/240, dist **30,419,074 B** (SHA
  `105d4912…`), gate `--extended` **GATE OK**.

## v2.834 — For iterator pipeline with enumerate/rev/skip/take in correct order

- **Semantics fix `enumerate().rev()`:** `for (i, x) in v.iter().enumerate().rev()`
  now yields the original indices backwards (`i = len-1..0`, rustc parity);
  previously a counter 0..n was assigned. `rev().enumerate()` stays 0..n in
  iteration order. Also fixes `step_by(k).enumerate()` (indices 0.. instead of
  ib) and `rev().step_by(k).enumerate()`.
- **`enumerate` + `skip`/`take` (all orders):** `enumerate().skip(1)`
  (original indices 1..), `skip(1).enumerate()` (0..), `enumerate().take(2)`,
  `take(2).enumerate()`, `enumerate().skip(1).take(2)`,
  `skip(1).enumerate().take(2)`, `take(4).enumerate().skip(1)`,
  `skip(1).take(2).enumerate()`, `enumerate().take(2).skip(1)`, edges
  `take(0)`, `skip(9)`.
- **`skip`/`take` before `rev`:** `take(2).rev()` (`2,1`), `skip(1).rev()`
  (`5,4,3,2`), `take(4).skip(1).rev()` (`4,3,2`), `skip(1).take(2).rev()`
  (`3,2`), `rev().skip(1).take(2)` (`4,3`), `rev().take(4).skip(1)`
  (`4,3,2`), `take(2).rev().skip(1)` (`1`), `take(3).rev().skip(1)`
  (`2,1`), `take(0)/take(9)/skip(9)` edges.
- **`enumerate` + `rev` + bounds:** `enumerate().rev().take(2)` (indices
  3,2), `rev().enumerate().take(2)` (0,1), `enumerate().skip(1).rev()`,
  `rev().skip(1).enumerate()`, `rev().enumerate().skip(1)`,
  `skip(1).enumerate().rev()`, `take(4).enumerate().rev()`,
  `rev().take(3).enumerate()`, `enumerate().take(3).rev()`.
- **Other sources/types:** chain sources with `rev().enumerate().take(2)`,
  `skip(1).enumerate()`, `rev().take(4).skip(1)`,
  `rev().skip(1).enumerate()`, `enumerate().take(2)`; `Vec<String>` with
  `enumerate().skip(1)`, `skip(1).enumerate()`, `enumerate().rev().take(2)`;
  field `Vec<i32>`/`Vec<String>` with `enumerate().rev().skip(1)`,
  `skip(1).rev()`.
- **Boundary:** `step_by(k).rev()` is rejected with the German diagnostic
  (`'rev' nach 'step_by' nicht unterstützt (erst rev, dann step_by)`);
  `rev().step_by(2).enumerate()` is allowed. One `skip`/`take` per chain
  (duplicate take/skip still unsupported).
- **Implementation/frames:** new helper `for_iter_plan` (405 locals) builds
  the application order `fseq` (inner->outer) from `peel_seq`, validates
  `rev` after `step_by`, simulates bounds as intervals `lo`/`hi` with `If`
  assignments in `bound_pre` (skip fwd `lo=min(hi,lo+k)`, take fwd
  `hi=min(hi,lo+k)`, skip rev `hi=max(lo,hi-k)`, take rev `lo=max(lo,hi-k)`,
  negative arguments as before), creates enumerate snapshots
  `e_lo`/`e_hi`/`e_dir_rev` and returns `rev_parity`. Enumerate labels are
  computed affinely per iteration (`ib - e_lo` or `e_hi - 1 - ib`); with
  `step_by`+`enumerate` a counter is used. `check_for_iter` shrank through
  this extraction from 4,806 to **4,752** locals (-54; the first interim state
  with 5,108 locals caused a browser `big` stack overflow in
  `infer_methodcall` and was refactored). Top: `infer_chain` **14,114**,
  `infer_methodcall` **13,045**, `check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** more than one `skip` or `take` per chain; `map`/`filter`
  together with `enumerate`/`skip`/`take` in for; `step_by` with
  `skip`/`take`; `enumerate` before `step_by`; `rev` after `step_by`
  (rejected); chain sources with `chain(...).take(..).rev()`/
  `enumerate().rev()` are not `ExactSize`/`DoubleEnded` in rustc and therefore
  not in the oracle; unannotated Vec let; tuple target collect; `match`
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; copied/cloned on str::find/chars/Path/split_once; D4 host
  imports/lazy mount open. Browser `big ok` (Chrome 159, gz **3.58 MB**);
  guest **1120/1487 MiB** (reserve 561).
- **Regression:** `for_iter_enumerate_bounds_rev_rustc_parity`: `run`
  **2097151** (21 checks: 13 enumerate+skip/take orders, 12 take/skip
  before/after rev cases incl. edges, 5 String/field-Vec cases), `run2`
  **2097151** (21 checks: enumerate+rev+skip/take combos, rev/take/skip
  orders, 5 chain-source cases), `run3` **63** (6 checks: enumerate+rev
  parity, rev+enumerate, enumerate+rev+take, rev+enumerate+take,
  enumerate+skip+rev, rev+skip+enumerate) — rustc identical (n=0 and n=5) —
  plus two trap parities (`boom1` panic in the `enumerate().skip(1)` body at
  i==2, `boom2` panic in the `take(2).rev()` body at x==2; rustc true x2,
  WASM 2x unreachable). Additionally compile_fail
  `rev_nach_step_by_lehnt_ab`.
- **Numbers:** 1072 tests (compile_fail **157**, regressions **713**), selfhost
  **9/9** (`whole` **30,371,374 B**, valid; `selfhost_run_smoke` 29,911,587 B),
  fixpoint **c2 == c3 = 30,376,369 B** (c1 30,377,031; 92.1 s), guest
  **1120/1487 MiB** (reserve 561), browser gz 3.58 MB (big ok, Chrome 159),
  J5 454 / 9,077 ms (max module 46,872 B), J1 1139 tests / 24 suites,
  dashboard 1083 tests, audit 240/240, dist **30,377,031 B** (SHA
  `6cc0b2c2…`), gate `--extended` **GATE OK**.

## v2.833 — String::trim_end_matches with String patterns

- **String patterns:** `s.trim_end_matches("ab")` (literal), String variable
  (`p.as_str()`/`pat.as_str()`), `format!("{}", ..).as_str()`, mutated pattern
  (`let mut pat = "x"; pat.push_str("y")`), field `String`
  (`f.name.trim_end_matches("xy")`).
- **Semantics/edges:** repeated suffix stripping until no match
  (`abhellocdab` -> `abhellocd`, `hello::` -> `hello`, `abab` -> `""`,
  `ababab` -> `""`, `aaa` with `"aa"` -> `"a"`, `aabb` -> `aabb` unchanged,
  `Xab` -> `X`, `ab` with `"abab"` -> `ab`), empty pattern (`"x"`/`""`
  unchanged as loop guard), empty receivers, `.to_string()` identity, chains
  (`trim_end_matches(..).len()/starts_with/ends_with/contains/`
  `trim_start_matches`), `split("b").map(|x| x.trim_end_matches("a").
  to_string()).collect()`.
- **Contexts:** `let t: String = s.trim_end_matches("ab")`, `let mut` init,
  `format!("{}", s.trim_end_matches(..))`, `Vec<String>::push`, comparison
  against String variable, helper return (`let t = ..; t`), function with
  `&str` parameter, `Vec<String>` index receiver, field receiver, nested
  chains.
- **Implementation:** new helper `str_trim_end_matches_str_from` (352
  locals): receives `(base, pat)`, evaluates the pattern via `str_slots`,
  `e0 = len`, loop `While (pls > 0 && e0 >= pls)` with `start = e0 - pls`,
  suffix comparison via `BUILTIN_STR_EQ_IDX(base.ptr + start, pls, pps,
  pls)`, `Break` on mismatch else `e0 = start`; returns `(base.ptr, e0)`.
  In `str_trim_matches_from` (528 -> 562, +34 locals) `is_str_pat` now
  dispatches `mode==1` to `str_trim_start_matches_str_from` and `mode==2` to
  the new helper; `mode==0` (`trim_matches`) keeps the rustc-grounded boundary
  (`DoubleEndedSearcher`). `str_trim_start_matches_str_from`/char/closure paths
  unchanged. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.58 MB**); guest **1119/1486 MiB** (reserve 562).
- **Boundaries:** `trim_matches("..")` with String pattern stays rejected
  (rustc 1.100: `DoubleEndedSearcher` not implemented for `StrSearcher`,
  E0277); reassignment `t = s.trim_end_matches(..)` to a String variable stays
  limited like `trim_start_matches` (`let`/comparison/arg/Vec push/format!);
  multi-byte UTF-8 partial pattern semantics unchanged; `for` over
  `rev().take()` with `enumerate`/`map`/`filter` and `take`/`skip` before
  `rev` in `for` stay open; unannotated Vec let; tuple target collect; `match`
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; copied/cloned on str::find/chars/Path/split_once; more option
  adapters; D4 host imports/lazy mount open.
- **Regression:** `str_trim_end_matches_pattern_rustc_parity`: `run`
  **491519** (20 checks: literal/String-variable/`as_str()` pattern, end
  pattern, field, chains, edges, char baseline, source string unchanged),
  `run2` **28671** (15 checks: let/mut/format!/push/String comparison/`&str`
  helper/String-tail helper/`split().map().collect()`/field/Vec index),
  `run3` **639** (9 checks: loop/closure chains/mutated strings/format! chain/
  multiple stripping) — rustc identical (n=0 and n=5) — plus two trap parities
  (`boom1` panic in pattern function before stripping, `boom2` panic in
  receiver call `recv_or_panic(true).trim_end_matches(..)`; rustc true x2, WASM
  2x unreachable).
- **Numbers:** 1070 tests (compile_fail **156**, regressions **712**), selfhost
  **9/9** (`whole` **30,360,076 B**, valid; `selfhost_run_smoke` 29,900,289 B),
  fixpoint **c2 == c3 = 30,365,071 B** (c1 30,365,733; 90.8 s), guest
  **1119/1486 MiB** (reserve 562), browser gz 3.58 MB (big ok, Chrome 159),
  J5 454 / 8,573 ms (max module 46,872 B), J1 1137 tests / 24 suites,
  dashboard 1081 tests, audit 240/240, dist **30,365,733 B** (SHA
  `eb60f0b6…`), gate `--extended` **GATE OK**.

## v2.832 — for loops over rev().take()/skip()

- **Scalar Vec:** `for x in v.iter().rev().take(2)` (`54`), `rev().skip(2)`
  (`321`), `rev().skip(1).take(2)` (`43`), `rev().take(4).skip(1)` (`432`),
  `take(0)` (no iteration), `take(10)` (full reverse `54321`), `skip(9)`
  (empty), `continue`/`break` in `rev().take(...)`, nested `rev().take`
  loops, empty/single-element Vecs.
- **Types/sources:** `Vec<String>` (`rev().take/skip` with lengths/values),
  field `Vec<i32>`, `Vec<i64>`/`Vec<f64>`, chain sources
  `a.iter().chain(b.iter()).rev().take(2)` (`54`) / `rev().skip(1)` (`4321`)
  / `skip(1).take(2)` (`43`) / `take(4).skip(1)` (`432`), empty chains,
  `take(9)`/`skip(9)`/`take(0)` edges.
- **Implementation:** In `check_for_iter` the reject `for-iter:
  'take'/'skip' zusammen mit 'rev' nicht unterstützt` was removed. The
  existing bounds `[st, en)` (skip/take in sequence positions) stay
  unchanged; for `rev && has_bounds` the backward loop runs with start
  `len - 1 - st`, condition `ib >= len - en` and step `-1` (bound-less
  `rev()` stays `len - 1` down to `>= 0`). Chain sources remain supported
  via `for_chain_src`/`pre_loop`. `check_for_iter` 4,792 -> 4,806 (+14
  locals); `lower_iter_collect_chain` 1,707 / `infer_iter_enumerate_agg`
  1,587 / `infer_chain` **14,114** / `infer_methodcall` **13,045** /
  `check_stmt1_expr` **2,787** / `Parser::parse_stmt` 4,247 unchanged. The
  obsolete compile_fail test `chain_rev_mit_take_lehnt_ab` was removed
  (compile_fail **156**, regressions **711**).
- **Boundaries:** `enumerate()` together with `take`/`skip` in for loops
  stays rejected; `map`/`filter` together with `take`/`skip` in for stays
  rejected; `take`/`skip` before `rev` (inside) in for stays open;
  unannotated Vec let; tuple target collect; `match` bodies in option
  adapters; custom-payload option adapters; duration_since guards; String
  patterns trim_matches/trim_end_matches; copied/cloned on str::find/
  chars/Path/split_once; D4 host imports/lazy mount open. Frame top:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.57 MB**); guest **1118/1485 MiB**
  (reserve 563).
- **Regression:** `for_iter_rev_skip_take_rustc_parity`: `run` **131071**
  (17 checks: rev.take/skip/combos, take0/take10/skip9, sums,
  continue/break, nested, empty/single), `run2` **131071** (17 checks:
  chain sources incl. combos/edges, String/field-Vec/i64/f64,
  continue/break, empty chains), `run3` **127** (7 checks: side-effect/
  counter loops, continue/break, nested sums, chain loops) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1` panic in the
  `rev().take(2)` body at first element, `boom2` panic in chain
  `rev().skip(1)` body; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1069 tests (compile_fail **156**, regressions **711**), selfhost
  **9/9** (`whole` **30,340,226 B**, valid; `selfhost_run_smoke` 29,880,439 B),
  fixpoint **c2 == c3 = 30,345,221 B** (c1 30,345,883; 94.3 s), guest
  **1118/1485 MiB** (reserve 563), browser gz 3.57 MB (big ok, Chrome 159),
  J5 454 / 9,573 ms (max module 46,872 B), J1 1136 tests / 24 suites,
  dashboard 1080 tests, audit 240/240, dist **30,345,883 B** (SHA
  `c792e32d…`), gate `--extended` **GATE OK**.

## v2.831 — skip()/take() inside rev() in collect and sum/count

- **Collect:** `skip(1).rev().collect()` (`[5,4,3,2]`),
  `take(2).rev().collect()` (`[2,1]`), `skip(1).take(2).rev()` (`[3,2]`),
  `take(4).skip(1).rev()` (`[4,3,2]`), `map(*2).skip(1).rev()`
  (`[10,8,6,4]`), `map(*2).take(2).rev()` (`[4,2]`),
  `enumerate().map(..).skip(1).rev()` (original indices `[54,43,32,21]`),
  `skip(1).map(*2).rev()`, `take(2).map(*2).rev()`,
  `skip(1).filter(even).rev()` (`[4,2]`), String/field-Vec/`into_iter`
  chains, empty/single-element Vecs; `rev().skip/take` (rev outside) stays.
- **sum/count:** skip1/take2/skip+take/take4-skip1 rev (14/3/5/9; counts
  4/2/2/3), map variants (28/6/150/28), chain `rev().skip/take`
  (10/4/12/3), String sum/count (9/2), i64/f64 (28/3.0), field Vec, empty,
  map sum with closure side effect.
- **Polling/side-effect parity:** `map.skip(1).rev` calls the map closure
  only for `[5,4,3,2]` (skipped prefix is not polled); `map.take(2).rev`
  polls the map closure for all `[5,4,3,2,1]` (suffix is polled like rustc
  but not yielded); `map.skip(1).take(2).rev` logs `5432`;
  `take(4).skip(1).map.rev` logs `432`; `skip(1).rev().map` logs `5432`;
  panic in the map closure on the take suffix traps like rustc (`boom1`),
  likewise panic after skip (`boom2`).
- **Implementation:** the peel loops in `lower_iter_collect_chain` (1,529 ->
  1,707, +178 locals) and `infer_iter_enumerate_agg` (1,393 -> 1,587, +194
  locals) assign stages `kind=5` (skip_rev) / `kind=6` (take_rev) when
  `rev_seen`. Limit expressions are evaluated once in `pre_loop`; bounds
  `lo`/`hi` are computed pipeline-ordered in `pre_loop` (`skip`: `lo +=
  limit`; `take`: `hi = min(hi, lo + limit)` via `TExpr::If` assignment). The
  backward loop starts at `len - 1` and ends at `lo` (the skip prefix is not
  polled, matching rustc); `take_rev` is a guard `j < hi` at its pipeline
  position in the wrapper, so inner stages (map) still poll the suffix while
  outer stages/accumulator are suppressed; `skip_rev` is transparent.
  `base_pre` is flushed before `pre_loop` so the chain length is available
  for bounds. `lower_map_collect` 427 / `infer_iter_flat_map_term` 958 /
  `infer_chain` **14,114** / `infer_methodcall` **13,045** /
  `check_stmt1_expr` **2,787** / `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `for` loops over `rev().take(..)` stay rejected; `filter`
  before `skip/take` under `rev` is not `ExactSize`/not compilable in rustc
  and stays outside; unannotated Vec let; tuple target collect; `match`
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; String patterns trim_matches/trim_end_matches; copied/cloned on
  str::find/chars/Path/split_once; D4 host imports/lazy mount open. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.57 MB**); guest **1118/1485 MiB**
  (reserve 563).
- **Regression:** `vec_iter_rev_inner_skip_take_rustc_parity`: `run`
  **131071** (17 checks: skip/take/skip+take/take4-skip1 rev, map/enumerate/
  filter combos, String/field-Vec/into_iter, empty/single, rev-outside
  baselines), `run2` **8388607** (23 checks: sum/count variants, map sums,
  chain rev skip/take, String, i64/f64, field Vec, empty, side-effect map
  sum), `run3` **127** (7 checks: map closure logs 5432/54321/5432/432 and
  sum/count side effects under skip/take-rev) — rustc identical (n=0 and
  n=5) — plus two trap parities (`boom1` map closure panic on the take
  suffix under `take(2).rev`, `boom2` map closure panic after
  `skip(1).rev`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1069 tests (compile_fail **157**, regressions **710**), selfhost
  **9/9** (`whole` **30,340,254 B**, valid; `selfhost_run_smoke` 29,880,467 B),
  fixpoint **c2 == c3 = 30,345,249 B** (c1 30,345,911; 94.7 s), guest
  **1118/1485 MiB** (reserve 563), browser gz 3.57 MB (big ok, Chrome 159),
  J5 454 / 9,570 ms (max module 46,872 B), J1 1136 tests / 24 suites,
  dashboard 1080 tests, audit 240/240, dist **30,345,911 B** (SHA
  `899db014…`), gate `--extended` **GATE OK**.

## v2.830 — skip()/take() at arbitrary positions in Vec iterator chains

- **Collect with skip/take:** `map(|x| *x * 2).skip(1).collect()`
  (`[4,6,8,10]`), `map.take(2).collect` (`[2,4]`),
  `filter.skip(2)/take(2).map(|x| *x).collect`, `enumerate().skip(1).
  map(|(i, x)| *x + i as i32).collect` (indices stay original:
  `[21,32,43]`), `enumerate().map(..).skip(2)`,
  `map.filter.skip(1).take(2).map(..)` (`[7,9]`), `take(3).map.filter`,
  String/field-Vec/`into_iter` chains, empty/single-element Vecs; `take`
  cuts off inner closure calls (`side==2`), `skip` lets inner closures run
  over all elements (`side==5`), filter+take counts until second match
  (`fs==3`); `take(0)` without inner closure calls.
- **sum/count with skip/take:** `map.filter.map.skip(1).sum()` (`20`) /
  `take(2).sum()` (`16`), chain source `filter.map.skip(2).count` (`2`) /
  `map.filter.take(2).sum` (`14`), `enumerate().skip(1).map(..).sum` (`96`),
  filter+take count/sum (`2`/`53`), numeric sums without map
  (`rev().skip(1).sum()` `10`, `skip(1).sum()` `14`, `take(2).sum()` `3`),
  chain `rev().take(2).sum` (`7`) / `rev().skip(1).sum` (`6`), String
  skip/take sum/count (`12`/`1`), field Vec (`24`), multiple skip/take
  (`14`), empty/take(0) (`0`); side-effect laziness: `map.take(2)` calls 2,
  `filter.take(2)` calls until second match (3), `map.filter.skip.take.map`
  calls 4/4/2, chain map 4.
- **Implementation:** the adapter peel loops in `lower_iter_collect_chain`
  (1,281 -> 1,529, +248 locals) and `infer_iter_enumerate_agg` (1,125 ->
  1,393, +268 locals) treat `skip`/`take` as stages `kind=3/4`: the limit
  expression is evaluated once before the loop (`pre_loop` + limit slot),
  a counter is incremented per arrival in `adm_pre`, the guard is `counter >
  limit` (skip) or `counter <= limit` (take); the wrapper nests every
  stage with `ad_ks >= 2` as an if. Take stages additionally add `counter <
  limit` to the while condition (correct termination, `take(0)` and closure
  laziness). Multiple skip/take stages are possible; skip/take outside rev
  is supported as a stage (`rev().skip(1).sum()`), skip/take inside rev
  breaks out to the existing legacy/`st_mode` paths (e.g.
  `take(2).rev().collect()` stays unchanged). In `infer_iter_enumerate_agg`
  the pending statements from `for_chain_src` (chain construction) are
  collected in `base_pre` and flushed top-level before the loop; the
  non-enumerate restriction for skip/take/rev/chain was removed, numeric
  `sum` without map is allowed (`Ty::is_num(src_t)`). The obsolete
  compile_fail test `chain_rev_sum_mit_take_lehnt_ab` was removed since
  `chain(...).rev().take(1).sum()` is now supported. `lower_map_collect` 427
  / `infer_iter_flat_map_term` 958 / `infer_chain` **14,114** /
  `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `skip()`/`take()` inside `rev` (rev outer relative to
  skip/take, e.g. `skip(1).rev().sum()`) stays legacy/rejected; `for` loops
  over `rev().take(..)` stay rejected; unannotated Vec let; tuple target
  collect; `match` bodies in option adapters; custom-payload option
  adapters; duration_since guards; String patterns trim_matches/
  trim_end_matches; copied/cloned on str::find/chars/Path/split_once; D4
  host imports/lazy mount open. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.57 MB**); guest **1116/1484 MiB** (reserve 564).
- **Regression:** `vec_iter_skip_take_stages_rustc_parity`: `run` **65535**
  (16 checks: collect skip/take after map/filter, enumerate skip/take with
  original indices, skip+take combos, take-before-map/filter, String/field-
  Vec/into_iter, empty/single, closure laziness), `run2` **4194303** (22
  checks: sum/count with skip/take after 3 adapters, chain sources, enumerate
  skip/take, numeric sums without map, chain rev take/skip, String, field
  Vec, multiple skip/take, empty/take(0), side-effect counters), `run3`
  **1023** (10 checks: collect/sum/count side-effect counters and short-
  circuiting under skip/take, chain sources) — rustc identical (n=0 and n=5)
  — plus two trap parities (`boom1` map closure panic before take(2), `boom2`
  filter closure panic before skip(2); rustc true x2, WASM 2x unreachable).
- **Numbers:** 1068 tests (compile_fail **157**, regressions **709**), selfhost
  **9/9** (`whole` **30,318,909 B**, valid; `selfhost_run_smoke` 29,859,122 B),
  fixpoint **c2 == c3 = 30,323,904 B** (c1 30,324,566; 95.1 s), guest
  **1116/1484 MiB** (reserve 564), browser gz 3.57 MB (big ok, Chrome 159),
  J5 454 / 9,463 ms (max module 46,872 B), J1 1135 tests / 24 suites,
  dashboard 1079 tests, audit 240/240, dist **30,324,566 B** (SHA
  `98450013…`), gate `--extended` **GATE OK**.

## v2.829 — Vec iterator adapter chains with more than 2 adapters

- **Collect (non-enumerate):** `v.iter().map(|x| *x * 2).filter(|x| *x >
  4).collect()` (map-before-filter, 2 adapters), `map.filter.map`
  (`[7, 9, 11]`), 4 adapters `map.filter.map.filter` (`[9, 11, 13]`),
  String chains `filter.map(format).filter.map(to_uppercase)`
  (`["<CCC>", "<DDDD>"]`), field `Vec<i32>` 3 adapters.
- **Collect (enumerate):** `v.iter().enumerate().filter(..).map(..).
  filter(..).map(..).collect()` (`[33, 55]`), String
  `enumerate.filter.map(format).filter.map(to_uppercase)` (`["2:CCC",
  "3:DDDD"]`), field `Vec<String>` 3 adapters, `skip(1)/take(4).
  enumerate()...` (`[8,11,14]`/`[6,9,12]`), `map.rev.filter.map`
  (`[11,9,7]`), `enumerate.map.rev.filter.map` (`[55,33,11]`),
  wildcard/shadowing, empty/single-element Vecs.
- **`sum()`/`count()`:** non-enumerate `map.filter` sum/count (`24`/`3`),
  `map.filter.map` (`27`/`3`), 4 adapters `map.filter.map.filter`
  (`33`/`3`); enumerate 4 adapters (`88`/`2`), `skip`/`take` (33/27),
  String 3 adapters (`150`/`3`), `rev` 3 adapters (`99`/`3`), field Vec
  (`27`), i64/f64 (`40`/`40.0`), empty (0/0).
- **Side effects:** map/filter closure counters run with correct counts
  (collect 5/5/3, sum 5/5/3, count 5/5/3); under `rev` the closures run
  backwards (order `54321` for 5 elements, `543210` for enumerate), matching
  rustc.
- **Implementation:** the 2-adapter limit (`ad_k.len() < 2`) was removed in
  `lower_iter_collect_chain` and `infer_iter_enumerate_agg`; adapter metadata
  is collected generically (flat pre-statements `adm_pre` with start/length
  offsets `adm_st`/`adm_ln`, predicates `ad_ps`, kinds `ad_ks`) and a
  wrapper loop builds the map/filter nesting outer-to-inner to arbitrary
  depth. The flat storage avoids the selfhost limit on `Vec<Vec<TStmt>>`
  indexing in vec initialisation. `lower_iter_collect_chain` (1,285 ->
  1,281, -4 locals) now also handles non-enumerate adapter chains (formerly
  legacy path); the diagnostic `filter-collect mit anderem elementtyp` is
  preserved for filter without map. `infer_iter_enumerate_agg` (1,116 ->
  1,125, +9 locals) additionally takes non-enumerate chains with plain base
  without skip/take/rev/chain sources (such sources stay on legacy paths).
  `lower_map_collect` 427 / `infer_iter_flat_map_term` 958 / `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** non-enumerate `sum`/`count` with `skip`/`take`/`rev`/
  `chain` sources use legacy paths (2-adapter limit there); unannotated Vec
  let; tuple target collect; `match` bodies in option adapters;
  custom-payload option adapters; duration_since guards; String patterns
  trim_matches/trim_end_matches; copied/cloned on str::find/chars/Path/
  split_once; D4 host imports/lazy mount open. Frame top: `FnCx::infer_chain`
  **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.56 MB**); guest **1115/1482 MiB**
  (reserve 566).
- **Regression:** `vec_iter_many_adapters_rustc_parity`: `run` **32767**
  (15 checks: 2/3/4-adapter collect non-enumerate and enumerate, String
  targets, map-before-filter, skip/take, rev/double combinations, field Vec
  i32/String, empty/single, shadowing), `run2` **131071** (17 checks:
  sum/count 2/3/4-adapter non-enumerate and enumerate, skip/take, String,
  rev, field Vec, i64/f64, empty), `run3` **1023** (10 checks: side-effect
  counts collect/sum/count, backward closure order under rev for
  non-enumerate and enumerate) — rustc identical (n=0 and n=5) — plus two
  trap parities (`boom1` third map closure panic, `boom2` middle filter
  closure panic; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1068 tests, selfhost **9/9** (`whole` **30,283,824 B**, valid;
  `selfhost_run_smoke` 29,824,037 B), fixpoint **c2 == c3 = 30,288,819 B**
  (c1 30,289,481; 101.7 s), guest **1115/1482 MiB** (reserve 566), browser gz
  3.56 MB (big ok, Chrome 159), J5 454 / 10,689 ms (max module 46,872 B),
  J1 1135 tests / 24 suites, dashboard 1079 tests, audit 240/240, dist
  **30,289,481 B** (SHA `0124fdab…`), gate `--extended` **GATE OK**.

## v2.828 — rev() between Vec iterator adapters in collect and sum/count

- **Collect with interleaved rev:** `v.iter().enumerate().filter(|(i, x)|
  **x > 15).rev().map(|(i, x)| *x + i as i32).collect()` (order reversed,
  indices original: `[43, 32, 21]`), `enumerate().map(|(i, x)| *x + i as
  i32).rev().filter(|y| *y > 21).collect()` (`[43, 32]`), wildcard
  `|(_, x)|`; non-enumerate `v.iter().filter(|x| **x > 15).rev().map(|x|
  *x * 2).collect()` (`[80, 60, 40]`); `skip(1)/take(2)` + filter + rev +
  map; double rev `enumerate().rev().map(..).rev().collect()` (forward,
  `[10, 21, 32, 43]`); empty/single Vecs.
- **String/field Vec:** `sv.iter().enumerate().filter(|(i, x)| x.len() >
  1).rev().map(|(i, x)| format!("{}:{}", i, x)).collect()` (`["1:cde",
  "0:ab"]`), `map(to_uppercase)` (`["CDE", "AB"]`), `map(len+i)` ->
  `Vec<i32>`; field `Vec<String>`/`Vec<i32>` with filter/rev/map; closure
  shadowing (`let i = 100`).
- **`sum()`/`count()`:** `enumerate().filter(..).rev().map(..).sum()/count()`,
  `enumerate().map(..).rev().filter(..).sum()/count()`,
  `enumerate().filter(..).rev().count()`, `rev().map(..).rev().sum()`,
  `skip(1)/take(2)` + filter + rev + map + sum, i64/f64 sums, `Vec<String>`
  filter-rev-map sum/count.
- **Side effects:** filter/map closures run backwards under rev (filter
  order 4,3,2,1; map order 3,2,1; `map().rev().filter()` order 3,2,1,0);
  `count()` still runs the map closure for every filtered element (filter
  4x, map 3x), matching rustc.
- **Implementation:** The adapter peel loop in `lower_iter_collect_chain`
  (1,292 -> 1,285, -7 locals) and `infer_iter_enumerate_agg` (1,122 ->
  1,116, -6 locals) now also peels `rev` layers and toggles `outer_rev =
  !outer_rev`; the separate mid-rev blocks were removed. Thus rev layers at
  any position between the (max. 2) adapters are captured and executed as a
  backward index loop with original indices (`j` or `j - kslot` for skip).
  `lower_map_collect` 427 / `infer_iter_flat_map_term` 958 / `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** more than 2 adapters open; unannotated Vec let; tuple
  target collect; `match` bodies in option adapters; custom-payload option
  adapters; duration_since guards; String patterns trim_matches/
  trim_end_matches; copied/cloned on str::find/chars/Path/split_once; D4
  host imports/lazy mount open. Note: `sum` over `enumerate().filter(..)`
  without map is not a valid rustc case (tuple item has no `Sum`);
  `format!("{}", char)` yields the numeric value in the subset. Frame top:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.56 MB**); guest **1115/1482 MiB**
  (reserve 566).
- **Regression:** `iter_rev_between_adapters_rustc_parity`: `run` **131071**
  (17 checks: enumerate-filter-rev-map, map-rev-filter, non-enumerate
  filter-rev-map, wildcard, skip/take combos, double rev, shadowing, String
  format/to_uppercase/len+i, field Vec String/i32, empty/single), `run2`
  **32767** (15 checks: sum/count filter-rev-map, count filter-rev,
  map-rev-filter sum/count, skip/take, double-rev sum, i64/f64, String
  sum/count, map-rev-filter count, empty sum/count), `run3` **2047**
  (11 checks: filter/map side-effect orders backwards, map-rev-filter
  order, count with filter/map counters, non-enumerate filter-rev-map with
  side-effect order) — rustc identical (n=0 and n=5) — plus two trap
  parities (`boom1` filter closure panic at *i==2 under rev, `boom2` map
  closure panic at i==1 under filter-rev-map; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1067 tests, selfhost **9/9** (`whole` **30,278,149 B**, valid;
  `selfhost_run_smoke` 29,818,362 B), fixpoint **c2 == c3 = 30,283,144 B**
  (c1 30,283,806; 102.3 s), guest **1115/1482 MiB** (reserve 566), browser gz
  3.56 MB (big ok, Chrome 159), J5 454 / 9,791 ms (max module 46,872 B),
  J1 1134 tests / 24 suites, dashboard 1078 tests, audit 240/240, dist
  **30,283,806 B** (SHA `51091be2…`), gate `--extended` **GATE OK**.

## v2.827 — Vec<String> enumerate().map(..).collect() with String target

- **String target collections:** `let w: Vec<String> =
  v.iter().enumerate().map(|(i, x)| format!("{}:{}", i, x)).collect()`,
  `map(|(i, x)| x.to_uppercase())`, `map(|(i, x)| x.as_str().to_string())`,
  `map(|(i, x)| x.clone())`; empty and single-element Vecs.
- **Filter/map combos:** `enumerate().filter(|(i, x)| x.len() > 1).map(|(i,
  x)| format!(..)).collect()`, `enumerate().map(|(i, x)| x.to_uppercase()).
  filter(|s| s.starts_with("C")).collect()`, `filter(|(i, x)| x.len() > 2).
  map(|(i, x)| x.clone()).collect()`, `map(clone).filter(|s|
  s.starts_with("f")).collect()`.
- **Target type changes:** `Vec<i32>` source `enumerate().map(|(i, x)|
  format!("{}", i, x))` (String target) with trailing filter, `Vec<String>`
  source `enumerate().map(|(i, x)| x.len() as i32 + i as i32).collect::<
  Vec<i32>>()`.
- **`rev`/`skip`/`take`:** `enumerate().rev().map(format).collect()`,
  `rev().enumerate().map(format).collect()` (indices = iteration order),
  `skip(1).enumerate()`, `take(2).enumerate()`, `skip(1).enumerate().rev()`,
  `take(2).enumerate().rev()`, `enumerate().rev().filter(..).map(format)`.
- **Field Vec:** `st.xs.iter().enumerate().map(|(i, x)| format!("{}:{}", i,
  x)).collect()` on struct-field `Vec<String>`, also `st.ys` (`Vec<i32>`)
  with `format!` target and field `Vec<String>` with filter/map.
- **Wildcard/shadowing:** `|(_, x)| format!("[{}]", x)`, `let i: i32 =
  100; ...map(|(i, x)| format!(..))` (outer i stays 100).
- **Implementation:** In `lower_iter_collect_chain` (1,257 -> 1,292, +35
  locals) the `if src_str { return Ok(false); }` reject in the `has_map` loop
  and in the map/filter arms is removed; closure binding uses
  `env_define_multi(pn, val_slot, vec![Ty::I32, Ty::I32], false,
  CompositeId::Str)` when `val_is_str` (unbind only when bound), after the
  first map `val_is_str=false` (scalar result, single parameter afterwards);
  additionally `base_ok` accepts `FieldMethodCall { method: iter/into_iter }`
  for field Vec sources. `infer_iter_enumerate_agg` 1,122 /
  `lower_map_collect` 427 / `infer_iter_flat_map_term` 958 / `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `enumerate().filter(..).rev().map(..)` (filter before rev)
  open; more than 2 adapters open; sum/count over `enumerate().filter(..)`
  without map open; unannotated Vec let; tuple target collect; `match`
  bodies in option adapters; custom-payload option adapters; duration_since
  guards; String patterns trim_matches/trim_end_matches; copied/cloned on
  str::find/chars/Path/split_once; D4 host imports/lazy mount open. Note:
  `format!("{}", c)` for `char` yields the numeric value in the subset
  (oracle uses `*c as i32`). Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.56 MB**); guest **1115/1482 MiB** (reserve 566).
- **Regression:** `vec_string_enumerate_collect_rustc_parity`: `run`
  **32767** (15 checks: format/to_uppercase/filter+map/map+filter/
  as_str-to_string/clone/map-to-Vec<i32>/shadowing/wildcard/empty/single/
  field-Vec-String/field-Vec-i32/field-Vec-format), `run2` **1023** (10 checks:
  enumerate-rev, rev-enumerate, skip/take, map-filter, rev-filter-map,
  skip/take-rev, map-filter-Vec<i32>, map-clone-filter), `run3` **511**
  (9 checks: Vec<i32>-map-format-filter, enumerate-rev-format,
  index-filter-format, format-len-index, char-map-format via `*c as i32`,
  side-effect counters in map/filter under collect) — rustc identical
  (n=0 and n=5) — plus two trap parities (`boom1` map closure panic at i==1
  under collect, `boom2` filter closure panic at *i==1 under collect; rustc
  true x2, WASM 2x unreachable).
- **Numbers:** 1066 tests, selfhost **9/9** (`whole` **30,278,243 B**, valid;
  `selfhost_run_smoke` 29,818,456 B), fixpoint **c2 == c3 = 30,283,238 B**
  (c1 30,283,900; 95.2 s), guest **1115/1482 MiB** (reserve 566), browser gz
  3.56 MB (big ok, Chrome 159), J5 454 / 9,847 ms (max module 46,872 B),
  J1 1133 tests / 24 suites, dashboard 1077 tests, audit 240/240, dist
  **30,283,900 B** (SHA `04808b19…`), gate `--extended` **GATE OK**.

## v2.826 — Vec<String> enumerate().sum/count with String elements

- **`sum()`:** `v.iter().enumerate().map(|(i, x)| x.len() as i32 + i as i32).sum()`
  (i32), `x.len() as i64 * 10 + i as i64` (i64), `x.len() as f64 + i as f64`
  (f64), `|(_, x)| x.len() as i32` wildcard, closure shadowing (`let i =
  100`), empty/single Vecs, struct-field `Vec<String>` sums.
- **Filter/map combos:** `enumerate().filter(|(i, x)| x.len() > 1).map(|(i,
  x)| x.len() as i32 + i as i32).sum()`, `filter(|(_, x)|
  x.starts_with("c"))`, `filter(|(i, _)| *i % 2 == 0)`.
- **`count()`:** `enumerate().map(|(i, x)| x.len() + i).count()`,
  `enumerate().filter(|(i, x)| x.len() > 1).count()`,
  `enumerate().map(..).filter(|y| *y > 2).count()` (usize/cast), map/filter
  closure side effects matching rustc.
- **`rev`/`skip`/`take`:** `enumerate().rev().map(..).sum()/count()`,
  `rev().enumerate().map(..).sum()`, `skip(1)/take(2).enumerate().map(..).sum()`,
  `enumerate().rev().filter(|(i, x)| x.len() > 1).map(..).sum()`,
  `skip/take().enumerate().rev().map(..).sum()`.
- **Implementation:** `infer_iter_enumerate_agg` (1,056 -> 1,122, +66 locals)
  accepts `VecElem::Scalar(Ty::Str)` (`src_str`), loads the element into two
  slots (`Load` off 0/4, `Ty::Str`), tracks `val_is_str`, and binds the
  element parameter `pn` in map and filter closures via `env_define_multi(pn,
  val_slot, [I32, I32], false, CompositeId::Str)`; after the first map
  `val_is_str=false` (scalar result). `infer_iter_flat_map_term` 958 /
  `infer_chain` **14,114** / `infer_methodcall` **13,045** /
  `check_stmt1_expr` **2,787** / `Parser::parse_stmt` 4,247; also
  `lower_iter_collect_chain` 1,257 / `infer_iter_sum` 361 /
  `lower_map_collect` 427 unchanged.
- **Boundaries:** `enumerate().filter(..).rev().map(..)` open; more than 2
  adapters open; `Vec<String>` `enumerate().map(|..| format!(..)).collect()`
  (map to String target) open; `sum` over `enumerate().filter(..)` without
  map open; unannotated Vec let; tuple target collect; `match` bodies in
  option adapters; D4 host imports/lazy mount open. Frame top:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.56 MB**); guest **1115/1482 MiB**
  (reserve 566).
- **Regression:** `vec_string_enumerate_sum_count_rustc_parity`: `run`
  **65535** (16 checks: i32/i64/f64 sums, filter+map, index filter, wildcard,
  starts_with filter, shadowing, count map/filter/map+filter, empty/single,
  field Vec sums/rev-sum), `run2` **511** (9 checks: enumerate-rev-map sum,
  rev-enumerate sum, skip/take sum, rev-filter-map sum/count, skip/take-rev
  sum, map-count), `run3` **127** (6 checks: side-effect counters map count/
  filter-map sum, starts_with filter, map-filter count, i64 sum) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1` map closure panic
  at i==1 under sum, `boom2` filter closure panic at *i==1 under count;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1065 tests, selfhost **9/9** (`whole` **30,276,735 B**, valid;
  `selfhost_run_smoke` 29,816,948 B), fixpoint **c2 == c3 = 30,281,730 B**
  (c1 30,282,392; 97.6 s), guest **1115/1482 MiB** (reserve 566), browser gz
  3.56 MB (big ok, Chrome 159), J5 454 / 9,774 ms (max module 46,872 B),
  J1 1132 tests / 24 suites, dashboard 1076 tests, audit 240/240, dist
  **30,282,392 B** (SHA `858cd2f5…`), gate `--extended` **GATE OK**.

## v2.825 — Vec iterator enumerate().map/filter().sum/count

- **`sum()`:** `v.iter().enumerate().map(|(i, x)| *x + i as i32).sum()`
  (i32; `v=[10,20,30]` -> 63), `map(|(i, x)| *x as i64 * 10 + i as i64).sum()`
  (i64), `*x as f64 + i as f64` (f64), `|(_, x)|` wildcard, closure
  shadowing (`let i = 100`), empty/single Vecs.
- **Filter/map combos (sum):** `enumerate().filter(|(i, x)| *i % 2 == 0 &&
  **x > 10).map(|(i, x)| *x + i as i32).sum()`,
  `enumerate().map(|(i, x)| *x * 10 + i as i32).filter(|y| *y > 150).sum()`.
- **`count()`:** `enumerate().map(|(i, x)| ..).count()` (`usize`/cast),
  `enumerate().filter(..).map(..).count()`,
  `enumerate().map(..).filter(..).count()`; map/filter closure side effects
  match rustc (map `count` runs the map closure, filter closure once per
  element).
- **`rev`/`skip`/`take`:** `enumerate().rev().map(..).sum()/count()`,
  `rev().enumerate().map(..).sum()`, `enumerate().map(..).rev().sum()`,
  `enumerate().rev().filter().map().sum()`, `map().filter().rev().sum()`,
  `skip(1)/take(2).enumerate().map().sum()`,
  `skip/take().enumerate().rev().map().sum()`.
- **Implementation:** new helper `infer_iter_enumerate_agg(rast, ctx,
  eag_out) -> Result<bool, TError>` (1,056 locals) parses the chain (outer
  rev, up to 2 adapters, mid rev, enumerate, skip/take, inner rev, base via
  `analyze_iter_base`/`for_chain_src`), binds adapter closures with
  `item_is_tuple` tracking (`(i, x)` until the first map, then single
  parameter; `enum_idx_slot` = `j` or `j - kslot` for skip), builds filter
  ifs inside-out, runs `acc += val` (sum, type from last map result,
  numeric) or `acc += 1` (count, I32) and uses the existing outer_rev loop
  (j backwards). Wiring: the hook sits at the start of
  `infer_iter_flat_map_term` (953 -> 958, +5 locals), which is called from
  exactly two places (sum/count), and writes via out parameter; this keeps
  `FnCx::infer_chain` at exactly **14,114** locals. `infer_iter_sum` 361 /
  `lower_iter_collect_chain` 1,257 / `lower_map_collect` 427 unchanged; top
  frames `infer_chain` **14,114** / `infer_methodcall` **13,045** /
  `check_stmt1_expr` **2,787** / `Parser::parse_stmt` 4,247.
- **Boundaries:** more than 2 adapters open; `enumerate().filter(..).rev().
  map(..)` open; sum/count on `Vec<String>` enumerate (`|(i, s)| s.len()`
  base) open (scalar elements); `.sum()` on `enumerate().filter(..)` without
  map open; unannotated Vec let; tuple target collect; `match` bodies in
  option adapters; D4 host imports/lazy mount open. Frame top:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.56 MB**); guest **1115/1482 MiB**
  (reserve 566).
- **Regression:** `vec_iter_enumerate_sum_count_rustc_parity`: `run` **8191**
  (13 checks: i32/i64/f64 sums, filter+map sum, map+filter sum, wildcard,
  shadowing, count usize, filter count, empty/single sum+count), `run2`
  **1023** (10 checks: enumerate-rev-map sum, rev-enumerate sum, map-rev sum,
  skip1/take2 sum, rev-filter-map sum, map-filter-rev sum, rev count,
  skip1-rev sum, take2-rev sum), `run3` **255** (7 checks: side-effect
  counters map count + filter count, filter+map sum, i64 sum, map+filter
  count, conditional filter sum) — rustc identical (n=0 and n=5) — plus two
  trap parities (`boom1` map closure panic at i==1 under sum, `boom2` filter
  closure panic at *i==1 under count; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1064 tests, selfhost **9/9** (`whole` **30,271,336 B**, valid;
  `selfhost_run_smoke` 29,811,549 B), fixpoint **c2 == c3 = 30,276,331 B**
  (c1 30,276,993; 105.8 s), guest **1115/1482 MiB** (reserve 566), browser gz
  3.56 MB (big ok, Chrome 159), J5 454 / 9,692 ms (max module 46,872 B),
  J1 1131 tests / 24 suites, dashboard 1075 tests, audit 240/240, dist
  **30,276,993 B** (SHA `321038c2…`), gate `--extended` **GATE OK**.

## v2.824 — Vec iterator enumerate().rev() collect

- **`iter().enumerate().rev().map().collect()`:** `v.iter().enumerate().
  rev().map(|(i, x)| *x + i as i32).collect()` (order reversed, indices stay
  original: `[10,20,30]` -> `[32,21,10]`), `*x * 10 + i`, `|(_, x)|`
  wildcard, `Vec<i64>` target, closure shadowing (`let i = 100`), empty and
  single-element Vecs.
- **Filter/maps:** `enumerate().rev().filter(|(i, x)| **x > 15).map(|(i, x)|
  *x + i as i32)`, `enumerate().rev().map(..).filter(|y| ..)` (single
  parameter after map).
- **`skip`/`take`/`rev` combinations:** `skip(1).enumerate().rev().map(..)`,
  `take(2).enumerate().rev().map(..)` (index `j - kslot` for skip, `j` for
  take, both with `outer_rev`), `iter().rev().enumerate().rev().map(..)`,
  `iter().enumerate().rev().filter(..).map(..)`.
- **Implementation:** In `lower_iter_collect_chain` (1,231 -> 1,257, +26
  locals) an additional `Chain { method: rev }` layer over `enumerate` is
  peeled after adapter peeling (`mid_rev_out` -> `outer_rev = true`,
  `r0 = recv`); then the existing enumerate detection, skip/take, inner_rev
  and outer_rev loop (j backwards, index j or j-kslot) run — indices stay
  original, output order is reversed. `lower_map_collect` 427 /
  `lower_iter_collect_step` 822 unchanged; top `infer_chain` **14,114** /
  `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247.
- **Boundaries:** `enumerate().filter(..).rev().map(..)` (filter before rev,
  then map) remains open; more than 2 adapters open; `.sum()`/`.count()`
  directly after `enumerate().map(..)` open; unannotated Vec let; tuple
  target collect; `match` bodies in option adapters; D4 host imports/lazy
  mount open. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.55 MB**); guest **1112/1478 MiB** (reserve 570).
- **Regression:** `vec_iter_enumerate_rev_collect_rustc_parity`: `run`
  **255** (8 checks: rev+enumerate+map compare, `*x*10+i`, rev+filter+map,
  rev+map+filter, wildcard, i64, shadowing i with unchanged outer i),
  `run2` **91** (6 checks: skip+enumerate+rev+map, take+enumerate+rev+map,
  rev+enumerate+rev+map, empty Vec, single Vec, enumerate+rev+filter with
  index condition), `run3` **3** (2 checks: enumerate+rev+filter+map with
  condition, rev+enumerate+rev+map) — rustc identical (n=0 and n=5) — plus
  two trap parities (`boom1` map closure panic at i==0 under rev, `boom2`
  filter closure panic at *i==0 under rev; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1063 tests, selfhost **9/9** (`whole` **30,192,790 B**, valid;
  `selfhost_run_smoke` 29,733,003 B), fixpoint **c2 == c3 = 30,197,785 B**
  (c1 30,198,447; 99.3 s), guest **1112/1478 MiB** (reserve 570), browser gz
  3.55 MB (big ok, Chrome 159), J5 454 / 9,697 ms (max module 46,872 B),
  J1 1130 tests / 24 suites, dashboard 1074 tests, audit 240/240, dist
  **30,198,447 B** (SHA `616d8b58…`), gate `--extended` **GATE OK**.

## v2.823 — Vec iterator enumerate() with map/filter().collect()

- **`enumerate().map().collect()`:** `let w: Vec<i32> =
  v.iter().enumerate().map(|(i, x)| *x + i as i32).collect()`,
  `*x * 10 + i as i32`; target types `Vec<i32>`, `Vec<i64>`, `Vec<bool>`
  (`(*x + i as i32) % 2 == 0`), `Vec<String>` (`format!("{}:{}", i, x)`);
  empty and single-element Vecs; index is usize/i32 (`i as i32` or direct
  arithmetic/comparison).
- **`enumerate().filter().map()`:** `v.iter().enumerate().filter(|(i, x)|
  *i % 2 == 0 && **x > 10).map(|(i, x)| *x + i as i32).collect()` (both
  closures receive `(i, x)`); **filter after map:** `v.iter().enumerate().
  map(|(i, x)| *x + i as i32).filter(|y| *y > 21).collect()` (after the
  first map the item is scalar, filters/maps after it take one parameter;
  max. 2 adapters).
- **Wildcard/shadowing:** `|(_, x)|` (index discarded), `let i: i32 = 100;
  ...map(|(i, x)| i as i32 + *x)` (closure parameter shadows, outer i stays
  100).
- **`skip`/`take`/`rev`:** `iter().skip(1).enumerate()` (index restarts at
  0 for the first remaining element), `iter().take(2).enumerate()`,
  `iter().rev().enumerate()` (index = iteration order 0..),
  `iter().enumerate().map(..).rev().collect()` (indices stay original,
  order reversed), `iter().rev().skip(1).enumerate()`,
  `iter().rev().take(2).enumerate()`.
- **Implementation:** In `lower_iter_collect_chain` (1,147 -> 1,231, +84
  locals) an `enumerate` chain layer is detected after adapter peeling
  (`has_enumerate`, then `r0 = recv`), the early-exit condition becomes
  `!outer_rev && !inner_rev && st_mode == 0 && !has_enumerate`, and an
  `item_is_tuple` flag is tracked: while true (before the first map) the
  adapter closures require `cp.tuple && cp.params.len() == 2` with `(i, x)`
  binding (index slot `enum_idx_slot` from `j` or `j - kslot` for skip;
  `loads` extended), `filter` leaves the flag unchanged and the first `map`
  sets it to false (single parameter afterwards as before). Parser/
  `closure_parts` already supported tuple closures; no frame changes outside
  `lower_iter_collect_chain` (`lower_map_collect` 427,
  `lower_iter_collect_step` 822 unchanged, top `infer_chain` 14,114 /
  `infer_methodcall` 13,045 / `check_stmt1_expr` 2,787 / `Parser::parse_stmt`
  4,247).
- **Boundaries:** more than 2 adapters (`enumerate().map().filter().map()`)
  remain open (existing 2-adapter limit); `rev` between `enumerate` and the
  next adapter (`iter().enumerate().rev().map(..)`) open; `.sum()` directly
  after `enumerate().map(..)` open; unannotated `Vec` collect (`let w =
  ...collect()`) still requires an annotation; `enumerate().collect()` on a
  tuple target open; `match` bodies in option adapters open; D4 host
  imports/lazy mount open. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.55 MB**); guest **1112/1478 MiB** (reserve 570).
- **Regression:** `vec_iter_enumerate_collect_rustc_parity`: `run` **4095**
  (12 checks: enumerate map i32 compare/len/index, `*x*10+i`,
  filter+map tuple, map+filter single, i64 wildcard, bool dest, shadowing i,
  empty/single Vec), `run2` **255** (8 checks: skip/take before enumerate,
  inner rev+enumerate, outer enumerate+map+rev, rev+skip/take+enumerate,
  filter with `*i`, map+filter, `Vec<char>` collect), `run3` **7** (3 checks:
  filter-map with index condition, sum, empty Vec collect) — rustc identical
  (n=0 and n=5) — plus two trap parities (`boom1` map closure panic at i==1,
  `boom2` filter closure panic at *i==1; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1062 tests, selfhost **9/9** (`whole` **30,191,688 B**, valid;
  `selfhost_run_smoke` 29,731,901 B), fixpoint **c2 == c3 = 30,196,683 B**
  (c1 30,197,345; 104.3 s), guest **1112/1478 MiB** (reserve 570), browser gz
  3.55 MB (big ok, Chrome 159), J5 454 / 10,745 ms (max module 46,872 B),
  J1 1129 tests / 24 suites, dashboard 1073 tests, audit 240/240, dist
  **30,197,345 B** (SHA `03c6393a…`), gate `--extended` **GATE OK**.

## v2.822 — Option copied/cloned on Vec/field/map lookups

- **Scalar lookups:** `v.first().copied() == Some(5)`, `v.last().copied()`,
  `v.get(i).copied()`, empty/missing source `== None`; `VecDeque`/
  `LinkedList` (`front/back`), struct-field `Vec<T>` (`s.xs.first().copied()`,
  `s.xs.pop().copied()`), `HashMap<String, i32>::get().copied()`; types
  i32/i64/f64/bool, terminals `.unwrap()/.unwrap_or(..)/.unwrap_or_default()/
  .expect(..)`, `.is_some()/.is_none()/.is_some_and(..)`.
- **String lookups:** `sv.first().cloned() == Some(String::from("ab"))`,
  `.last()/get(0).cloned()`, empty source `== None`, `.unwrap() == "ab"`,
  `.map(|x| x.to_uppercase())`, `.filter(|x| x.len() == 2)`,
  `.is_some_and(..)`, `.or(Some(..))`; struct-field `Vec<String>` cloned;
  `HashMap<String,String>::get().cloned()`.
- **`Option<&T>` locals:** `let o = v.first(); o.copied() == Some(5)`,
  `o.cloned() == Some(5)`, `o.copied().is_some()`, `.unwrap()`,
  `.map(|x| x * 3)`, `.filter(|x| *x > 4)`; `let pstr = sv.first();
  pstr.cloned() == Some(String::from("q"))`, `if let Some(s) =
  pstr.cloned()`.
- **Lets/if-let:** annotated and unannotated (`let a = v.first().copied()`,
  `let b: Option<i32> = v.last().copied()`, `let c = sv.first().cloned()`,
  `let d: Option<String> = sv.last().cloned()`), `if let Some(x) =
  v.first().copied()`, `if let Some(s) = sv.first().cloned()`, also
  field/HashMap/VecDeque lookups.
- **Combinations:** `v.first().copied().filter(|x| *x > 4)`,
  `.map(|x| x * 2)`, `.or(Some(9))`,
  `.and_then(|x| if x > 4 { Some(x * 2) } else { None })`,
  `v.first().copied().map(|x| x + 1).filter(|x| *x > 5)`; closure shadowing
  and lazy behavior (`get(9).copied().and_then(..)` does not run the closure,
  `first().copied().filter(..)` does).
- **Superset note:** rustc rejects `v.pop().copied()` (pop returns owned
  `Option<T>`); the subset accepts it as identity (the oracle test uses
  rustc-valid forms).
- **Implementation:** `is_scalar_opt_lookup_expr(rc)` (132 locals) recognises
  scalar option lookups (Vec/VecDeque/LinkedList first/last/get/front/back/
  pop*, field-Vec lookups, `__opt_*` scalar locals, recursive adapter/
  copied/cloned). `is_scalar_opt_adapter_expr` (103 -> 98, -5) uses it for
  chain adapters and recognises chain/method-call `copied`/`cloned` on
  scalar options. `opt_method_temp` (1,597 -> 1,645, +48) treats
  `Chain { method: copied/cloned }` as `opt_method_temp(recv)` and
  `MethodCall { var, method: copied/cloned }` on scalar `__opt_*` locals as
  slot identity (tag/val/type). String options: `str_opt_chain_src` (399 ->
  403, +4) recognises cloned/copied on string option sources,
  `opt_str_chain_parts` (6,007 -> 6,060, +53) passes them through as
  identity (covers Vec<String>/field-Vec/HashMap<String,String>/
  Option<&String> locals). `try_let_scalar_opt_temp` (161 -> 234, +73)
  recognises copied/cloned chains and method calls on scalar option
  lookups/locals, `check_let_unnannotated` (2,638 -> 2,654, +16) routes
  chain/method-call copied/cloned there, `check_let_opt` (2,445 -> 2,457,
  +12) sets `tr_hit` for copied/cloned, `check_stmt` (876 -> 880, +4) adds
  copied/cloned to the if-let `is_tp` dispatch. Top frames `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `copied()`/`cloned()` on other option sources (`str::find`
  Option<usize>, `chars().next()`, Path parts, `split_once`) remain open
  (compare/if-let directly there); `match` bodies in option adapters open;
  custom/struct/enum payload adapters open; `or_else` cannot change payload
  type (Rust); guards on `match duration_since` remain rejected; String
  patterns for `trim_matches`/`trim_end_matches` remain a rustc-1.100
  limitation. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.55 MB**); guest **1112/1478 MiB** (reserve 570).
- **Regression:** `vec_option_copied_cloned_rustc_parity`: `run` **33554431**
  (25 checks: Vec<i32> first/last/get copied compare/None/unwrap/map/filter/
  is_some_and/or/and_then/if-let/else, annotated+unannotated let, i64/f64/
  bool, unwrap_or/unwrap_or_default, field Vec first/last), `run2` **1048575**
  (21 checks: Vec<String> cloned compare/None/unwrap/map/filter/is_some_and/
  or/if-let, let, empty source, field Vec<String> cloned, HashMap<String,
  String>::get cloned, HashMap<String,i32>::get copied, map-len), `run3`
  **16777215** (25 checks: VecDeque/LinkedList front/back, Option<&i32> local
  copied/cloned/is_some/unwrap/map/filter/let, closure shadowing, lazy
  side-effect counters for copied.and_then/filter, Option<&String> local
  cloned, Vec<String> first cloned if-let, field Vec copied if-let) — rustc
  identical (n=0 and n=5) — plus two trap parities (`boom1`
  `v.get(9).copied().unwrap()` traps; `boom2`
  `v.first().copied().map(|x| { panic!("copiedmap"); x }).unwrap()` —
  closure traps; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1061 tests, selfhost **9/9** (`whole` **30,180,832 B**, valid;
  `selfhost_run_smoke` 29,721,045 B), fixpoint **c2 == c3 = 30,185,827 B**
  (c1 30,186,489; 80.4 s), guest **1112/1478 MiB** (reserve 570), browser gz
  3.55 MB (big ok, Chrome 159), J5 454 / 8,294 ms (max module 46,872 B),
  J1 1128 tests / 24 suites, dashboard 1072 tests, audit 240/240, dist
  **30,186,489 B** (SHA `25354dda…`), gate `--extended` **GATE OK**.

## v2.821 — Option-valued if bodies in option adapters

- **`and_then` with if body (scalar):** `o.and_then(|x| if x.len() > 1 {
  Some(x.len() as i32) } else { None }) == Some(2)` on `Option<String>`
  locals, `s.strip_prefix("he").and_then(|x| if x.len() > 2 { Some(x.len()
  as i32) } else { None }) == Some(3)` and `== None`; `Some(1i32)`/
  `Some(1i64)`/`Some(true)`/`Some(2.0)`; branches with leading statements
  (`{ let t = x.len() as i32; Some(t * 2) }`); nested `if`; `Option<i32>`
  local `o.and_then(|v| if v > 1 { Some(v * 10) } else { None })`;
  `Option<&str>` locals.
- **`or_else` with if body:** `None.or_else(|| if n > 0 { Some(1) } else {
  Some(2) }) == Some(2)` (scalar), `None.or_else(|| if n == 0 {
  Some(String::from("q")) } else { None }) == Some(String::from("q"))`
  (string), also with leading statements in a branch.
- **if in String branches:** `o.and_then(|x| if x.len() > 1 {
  Some(x.to_uppercase()) } else { None }) == Some(String::from("HI"))`,
  `o.or_else(|| if n == 0 { Some(String::from("a")) } else {
  Some(String::from("b")) }) == Some(String::from("k"))`.
- **Combinations:** `.and_then(|x| if ..).filter(|k| *k > 2).map(|k| k * 10)`,
  `.is_some()`, `.unwrap()`, `.is_none()`, `.is_some_and(..)`, `.unwrap_or(99)`,
  annotated/unannotated lets, `if let Some(k)`.
- **Lazy/shadowing:** the `and_then` if closure runs only on `Some` (on None
  neither condition nor branch statements run; side-effect counters in the
  oracle), `or_else` only on None; closure parameter shadowing (`let x: i32 =
  100; o.and_then(|x| if ... )`, outer x unchanged).
- **Preserved:** all v2.817–v2.820 adapters (string-option filter/or/and/xor/
  or_else/and_then, scalar/String map, scalar/String and_then, Path and_then),
  scalar `Option<i32>` local map/filter/or_else with if body.
- **Implementation:** `opt_if_temp(cond, then_block, else_block, expected,
  tag, val, ty)` (475 locals) handles `Expr::If` in `opt_materialize_scalar`:
  condition via `infer_id(_, Some(Ty::Bool))`, branch tails from `Stmt::Tail`,
  leading statements per branch via `block_stmts` inside `env_mark`/
  `env_restore`, recursive `opt_materialize_scalar` for the then tail (with
  `expected`) and else tail (with `Some(tty)`); requires equal branch types
  and `scalar_opt_ty`, allocates result slots and emits `If` void (branch
  pending separated, result tag/value copy). `opt_materialize_scalar` (408 ->
  426, +18) dispatches the `If` arm (else required). `option_field_values`
  (1,008 -> 1,069, +61) has an `If` arm: `option_slot_types`,
  `option_if_assign(value, temp, elem, pname, ctx)` and `FieldGet` returns
  (covers `option_closure_make` for scalar option locals with if body).
  `str_opt_if_parts` (644) handles `Expr::If` in `str_opt_arg_parts`
  (tag/ptr/len): condition, branch tails, `block_stmts` per branch inside env
  scope, recursive `str_opt_arg_parts` for the branch tails, 3 result slots
  and `If` void; `str_opt_arg_parts` (225 -> 290, +65) dispatches the `If`
  arm (else required). `str_opt_body_is_str_option` (159 -> 320, +161)
  recognises `If` bodies as string option when both branch tails are string
  option (scalar branches like `Some(1i32)` fall into the scalar path,
  `str_opt_and_then_scalar_result` stays correct). Top frames `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `match` bodies in option adapters (`o.and_then(|x| match
  x.len() { .. })`) remain open; `and_then`/`or_else` with custom/struct/enum
  payload open; `or_else` cannot change payload type (Rust semantics); guards
  on `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.55 MB**); guest **1111/1477 MiB**
  (reserve 571).
- **Regression:** `option_if_closure_bodies_rustc_parity`: `run` **524287**
  (Option<String> locals: and_then-if compare/None/if-let/let/i64/f64/bool/
  is_some/unwrap/is_none/filter/map/nested-if; Option<i32> or_else if
  Some/None; String or_else if), `run2` **2097151** (23 checks: strip_prefix/
  suffix/get, Vec<String> first/last, empty sources, field Vec, HashMap::get,
  Option<&str> locals, if-let, filter.map, starts_with bool, is_some_and, let,
  unwrap_or), `run3` **131071** (18 checks: block closures with lazy
  side-effect counters for strip_prefix-and_then/None-and_then/Option<String>
  -and_then, leading statements, closure shadowing with unchanged x, String if
  bodies to_uppercase Some/None, or_else if string+scalar, Option<i32>
  and_then-if) — rustc identical (524287/2097151/131071 at n=0;
  49151/2097151/120831 at n=5) — plus two trap parities (`boom1`
  `None.and_then(|x| if x.len() > 0 { panic!("ifmapboom"); Some(1i32) } else {
  None }).unwrap()` — closure/condition not run, unwrap traps; `boom2`
  `Some(String::from("hi")).and_then(|x| if x.len() == 2 {
  panic!("ifmapboom2"); Some(1i32) } else { None }).unwrap()` — branch traps;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1060 tests, selfhost **9/9** (`whole` **30,144,484 B**, valid;
  `selfhost_run_smoke` 29,684,697 B), fixpoint **c2 == c3 = 30,149,479 B**
  (c1 30,150,141; 92.4 s), guest **1111/1477 MiB** (reserve 571), browser gz
  3.55 MB (big ok, Chrome 159), J5 454 / 8,234 ms (max module 46,872 B),
  J1 1127 tests / 24 suites, dashboard 1071 tests, audit 240/240, dist
  **30,150,141 B** (SHA `d82b8640…`), gate `--extended` **GATE OK**.

## v2.820 — String-option and_then with Option<scalar> results

- **Locals:** `o.and_then(|x| Some(x.len() as i32)) == Some(2)` on
  `Option<String>`/`Option<&str>` locals, incl. `== None`/`!= None`,
  `if let Some(k) = ...`, annotated/unannotated lets,
  `.is_some()/.is_none()/.unwrap()/.unwrap_or(99)/.is_some_and(..)`; result
  types i32/i64/f64/bool (`Some(x.len() as i64)`, `Some(x.len() as f64)`,
  `Some(true)`).
- **Lookups:** `s.strip_prefix("he").and_then(|x| Some(x.len() as i32)) ==
  Some(3)`, `strip_suffix`, `s.get(a..b)`, `Vec<String>::first()/last()`,
  struct-field `Vec<String>`, `HashMap<String,String>::get`; empty source ->
  `None`; chained `v.first().and_then(|x| x.strip_prefix("a")).
  and_then(|y| Some(y.len() as i32))`.
- **Follow-up chains:** `.and_then(..).filter(|k| *k > 2).map(|k| k * 10)`,
  `.and_then(..).map(|k| k + 1)`, `.is_some_and(|k| k == 3)`.
- **Block closures/shadowing:** `s.strip_prefix("he").and_then(|x| { side +=
  10; Some(x.len() as i32) })`, `b.and_then(|x| { side += 100;
  Some(x.len() as i32) })`; closure/body runs only on Some (None sources
  leave side-effect counters unchanged), closure parameter shadowing
  (`let x: i32 = 100; ...and_then(|x| ..)`, outer x unchanged).
- **Preserved:** string-returning `and_then` (`s.strip_prefix("he").
  and_then(|x| x.strip_prefix("l")) == Some("lo")`, `o.and_then(|v|
  Some(v.to_uppercase())) == Some(String::from("HI"))`, if-let on
  `Some(v.to_lowercase())`) and the Path special path
  `p.file_name().and_then(|s| s.to_str()) == Some("b.txt")`; all
  v2.817–v2.819 adapters/maps unchanged.
- **Implementation:** `str_opt_body_is_str_option(e, pname)` (159 locals)
  classifies the and_then body as String option (OptLit `Some(<string>)` via
  `str_opt_body_is_str`, `None`, `__opt_String` var, String-option chain,
  param calls `strip_prefix/strip_suffix/get`, block tail recursively).
  `str_opt_and_then_scalar_result(e)` (146) recognises for the `infer_binary`
  boundary an `and_then` on a String-option source with non-String-option
  body; the existing is_strchain condition (`and_then` + !
  `is_scalar_opt_adapter_expr`) was extended with
  `!str_opt_and_then_scalar_result(&oe_v)` so scalar and_then falls into the
  scalar option paths (Path and string and_then unaffected).
  `opt_str_and_then_scalar_temp(rc, args, tag, val, ty)` (384) checks the
  closure (1 param), returns `Ok(false)` for String-option bodies,
  materialises the source via `opt_str_chain_parts` into temps `(sp, sl)`,
  binds the closure param as Str slots, evaluates the body via
  `opt_materialize_scalar(&body, None, ..)` (Option<scalar>: Some/None, block,
  chained option) and builds `If(tag==1)`: then assign param slots, body
  pending + result tag/value copy, else 0/zero; body pending lives only in
  the Some branch. `opt_method_temp` (1,568 -> 1,597, +29) calls the helper
  in the Chain `and_then` branch (before `opt_closure_opt_temp`) and in the
  MethodCall branch (after the map hook). `str_opt_chain_src` (377 -> 399,
  +22) recognises `and_then` only for String-option bodies
  (`str_opt_body_is_str_option`); `check_let_opt` skips
  `option_closure_make` for String-local `and_then` with non-Str target and
  sets `tr_hit`; `try_let_scalar_opt_temp` (159 -> 161, +2) recognises
  MethodCall `and_then` on String-option locals; `infer_binary` stays
  **3,194**, `opt_str_chain_parts` **6,007**, top frames `infer_chain`
  **14,114** / `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** `and_then` closure body as `if` expression with
  Option<scalar> (`|x| if cond { Some(1) } else { None }`) remains open;
  `or_else` cannot change the payload type (Rust semantics); custom/struct/
  enum payload adapters open; guards on `match duration_since` remain
  rejected; String patterns for `trim_matches`/`trim_end_matches` remain a
  rustc-1.100 limitation. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.54 MB**); guest **1108/1473 MiB** (reserve 575).
- **Regression:** `str_opt_and_then_scalar_rustc_parity`: `run` **4193791**
  (22 checks Option<String> locals: and_then scalar compare/None/if-let/
  is_some/unwrap/is_some_and/is_none, annotated+unannotated let, bool/i64/
  f64 results, unwrap_or Some/None; Option<&str> locals Copy incl. i64, bool,
  filter, map; one comparison check `len() > 2` on "hi" is intentionally
  false), `run2` **8388607** (23 checks: strip_prefix/suffix/get, terminals
  unwrap/unwrap_or/is_some_and, filter.map, map+1, annotated+unannotated let,
  if-let, Vec<String> first/last, field Vec, HashMap::get, empty sources,
  chained v.first().and_then(strip_prefix).and_then(len)), `run3` **8191**
  (13 checks: block closures with lazy side-effect counters for
  strip_prefix-and_then/Option<String>-and_then/None-and_then, closure
  shadowing with unchanged x, string and_then baseline strip_prefix chain/
  Option<String> to_uppercase/if-let, Path file_name-and_then-to_str) — rustc
  identical (4193791/8388607/8191) — plus two trap parities (`boom1`
  `None.and_then(|x| { panic!("atboom"); Some(x.len() as i32) }).unwrap()` —
  closure not run, unwrap traps; `boom2` `s.strip_prefix("he").and_then(|x|
  { panic!("atboom2"); Some(x.len() as i32) }).unwrap()` — closure traps;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1059 tests, selfhost **9/9** (`whole` **30,024,593 B**, valid;
  `selfhost_run_smoke` 29,564,806 B), fixpoint **c2 == c3 = 30,029,588 B**
  (c1 30,030,250; 79.8 s), guest **1108/1473 MiB** (reserve 575), browser gz
  3.54 MB (big ok, Chrome 159), J5 454 / 8,386 ms (max module 46,872 B),
  J1 1126 tests / 24 suites, dashboard 1070 tests, audit 240/240, dist
  **30,030,250 B** (SHA `99c9f45c…`), gate `--extended` **GATE OK**.

## v2.819 — String-option map with scalar results

- **Locals:** `o.map(|x| x.len() as i32) == Some(2)` on `Option<String>`/
  `Option<&str>` locals, incl. `== None`, `if let Some(k) = ...`,
  annotated/unannotated lets (`let m: Option<i32> = o.map(..)`, `let m =
  o.map(..)`), `.is_some()/.is_none()/.unwrap()/.unwrap_or(99)/
  .unwrap_or_default()/.expect("x")/.is_some_and(|k| k == 2)/.is_none_or(..)`.
- **Lookups:** `s.strip_prefix("he").map(|x| x.len() as i32) == Some(3)`,
  `strip_suffix`, `s.get(a..b)`, `Vec<String>::first()/last()/get()/pop()`,
  struct-field `Vec<String>`, `VecDeque`/`LinkedList<String>` fields,
  `HashMap<String,String>::get`; `e.first().map(..) == None` on empty
  sources.
- **Result types:** i32, i64, f64, bool, usize (`x.len()`), incl. `Some(true)`,
  `Some(3i64)`, `Some(3.0)`; follow-up chains `.filter(|k| *k > 2).map(|k|
  k * 10)` and `.map(|k| k + 1)` on the scalar option result.
- **Block closures/shadowing:** `s.strip_prefix("he").map(|x| { side += 10;
  x.len() as i32 })`, `b.map(|x| { side += 100; x.len() as i32 })`; the
  closure runs only on Some (side-effect counters in the oracle), closure
  parameter shadowing (`let x: i32 = 100; ...map(|x| ..)`, outer x unchanged).
- **Preserved:** String->String `map` on `Option<String>`/`Option<&str>`
  (format!, repeat, trim().to_string(), String::from, to_uppercase), the
  string-option adapters from v2.817/v2.818, and scalar `Option<i32>` local
  `map` (same-type scalar) unchanged.
- **Implementation:** `str_opt_body_is_str(e, pname)` (172 locals) classifies
  the closure body as String (String var/literal/format!, methods on the
  closure param like trim/to_uppercase/replace/repeat/clone/to_string,
  String::from/new/from_iter, Format, Block tail recursively) vs. scalar.
  `opt_str_map_scalar_temp(rc, args, tag, val, ty)` (418 locals) checks the
  closure (1 param), returns `Ok(false)` for String bodies, materialises the
  source via `opt_str_chain_parts` into temp slots `(sp, sl)`, binds the
  closure param as Str slots, infers the body with `infer(&body, None)`,
  checks `scalar_opt_ty`, allocates result tag/value slots and builds an
  `If(tag==1)` (closure pending only in the Some branch, else 0/zero).
  `opt_method_temp` (1,539 -> 1,568, +29) calls the helper in the Chain
  `map` branch (before `opt_map_temp`, for String lookups/Var) and in the
  MethodCall branch (Option<String> locals, after `opt_local_adapter_temp`).
  `str_opt_chain_src` (355 -> 377, +22) recognises `map` only for String
  bodies (`str_opt_body_is_str`), so scalar map results fall into the scalar
  option paths (comparison/if-let/terminals). `check_let_opt` (2,404 ->
  2,445, +41) skips `option_closure_make` for String-local `map` with scalar
  target and sets `tr_hit` for MethodCall `map` on String option locals;
  `try_let_scalar_opt_temp` (138 -> 159, +21) recognises MethodCall `map` on
  String option locals as option source. `opt_str_chain_parts` stays
  **6,007**, top frames `infer_chain` **14,114** / `infer_methodcall`
  **13,045** / `check_stmt1_expr` **2,787** / `Parser::parse_stmt` 4,247
  unchanged.
- **Boundaries:** `and_then`/`or_else` on string options with
  `Option<scalar>` results (e.g. `o.and_then(|x| Some(x.len() as i32))`)
  remain open; custom/struct/enum payload adapters open; `map` with
  non-scalar/non-String (Vec/Struct) rejected; guards on `match duration_since`
  remain rejected; String patterns for `trim_matches`/`trim_end_matches`
  remain a rustc-1.100 limitation. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.53 MB**); guest **1106/1471 MiB** (reserve 577).
- **Regression:** `str_opt_map_scalar_rustc_parity`: `run` **2097151**
  (21 checks: Option<String> locals map scalar compare/None/if-let/is_some/
  unwrap/is_some_and/is_none/annotated+unannotated let; Option<&str> locals
  incl. i64, unwrap_or Some/None, filter.map, bool, map+1, is_some_and),
  `run2` **16777215** (24 checks: strip_prefix/suffix/get, i32/i64/f64/bool/
  len, terminals unwrap/unwrap_or/expect/is_some_and, filter.map, map+1,
  annotated+unannotated let, if-let, Vec<String>/field-Vec/HashMap::get/
  empty sources), `run3` **65535** (16 checks: block closures with lazy
  side-effect counters for strip_prefix-map/Option<String>-map/None-map,
  closure shadowing with unchanged x, String->String map baseline
  format/repeat/trim/String::from) — rustc identical (2097151/16777215/65535)
  — plus two trap parities (`boom1` `None.map(|x| { panic!("mapboom");
  x.len() as i32 }).unwrap()` — closure not run, unwrap traps; `boom2`
  `s.strip_prefix("he").map(|x| { panic!("smapboom"); x.len() as i32
  }).unwrap()` — closure traps; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1058 tests, selfhost **9/9** (`whole` **29,963,274 B**, valid;
  `selfhost_run_smoke` 29,503,487 B), fixpoint **c2 == c3 = 29,968,269 B**
  (c1 29,968,931; 86.6 s), guest **1106/1471 MiB** (reserve 577), browser gz
  3.53 MB (big ok, Chrome 159), J5 454 / 8,159 ms (max module 46,872 B),
  J1 1125 tests / 24 suites, dashboard 1069 tests, audit 240/240, dist
  **29,968,931 B** (SHA `0c0a0fb2…`), gate `--extended` **GATE OK**.

## v2.818 — Option<String> locals as source for string-option adapters

- **Inline `map`/`filter`:** `o.map(|x| x.to_uppercase()) ==
  Some(String::from("HI"))`, `b.map(..) == None`, `.is_some()`,
  `.unwrap() == "HI"`, `.is_some_and(|x| x == "HI")`,
  `if let Some(x) = o.map(..)`; `o.filter(|x| x.len() == 2) ==
  Some(String::from("hi"))`, empty source -> None, `if let Some(x) =
  o.filter(..)`, annotated/unannotated `let f = o.filter(..)`.
- **Inline/let `or`/`and`/`xor`:** `o.or(Some(String::from("z")))`,
  `b.or(Some(..))`, `o.and(Some(..))`, `o.xor(Some(..))`, `b.xor(..)` incl.
  `let x = b.or(..)`, `let y = o.xor(..)`.
- **`or_else`/`and_then`:** `b.or_else(|| Some(String::from("q")))`,
  `o.and_then(|v| Some(v.to_uppercase()))`, `if let Some(z) =
  o.and_then(..)`; closures lazy.
- **Option<&str> locals (Copy):** `let os: Option<&str> =
  s.strip_prefix("he"); os.filter(|x| x.len() == 3) == Some("llo")`,
  `os.map(|x| x.to_uppercase()) == Some(String::from("LLO"))`,
  `os.and_then(|x| x.strip_prefix("l")) == Some("lo")`; `os` is reusable.
- **Combinations/forms:** `o.filter(..).map(|x| x.to_uppercase())`,
  `o.or(Some(..)).map(..)`, `b.or_else(..).filter(..)`, block closures with
  side effects (lazy: filter only on Some, and_then only on Some, or_else only
  on None), closure parameter shadowing (`let x: i32 = 100; ...filter(|x| ...)`),
  Option<String> locals as `or`/`and`/`xor` argument (`n1.or(q1)` with
  `q1: Option<String>`).
- **Preserved:** comparison `o == Some(String::from(..))`/`None`,
  `is_some/is_none/is_some_and/is_none_or/unwrap/unwrap_or/unwrap_or_default`,
  `let m: Option<String> = o;`, `let m = o.map(..)` (String->String,
  format!/trim/replace/repeat), Option<&str> locals from `strip_prefix` with
  `== Some("..")` and `if let Some(x)`.
- **Implementation:** `is_opt_str_var_expr(e)` recognises `Var` `__opt_String`
  locals, `str_opt_source_ok(e)` = local or `str_opt_chain_src(e)`. In
  `str_opt_chain_src` the `map` and adapter detections now use
  `str_opt_source_ok(&rc0)` (so `o.map(..)`/`o.filter(..)` as a whole is
  `str_opt_chain_src`). `opt_str_chain_parts` (5,954 -> 6,007, +53) has a Var
  `__opt_String` branch (returns `FieldGet` base+0/base+1/base+2 as
  `(tag,ptr,len)`) and uses `str_opt_source_ok(&rc)` for map/filter/or/and/
  xor/or_else and generic and_then (Path special path stays before).
  Comparison/if-let/let/terminals go through the existing `str_opt_chain_src`/
  `check_let_opt` hooks automatically. `str_opt_chain_src` stays **355**,
  `opt_str_chain_parts` **6,007**, top frames `infer_chain` **14,114** /
  `infer_methodcall` **13,045** / `check_stmt1_expr` **2,787** /
  `Parser::parse_stmt` 4,247 unchanged.
- **Boundaries:** Option<String>/Option<&str> `map` with non-String result
  (e.g. `o.map(|x| x.len() as i32)`) remains open
  (`let-option: string-operand nötig`); custom/struct/enum payload adapters
  open; guards on `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.53 MB**); guest **1105/1469 MiB**
  (reserve 579).
- **Regression:** `option_string_local_adapters_rustc_parity`: `run`
  **134217727** (27 checks Option<String> locals: inline map compare/None/
  if-let/terms, filter compare/None/if-let/let annotated+unannotated,
  or/and/xor inline+let, or_else/and_then inline+let+if-let, filter.map,
  or.map), `run2` **33554431** (25 checks Option<&str> locals: filter/map/
  and_then/or_else with block closures and lazy side-effect counters,
  filter.map, or.filter, and/xor, closure shadowing with unchanged x,
  Option<&str> local q as or/and/xor argument), `run3` **1048559** (20 checks:
  baseline compare/None/is_some/is_some_and/is_none_or/unwrap*/copy/let-map
  String+format/trim, Option<String> local q as or/and/xor argument,
  Option<&str> local map/compare/if-let, Option<String> block-closure map) —
  rustc identical (134217727/33554431/1048559) — plus two trap parities
  (`boom1` `None.map(|v| { panic!("mapboom"); v }).unwrap()` — closure not
  run, unwrap traps; `boom2` `Some(String::from("hi")).filter(|v| {
  panic!("filterboom"); v.len() == 2 }).unwrap()`; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1057 tests, selfhost **9/9** (`whole` **29,906,390 B**, valid;
  `selfhost_run_smoke` 29,446,603 B), fixpoint **c2 == c3 = 29,911,385 B**
  (c1 29,912,047; 87.2 s), guest **1105/1469 MiB** (reserve 579), browser gz
  3.53 MB (big ok, Chrome 159), J5 454 / 8,552 ms (max module 46,872 B),
  J1 1124 tests / 24 suites, dashboard 1068 tests, audit 240/240, dist
  **29,912,047 B** (SHA `1fe6d6d3…`), gate `--extended` **GATE OK**.

## v2.817 — Option<&str> lookup adapters filter/or/and/xor/or_else/and_then

- **Sources:** `s.strip_prefix(..)`, `s.strip_suffix(..)`, `s.get(a..b)`/
  `s.get(a..=b)`/`s.get(a..)`, `v.first/last/get(i)/pop()` on `Vec<String>`,
  struct-field `Vec<String>` (`s.xs.first()/last()/get/pop()`),
  `VecDeque`/`LinkedList<String>` fields (`front()/back()/pop_front()/
  pop_back()`), `HashMap<String,String>::get/remove/insert`.
- **`filter(|s| ..)`:** `s.strip_prefix("he").filter(|x| x.len() == 3) ==
  Some("llo")`, empty source -> None,
  `t.strip_suffix("ef").filter(|x| x.starts_with("ab")) == Some("abcd")`,
  `v.first().filter(|x| x.len() == 3)` (if let Some),
  `hm.get("k").filter(|x| x.len() == 3)`; predicate closure lazy.
- **`or` / `and` / `xor`:** `s.strip_prefix("zz").or(Some("fb")) ==
  Some("fb")`, `.and(Some("q"))`, `.xor(Some("q"))`; arguments are eager
  (Some(str)/None, Option<&str> local `o`, String-Option chain) and must be
  Option<&str>/Option<String>.
- **`or_else` / `and_then`:** `s.strip_prefix("zz").or_else(||
  s.strip_prefix("he")) == Some("llo")`,
  `s.strip_prefix("he").and_then(|x| x.strip_prefix("l")) == Some("lo")`,
  `v.first().and_then(|x| x.strip_prefix("a"))`,
  `hm.get("k").map(|x| x.as_str())`; closures lazy, `and_then`/`or_else`
  may return chains; the existing Path special path
  `p.file_name().and_then(|s| s.to_str())` stays unchanged.
- **Block closures:** `filter(|x| { side += 10; x.len() == 3 })`,
  `or_else(|| { side += 10000; s.strip_prefix("he") })`,
  `and_then(|x| { side += 100000; x.strip_prefix("l") })`; side effects only
  in the executed branch (filter only on Some, or_else only on None,
  and_then only on Some).
- **Combinations/forms:** `.filter(..).map(|x| x.to_uppercase())`,
  `.or(..).filter(..)`, `.and_then(..).unwrap()`, `.filter(..).is_some_and(..)`,
  `.is_some()/.is_none()`, `== Some(..)`/`== None`, `if let Some`,
  annotated/unannotated `let` (Option<&str> local stored as `__opt_String`),
  closure parameter shadowing (`let x = 100; ...filter(|x| ...)`).
- **Implementation:** helper `str_opt_arg_parts(e, ctx)` (225 locals)
  materialises Option<&str> sources to `(tag, ptr, len)`: `Some(..)`/`None`
  literals via `str_slots`, `__opt_String` locals (`FieldGet` base/base+1/
  base+2), String-Option chains via `opt_str_chain_parts`.
  `str_opt_value_parts` (303) additionally unwraps block closures with a
  tail (`block_stmts` + `env_restore` + tail recursion).
  `str_opt_filter_parts` (482) binds the closure param to temporary Str
  slots, evaluates the predicate only in the Some branch and sets tag/ptr/len
  via `If` (0/0/0 on false). `str_opt_or_and_xor_parts` (495) materialises
  source and eager argument into temps and selects tag/ptr/len per method
  (or: source else argument; and: argument else None; xor: None if source
  Some else argument). `str_opt_closure_parts` (611) handles or_else (0
  params, body only in else branch) and and_then (1 param as Str slots, body
  only in then branch); body pending is moved into the respective branch to
  keep lazy semantics. `str_opt_chain_src` (242 -> 355, +113) recognises the
  new adapters recursively (including closure param counts and
  materialisable Option argument), `opt_str_chain_parts` (5,748 -> 5,954,
  +206) dispatches filter/or/and/xor/or_else and (after the Path special
  path) generic and_then. Comparison/if-let/let/unwrap/is_some_and work
  automatically through the existing `str_opt_chain_src` hooks.
  `infer_chain` stays **14,114**, `infer_methodcall` **13,045**,
  `check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247.
- **Boundaries:** Option<String> locals with inline `o.filter(..)`/
  `o.map(..) == Some(String::from(..))` (MethodCall on `__opt_String`
  local) remain open; string lookup adapters only for Option<&str>/
  Option<String> results (no Option<usize>/tuple payload); guards on
  `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.53 MB**); guest **1104/1468 MiB**
  (reserve 580).
- **Regression:** `str_opt_lookup_adapters_rustc_parity`: `run` **8388607**
  (23 checks: strip_prefix filter/or/and/xor/and_then/or_else comparisons,
  `== None`, if let Some filter, is_some/is_none, filter.map uppercase,
  or.filter, and_then.unwrap, or_else.and_then, strip_suffix filter,
  get-range or.and_then, is_some_and), `run2` **33554431** (25 checks:
  block closures with lazy side-effect counters for filter/or_else/and_then,
  Option<&str> local `o` as or/and/xor argument, unannotated lets
  filter/or/and_then/or_else + compare/if-let, closure shadowing with
  unchanged outer x), `run3` **1023** (10 checks: Vec<String>::first/last
  filter, e.first().or_else(|| Some(&fb)), and_then with strip_prefix on
  element, field Vec first/last, HashMap::get filter/map as_str/is_none) —
  rustc identical (8388607/33554431/1023) — plus two trap parities (`boom1`
  `s.strip_prefix("he").filter(|x| { panic!("fb"); x.len() > 0 }).unwrap()`,
  `boom2` `s.strip_prefix("zz").or_else(|| { panic!("ob");
  s.strip_prefix("he") }).unwrap()`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1056 tests, selfhost **9/9** (`whole` **29,899,356 B**, valid;
  `selfhost_run_smoke` 29,439,569 B), fixpoint **c2 == c3 = 29,904,351 B**
  (c1 29,905,013; 84.2 s), guest **1104/1468 MiB** (reserve 580), browser gz
  3.53 MB (big ok, Chrome 159), J5 454 / 8,456 ms (max module 46,872 B),
  J1 1123 tests / 24 suites, dashboard 1067 tests, audit 240/240, dist
  **29,905,013 B** (SHA `9febce11…`), gate `--extended` **GATE OK**.

## v2.816 — Option local adapters in expression position and closure shadowing

- **Inline comparisons:** `o.filter(|x| *x > 4) == Some(5)`, `o.filter(..) == None`,
  `o.map(|x| x * 2) == Some(10)`, `o.or(Some(9)) == Some(5)`,
  `b.and(Some(7)) == None`, `o.xor(Some(7)) == None`,
  `o.and_then(|v| Some(v * 2)) == Some(10)`,
  `b.or_else(|| Some(3)) == Some(3)`; `or`/`and`/`xor` also accept
  Option-local arguments (`b.or(q)`, `o.and(q)`, `o.xor(q)`).
- **`if let Some` on adapter results:** `if let Some(y) = o.filter(..)`,
  `o.map(..)`, `o.and_then(..)`, `b.or_else(..)`, `o.or(..)`; value and block
  arms supported.
- **Nested inline chains:** `o.filter(|x| *x > 3).map(|x| x * 2) == Some(10)`,
  `.is_some_and(..)`, `.unwrap()`,
  `o.and_then(|x| Some(x * 2)).filter(|x| *x > 5) == Some(10)`,
  `b.or(Some(7)).filter(..) == Some(7)`,
  `b.xor(Some(9)).map(|x| x * 2) == Some(18)`, mixed with
  `is_some()`/`is_none()`.
- **Block closures:** `o.map(|v| { side += 10; v * 2 })`,
  `o.filter(|v| { side += 1000; *v > 4 })`,
  `b.and_then(|v| { side += 100000; Some(v + 1) })`,
  `b.or_else(|| { let t: i32 = 4; Some(t + 1) })`; closures stay lazy
  (map/filter/and_then only on Some, or_else only on None); `or`/`and`/`xor`
  arguments are eager.
- **Closure parameter shadowing:** `let v: i32 = 100;
  if o.map(|v| v * 2) == Some(10) ...; if v == 100 ...` works for Option
  adapters, `map_or`/`map_or_else`, `is_some_and`/`is_none_or`, Option-String
  predicates and Result predicates; the outer value is unchanged after the
  closure (`env_define` saves the old entry, `env_unbind` restores it; the
  former `env_has` duplicate guards in these helpers are removed).
- **Preserved:** `o.and_then(half)` function references in `if let Some(v)`
  (iflet_opt_take_pop special path), existing Option-let forms
  (`let x = b.or(Some(9));` etc.), `map_or`/`map_or_else`,
  `take`/`replace`/`get_or_insert`.
- **Implementation:** new helper `opt_local_adapter_temp(var, method, args,
  tag, val, ty)` (109 locals) checks scalar Option locals (`__opt_*`,
  2 slots, not `__opt_String`) and dispatches `map`/`and_then`/`or_else` to
  `option_closure_make` and `filter`/`or`/`and`/`xor` to
  `option_or_and_xor_make`; it sits at the start of the MethodCall branch of
  `opt_method_temp` (1,534 -> 1,539, +5), so option comparisons in
  `infer_binary`, `iflet_opt_take_pop` and nested chains use it
  automatically. `is_scalar_opt_adapter_expr` (81 -> 103, +22) now also
  recognises MethodCall adapters on scalar Option locals (keeping the Path/
  String `and_then` detection intact). `check_stmt` (880 -> 876) uses
  `is_scalar_opt_adapter_method(method)` in the `is_tp` branch instead of the
  hand-maintained list. `option_field_values` (855 -> 1,008, +153) supports
  block closures with a tail (`Block { body }` -> `block_stmts` for leading
  statements, `env_restore`, recursion on the tail) for `and_then`/`or_else`.
  Shadowing fix: the `env_has(&pn)` guards in `opt_filter_temp`,
  `opt_closure_opt_temp`, `opt_map_temp`, `opt_chain_finish_map_or`,
  `opt_chain_finish`, `option_filter_make`, `option_closure_make` (3 places)
  and the Option/Result predicate helpers (`opt_pred_slots`,
  `opt_string_pred_slots`, `res_pred_slots` etc.) are removed;
  `env_define`/`env_unbind` are already shadowing-capable (EnvSave stack).
  For non-closure arguments on `and_then`, `opt_local_adapter_temp` returns
  `Ok(false)` so `o.and_then(half)` stays in the existing special path.
- **Boundaries:** Option-local `map`/`and_then` in `option_closure_make`
  require the same payload type (scalar; String->String map exists);
  `Option<String>`/String lookups with `filter`/`or`/`and_then`/`or_else`
  inline remain open; `p.file_name().map(|x| x.to_str()) ==
  Some(Some(..))` (nested Option comparison) remains open; guards on
  `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.51 MB**); guest **1099/1462 MiB**
  (reserve 586).
- **Regression:** `option_local_adapters_inline_and_closure_shadowing_rustc_parity`:
  `run` **134217727** (27 checks: all adapter comparisons inline,
  Option-local arguments or/and/xor, if let Some on filter/map/and_then/
  or_else, nested chains filter.map/filter.is_some_and/and_then.filter/
  or.filter/xor.map, let form, map_or/map_or_else, shadowing map +
  is_some_and with unchanged outer v), `run2` **268435455** (28 checks:
  i64/f64/bool Option locals, lazy side-effect counters for map/filter/
  and_then/or_else incl. block closures, block closures with local let,
  Option-local arguments q), `run3` **32767** (15 checks: if-let with else
  for map/and_then/xor/or, unwrap/is_none/is_some on adapter results,
  shadowing via block closures, existing let forms or/and/xor/filter/
  and_then) — rustc identical (134217727/268435455/32767) — plus two trap
  parities (`boom1` `None.map(|v| { panic!("mapboom"); v }).unwrap()` —
  closure not run, unwrap traps; `boom2` `Some(5).filter(|v| {
  panic!("filterboom"); *v > 0 }).unwrap()` — predicate traps; rustc true
  x2, WASM 2x unreachable).
- **Numbers:** 1055 tests, selfhost **9/9** (`whole` **29,725,531 B**, valid;
  `selfhost_run_smoke` 29,265,744 B), fixpoint **c2 == c3 = 29,730,526 B**
  (c1 29,731,188; 81.5 s), guest **1099/1462 MiB** (reserve 586), browser gz
  3.51 MB (big ok, Chrome 159), J5 454 / 8,313 ms (max module 46,872 B),
  J1 1122 tests / 24 suites, dashboard 1066 tests, audit 240/240, dist
  **29,731,188 B** (SHA `56126eae…`), gate `--extended` **GATE OK**.

## v2.815 — Option adapters filter/or/and/xor/or_else/and_then on Vec lookups

- **`filter`:** `v.first().filter(|x| **x > 4) == Some(&5)`,
  `s.xs.last().filter(..)`, empty source -> None,
  `if let Some(y) = s.xs.first().filter(..)`, unannotated
  `let fm = v.first().filter(..)`; the predicate closure is lazy (only on
  Some).
- **`or` / `and` / `xor`:** `e.first().or(Some(&9))`,
  `v.first().and(Some(&7))`, `v.first().xor(Some(&7))` including
  Option-local arguments (`let qopt: Option<&i32> = Some(&9);
  s.ys.first().or(qopt)`), `Some`/`None` and lookup arguments; arguments are
  eager and payload types must match.
- **`or_else` / `and_then`:** `e.first().or_else(|| Some(&3))`,
  `v.first().and_then(|x| Some(*x * 2))`, also with block closures
  including side-effect statements and tail Option
  (`|| { side += 10000; Some(&9) }`); closures are lazy (`or_else` only on
  None, `and_then` only on Some). `and_then` may change the payload type
  (e.g. `&i32` -> i32).
- **Combinations:** `filter(..).map(..)`, `filter(..).map_or(..)`,
  `or(Some(..)).and_then(..)`, `and_then(..).filter(..)`,
  `.is_some()`/`.is_none()`/`.unwrap()` on adapter results, `== Some(..)`/
  `== None`, `if let Some`, annotated and unannotated Option lets.
- **Implementation:** `opt_materialize_scalar` (408 locals) materialises
  Option<scalar> arguments/bodies (OptLit Some/None, Option local,
  lookup/adapter chain, block with statements+tail via `block_stmts` and
  env_restore). `opt_filter_temp` (326) evaluates the predicate only in the
  Some branch and sets tag/value accordingly; `opt_or_and_xor_temp` (334)
  materialises the eager argument and builds tag/value via nested Ifs
  (enforcing equal payload types); `opt_closure_opt_temp` (360) handles
  `or_else` (0 params, expected type = source type, body only in else) and
  `and_then` (1 param, body only in Some, free result type).
  `opt_method_temp` (1,450 -> 1,534, +84) routes all six adapters there.
  Free helpers `is_scalar_opt_adapter_method`/`scalar_opt_ty`;
  `is_scalar_opt_adapter_expr` protects the existing String/Path `and_then`
  detection in the option comparison (Path
  `p.file_name().and_then(|s| s.to_str()) == Some(...)` stays unchanged).
  `check_stmt` (880), `check_let_opt`, `try_let_scalar_opt_temp` and
  `check_let_unnannotated` recognise the new adapter chains as Option
  producers. `infer_chain` stays **14,114**, `infer_methodcall` **13,045**,
  `check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247.
- **Boundaries:** custom/struct/enum payload adapters remain open
  (scalar-only); `or`/`and`/`xor` require equal payload types;
  `map_or`/`map_or_else` are scalar-only; direct inline adapter comparisons
  on Option locals (`o.filter(..) == Some(..)`) are unchanged; guards on
  `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frame
  top: `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `Parser::parse_stmt` 4,247 unchanged;
  browser `big ok` (Chrome 159, gz **3.51 MB**); guest **1099/1461 MiB**
  (reserve 587).
- **Regression:** `option_scalar_adapters_on_vec_lookups_rustc_parity`:
  `run` **1048575** (20 checks Vec<i32> variable: filter Some/None/empty/
  if-let/let, or/and/xor Some/empty, and_then Some/empty, or_else
  Some/empty, filter.map, or.and_then, and_then.filter, filter.map_or),
  `run2` **4194303** (22 checks: field Vec filter/or/or_else/if-let,
  Option-local argument or(qopt), VecDeque field filter/and_then, lazy side
  effects for filter/or_else/and_then incl. block closures, pop().filter
  Some/None, field filter.map_or), `run3` **127** (7 checks unannotated
  adapter lets filter/and_then/or_else/or/xor/pop.filter) — rustc identical
  (1048575/4194303/127) — plus two trap parities (`boom1`
  `s.xs.first().filter(|x| { panic!("filterboom"); **x > 0 }).unwrap()`,
  `boom2` empty field `or_else(|| { panic!("orb"); Some(&9) }).unwrap()`;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1054 tests, selfhost **9/9** (`whole` **29,713,497 B**, valid;
  `selfhost_run_smoke` 29,253,710 B), fixpoint **c2 == c3 = 29,718,492 B**
  (c1 29,719,154; 83.2 s), guest **1099/1461 MiB** (reserve 587), browser gz
  3.51 MB (big ok, Chrome 159), J5 454 / 8,377 ms (max module 46,872 B),
  J1 1121 tests / 24 suites, dashboard 1065 tests, audit 240/240, dist
  **29,719,154 B** (SHA `23545db0…`), gate `--extended` **GATE OK**.

## v2.814 — Scalar Option map/map_or/map_or_else and unannotated Option lets

- **Scalar Option `map`:** `.map(|x| ..)` on `v.first()/last()/get(i)/pop()`
  and on struct-field lookups (`s.xs.first()/last()/get(i)/pop()`,
  `VecDeque`/`LinkedList` fields `front()/back()/pop_front()/pop_back()`,
  including `VecDeque<i32>` field front) works with `== Some(..)`/`== None`,
  `if let Some(y) = ...`, annotated `let m: Option<i32> = ...`,
  unannotated `let m = ...map(..)`, `.is_some()`/`.is_none()`/`.unwrap()`
  and nested maps. Result types are scalar (i32/i64/f32/f64/bool, e.g.
  `|x| x > 4`). Closures are lazy (side effects only on Some).
- **`map_or` / `map_or_else`:** `v.first().map_or(0, |x| x * 2)`,
  `s.xs.first().map_or(..)`, `map_or_else(|| default, |x| ..)` with scalar
  result types; the `map_or` default is evaluated eagerly, the
  `map_or_else` default closure only on None and the `f` closure only on
  Some (oracle checks side-effect counters).
- **Unannotated Option lets:** `let o = v.first();`, `let p = v.last();`,
  `let fo = s.xs.first();`, `let po = v.pop();`,
  `let fm = v.first().map(|x| x * 2);` work (Option<scalar> locals with
  payload/Option comparisons and if-let). Annotated lets, `if let Some`
  chains and discards remain unchanged.
- **Implementation:** new helper `opt_map_temp(r0, args, tag, val, ty)`
  (275 locals) materialises the Option source via `opt_method_temp`, binds
  the closure parameter to the payload slot, evaluates the closure body
  only in the Some branch (`tx_ifelse_void`), allocates result tag/value
  slots and returns the Option temp (`tag=1/0`). `opt_method_temp`
  (1,424 -> 1,450, +26) routes `Chain { method: "map" }` there;
  `vec_opt_chain` (124 -> 128, +4) additionally allows `map_or`/
  `map_or_else`; `opt_chain_finish` (628 -> 638, +10) checks result types
  instead of the payload type for those and delegates to
  `opt_chain_finish_map_or` (389 locals: eager/lazy default, f-closure
  parameter binding, type unification). Free function
  `is_option_chain_terminal(method)` replaces the large method list in
  `infer_chain` and keeps the top frame at **14,114**. `check_let_opt`
  (2,402 -> 2,404, +2) sets `tr_hit` for `Chain map`;
  `try_let_scalar_opt_temp` (140 locals) is called from `try_let_option`
  (359 -> 364, +5) and `check_let_unnannotated` (2,621 -> 2,637, +16) for
  unannotated scalar Option lookups/`map` chains; `check_stmt`
  (875 -> 882, +7) routes `if let Some(y) = ...map(..)` to
  `iflet_opt_take_pop` (`opt_method_temp`). `infer_chain` stays **14,114**,
  `infer_methodcall` **13,045**, `check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247.
- **Boundaries:** custom/struct/enum payloads for Option `map` remain open
  (String has its own path); unannotated Option lets are intercepted only
  for scalar Vec/field lookups/`map` chains; `map_or`/`map_or_else` are
  scalar-only; guards on `match duration_since` remain rejected; String
  patterns for `trim_matches`/`trim_end_matches` remain a rustc-1.100
  limitation. Frame top: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,787**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.50 MB**); guest **1095/1456 MiB** (reserve 592).
- **Regression:** `scalar_option_map_map_or_lookups_rustc_parity`: `run`
  **32767** (15 checks Vec<i32> variable: first/last/get map, is_some,
  unwrap, if-let map, unannotated/annotated map lets, map_or/map_or_else,
  empty Vec defaults/None/else, unannotated `let o = v.first()`), `run2`
  **33554431** (25 checks: field Vec map/lookups, field map_or/
  map_or_else, empty fields, VecDeque field front/back map/map_or, lazy
  side effects for map/map_or/map_or_else, i64 map, bool map), `run3`
  **511** (9 checks: unannotated `v.first/last`, field `s.xs.first/last`,
  map chains, `v.pop()`, `pop().map`, `p2 == Some(5)`) — rustc identical
  (32767/33554431/511) — plus two trap parities (`boom1`
  `s.xs.first().map(|x| { panic!("mapboom"); *x }).unwrap()`, `boom2`
  empty field `map_or_else(|| { panic!("noneboom"); 0 }, |x| *x)`; rustc
  true x2, WASM 2x unreachable).
- **Numbers:** 1053 tests, selfhost **9/9** (`whole` **29,583,434 B**, valid;
  `selfhost_run_smoke` 29,123,647 B), fixpoint **c2 == c3 = 29,588,429 B**
  (c1 29,589,091; 78.3 s), guest **1095/1456 MiB** (reserve 592), browser gz
  3.50 MB (big ok, Chrome 159), J5 454 / 8,401 ms (max module 46,872 B),
  J1 1120 tests / 24 suites, dashboard 1064 tests, audit 240/240, dist
  **29,589,091 B** (SHA `f941d4f8…`), gate `--extended` **GATE OK**.

## v2.813 — String::push diagnostic and SystemTime::elapsed Result forms

- **`String::push` non-char rejected:** `s.push(String::from("c"))` and
  `s.push("c")` on a normal String variable were previously silently routed
  to path-push (`str_path_push_stmts`, wrong length/content; rustc rejects
  non-char arguments). The String push branch in `check_str_target` now
  checks the path marker; without the path marker it reports `push auf 's':
  zeichen (char) erwartet (fuer strings 'push_str' nutzen)`. `PathBuf::from`/
  `PathBuf::new` push with String segments (`p.push("x")`, `r.push(&seg)`)
  and `push(char)`/`push(char variable)` remain unchanged. New compile-fail
  test `string_push_rejects_non_char`.
- **`SystemTime::elapsed()` Result forms:** `if let Ok(d) = now.elapsed()`
  (binds `d` as Duration 0, frozen-clock mock, Ok branch runs),
  `if let Err(e) = now.elapsed()` (Err branch never runs, else branch runs;
  `e.duration()` type-checks), `SystemTime::now().elapsed()` and
  `UNIX_EPOCH.elapsed()` as call/chain, plus
  `match now.elapsed() { Ok(d) => .., Err(e) => .. }` with value arms,
  `_` fallback and arbitrary arm order. Implementation:
  `iflet_duration_since` (391 -> 404 locals) recognises `elapsed` without
  arguments for Ok/Err/Some and sets `rv=av=0` (frozen Ok); `match_duration_since`
  (1,157 -> 1,179) recognises `elapsed` too and yields the Ok binding (0)
  and never-taken Err path; `infer_matchcall` grows 3,240 -> 3,261 (+21)
  for the elapsed dispatch; `check_str_target` 1,822 -> 1,838 (+16).
  Existing direct chains (`elapsed().is_ok()/is_err()/unwrap()`) remain
  unchanged.
- **Boundaries:** `if let Ok`/`Err` patterns on other Result methods outside
  the existing paths remain open; the frozen clock always yields Ok(0) for
  `elapsed()` (no real wall-clock time); unannotated field lets and scalar
  `first().map` remain open; String patterns for `trim_matches`/
  `trim_end_matches` remain a rustc-1.100 limitation. Frames:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,787**, `FnCx::check_stmt` 875,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.49 MB**); guest **1092/1452 MiB** (reserve 596).
- **Regression:** `elapsed_result_forms_and_string_push_rustc_parity`: `run`
  **511** (9 checks: `if let Ok(d)=now.elapsed()` with as_secs/as_nanos >=0,
  `if let Err(e)=now.elapsed()` with e.duration()/else,
  `SystemTime::now().elapsed()`, `UNIX_EPOCH.elapsed()`, match Ok/Err on now
  and UNIX_EPOCH, value match, `_` fallback) and `run2` **63** (6 checks:
  `push('c')`/`push(char variable)` on String, empty string+push,
  PathBuf::from-/PathBuf::new-push, `PathBuf::push(&String)`), rustc
  identical (511/63) — plus two trap parities (`boom1` `if let Ok(_d)=now.elapsed()
  { panic!("elapsed-ok"); }`, `boom2` `match now.elapsed() { Ok(_) =>
  panic!("elapsed-match"), .. }`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1052 tests, selfhost **9/9** (`whole` **29,491,115 B**, valid;
  `selfhost_run_smoke` 29,031,328 B), fixpoint **c2 == c3 = 29,496,110 B**
  (c1 29,496,772; 82.4 s), guest **1092/1452 MiB** (reserve 596), browser gz
  3.49 MB (big ok, Chrome 159), J5 454 / 8,633 ms (max module 46,872 B),
  J1 1119 tests / 24 suites, dashboard 1063 tests, audit 240/240, dist
  **29,496,772 B** (SHA `f26375ad…`), gate `--extended` **GATE OK**.

## v2.812 — Scalar field Vec lookups/pop and push_back/push_front

- **Scalar field Vec lookups/pop closed:** `s.xs.first()`, `s.xs.last()`,
  `s.xs.get(i)`, `s.xs.pop()` on `Vec<i32>` struct fields and
  `s.xs.front()`, `s.xs.back()`, `s.xs.pop_front()`, `s.xs.pop_back()` on
  `VecDeque<i32>`/`LinkedList<i32>` fields work with `if let Some(x)`
  (including `*x` deref as in rustc), annotated
  `let o: Option<&i32> = s.xs.first();` / `let o: Option<i32> = s.xs.pop();`,
  comparisons `== Some(&5)` / `== Some(6)` / `!= Some(..)` / `== None`,
  `is_some_and`/`is_none_or` (lazy), `unwrap()`/`expect(..)` and
  statement/`let _ =` discard.
- **Scalar field push:** `s.xs.push_back(x)` and `s.xs.push_front(x)` work
  for scalar fields: `VecDeque<i32>`/`LinkedList<i32>` fields (mixed
  sequences, empty start, index, pop), `Vec<i32>` fields as subset alias
  (rustc has no `push_back` on `Vec`); `i64` elements (8 bytes) work too.
  Normal `s.xs.push(x)` is unchanged; non-mutable struct variables are
  rejected with the usual mutability messages.
- **Implementation:** `field_vec_scalar_alias` now uses a unique alias
  (`\\u{1}rvf<base>x<idx>`) and defines `CompositeId::Vec(elem)` with the
  struct variable's mutability (62 -> 72 locals). New helper
  `field_is_scalar_vec_lookup(var, field, method, args)` (47 locals) checks
  scalar Vec fields for `first/last/front/back/pop/pop_front/pop_back/peek`
  (empty args) and `get` (1 arg). `opt_field_method_temp` (33 -> 84, +51)
  handles scalar field lookups by synthesising a MethodCall on the alias
  (including mutability precheck for pop/pop_front/pop_back) and thus
  covers chains, `is_some_and`/`is_none_or`, `unwrap` and if-let; the option
  comparison in `infer_binary` (3,192 -> 3,194, +2) uses
  `opt_field_method_temp`, `check_let_opt` (2,393 -> 2,402, +9) sets
  `tr_hit` for field lookups. The if-let field alias block in `check_stmt`
  was extracted into `iflet_field_alias_dispatch` (201 locals) +
  `iflet_vec_field_alias` (covers map/string/scalar Vec fields); the scalar
  field push block in `check_stmt1_expr` was extracted into
  `stmt_field_vec_push` (275 locals) + `emit_field_scalar_push_front`. This
  shrinks `check_stmt1_expr` **2,975 -> 2,787** (-188) and `check_stmt`
  **1,019 -> 875** (-144), giving browser `big` headroom;
  `infer_fieldmethodcall` 1,883 -> 1,891 (+8) for the discard hook.
- **Boundaries:** unannotated `let o = s.xs.first()` and scalar
  `first().map(..)` remain open (same as the `Vec<i32>` variable baseline);
  `push_back`/`push_front` on named Vec fields remain `push`-only; guards
  on `match duration_since` remain rejected; String patterns for
  `trim_matches`/`trim_end_matches` remain a rustc-1.100 limitation. Frames:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.49 MB**); guest **1092/1452 MiB** (reserve 596).
- **Regression:** `field_scalar_vec_queue_lookups_push_rustc_parity`: `run`
  **32767** (15 checks `Vec<i32>` field: push+first/last/get if-let,
  `== Some(&5)`, `!= Some(&6)`, `get(2).is_some()`, `is_some_and`,
  `is_none_or`, annotated `Option<&i32>` let, pop if-let, `pop()==Some(6)`,
  len/index, `pop()==Some(5)`, `pop()==None`, `is_empty`), `run2` **16383**
  (14 checks `VecDeque<i32>` field: push_back/push_back/push_front, len,
  front/back if-let, `== Some(&9)`, `!= Some(&1)`, index, pop_front/pop_back,
  len, push_front+front, pop_back comparisons, empty/None) and `run3` **2047**
  (11 checks `LinkedList<i32>` field: push_back/push_front/push_back, len,
  front/back, `== Some(&2)`, pop_back/pop_front, len+front, pop_front
  comparison, pop_back None, push_front+pop_front, empty) — rustc identical
  (32767/16383/2047) — plus two trap parities (`boom1` empty `Vec<i32>`
  field `pop().unwrap()`, `boom2` empty `VecDeque<i32>` field
  `front().expect("empty")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1050 tests, selfhost **9/9** (`whole` **29,486,000 B**, valid;
  `selfhost_run_smoke` 29,026,213 B), fixpoint **c2 == c3 = 29,490,995 B**
  (c1 29,491,657; 82.2 s), guest **1092/1452 MiB** (reserve 596), browser gz
  3.49 MB (big ok, Chrome 159), J5 454 / 8,156 ms (max module 46,872 B),
  J1 1117 tests / 24 suites, dashboard 1061 tests, audit 240/240, dist
  **29,491,657 B** (SHA `35db35ed…`), gate `--extended` **GATE OK**.

## v2.811 — Result match for SystemTime::duration_since Ok/Err

- **`match t.duration_since(earlier) { Ok(d) => .., Err(e) => .. }`** works as
  a statement and as a value expression (unannotated and annotated lets).
  The Ok arm binds `d` as Duration (i64, all Duration methods), the Err arm
  binds `e` as SystemTimeError with `e.duration()` (all Duration methods),
  including `_` binds and `_` fallback arms (also one-sided: `Ok(d)` + `_`
  or `Err(e)` + `_`). Both directions and equality are correct: `t >=
  earlier` -> Ok with `t-earlier`, `t < earlier` -> Err with
  `e.duration() = earlier-t`. Arm order is arbitrary.
- **Guards and duplicates rejected:** guarded arms fail with `match
  duration_since: guard-arme nicht unterstuetzt`, duplicate Ok/Err arms
  with `doppelter Ok-arm` / `doppelter Err-arm`. Value arms must have the
  same type (a bare `0` against `i64` stays a type error as with
  `match fs::metadata`; use `0i64` or `as i32`).
- **Implementation:** new helper `match_duration_since(init, arms, wild)`
  (1,157 locals) in the `infer_matchcall` dispatch after `metadata`: checks
  `MethodCall { method: "duration_since", args.len() == 1 }`, evaluates
  receiver/argument via `systime_i64`, classifies `ResOk`/`ResErr` arms
  (with wild fallback, guard/duplicate checks) and builds a `TExpr::If`:
  condition `rv >= av`, then block `oks = rv - av` + Ok body, else block
  `ers = av - rv` + Err body; Ok binding is a `VarEntry::Single(I64)` on
  `oks`, Err binding additionally carries the `stime_err` marker for
  `e.duration()`. Value arms are type-checked like `match_fs_metadata` and
  used as `then_val`/`else_val`. Pending is fed back before the If.
  `FnCx::infer_matchcall` grows 3,219 -> 3,240 (+21).
- **Boundaries:** guard arms on `match duration_since` remain rejected;
  bare unsuffixed literals in value arms are not coerced to the match type
  (existing MatchCall convention); Result matches on methods outside the
  existing paths (`fs::read_to_string`, `fs::metadata`, `duration_since`)
  remain open; String patterns for `trim_matches`/`trim_end_matches` remain
  a rustc-1.100 limitation. Frames: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,975**,
  `FnCx::check_stmt` 1,019, `Parser::parse_stmt` 4,247 unchanged; browser
  `big ok` (Chrome 159, gz **3.49 MB**); guest **1091/1450 MiB** (reserve
  598).
- **Regression:** `duration_since_result_match_rustc_parity`: `run` **255**
  (8 checks: Ok(d) as_secs/as_nanos for later time, Err(e) e.duration()
  as_secs/as_nanos for earlier time, equality Ok 0s, 14s Err, value matches
  `let a`/`let b` with reversed arm order), `run2` **4095** (11 checks:
  millis/nanos/subsec/as_secs_f64 in Err and Ok arms, value match `i64`
  with `as_secs() as i64`/`0i64`, 7ns Err, `_` fallback for Ok and Err) —
  rustc identical (255/4095) — plus two trap parities (`boom1` Err arm
  with `earlier.duration_since(t).unwrap()`, `boom2` Ok arm with
  `panic!("okboom")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1049 tests, selfhost **9/9** (`whole` **29,439,469 B**, valid;
  `selfhost_run_smoke` 28,979,682 B), fixpoint **c2 == c3 = 29,444,464 B**
  (c1 29,445,126; 78.9 s), guest **1091/1450 MiB** (reserve 598), browser gz
  3.49 MB (big ok, Chrome 159), J5 454 / 7,782 ms (max module 46,872 B),
  J1 1116 tests / 24 suites, dashboard 1060 tests, audit 240/240, dist
  **29,445,126 B** (SHA `ad3c659d…`), gate `--extended` **GATE OK**.

## v2.810 — Field Vec<String> push_back/push_front via emit_str_vec_push

- **Field Vec push closed:** `s.xs.push_back(String)` and
  `s.xs.push_front(String)` work on `VecDeque<String>`, `LinkedList<String>`
  and `Vec<String>` struct fields (mixed push_front/push_back sequences,
  empty start, len, indexing, pop combinations, front/back, map/predicates).
  `push_back` appends via `VecPushStr`; `push_front` appends, loads the
  appended String slots (`Load elem:Str off 0/4`) into two I32 temps, shifts
  old elements right with `MemCopy` by `elem_bytes(Str)=12` bytes and stores
  the new element at index 0 (off 0/4/8=0). Non-mutable struct variables are
  rejected with the usual `variable 's' is not mutable ('let mut' noetig)`
  message. `Vec<String>` has no `push_back`/`push_front` in rustc (subset
  alias; the oracle uses VecDeque/LinkedList).
- **Implementation:** `stmt_str_target` recognises `push_back`/`push_front`
  for FieldMethodCall on `is_str_field_vec` (87 locals unchanged). New
  helper `emit_str_vec_push(base, method, arg, ctx, out)` (307 locals)
  encapsulates `str_slots` + `alloc_scratch2` + pending takeover +
  `VecPushStr` + the optional push_front shift (temps tp/tl, loads, MemCopy,
  StoreIndex off 0/4/8). The String variable push branch and the field push
  branch in `check_str_target` call it; `CompositeId::Str` (normal String
  variable) stays at `push`, `push_back`/`push_front` on it are rejected.
  `check_str_target` shrinks **2,206 -> 1,822** (-384 locals);
  `emit_str_vec_push` is new with 307 locals; top frames unchanged.
- **Boundaries:** `Vec<String>` field `push_back`/`push_front` is a subset
  alias (rustc-valid only for queue types); `match
  t.duration_since(earlier) { Ok/Err }` remains a Result-match boundary;
  String patterns for `trim_matches`/`trim_end_matches` remain a rustc-1.100
  limitation; `s.xs.push_back` on scalar fields remains open. Frames:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,975**, `FnCx::check_stmt` 1,019,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.48 MB**); guest **1089/1448 MiB** (reserve 600).
- **Regression:** `field_queue_string_push_front_back_rustc_parity`: `run`
  **8191** (15 checks `VecDeque<String>` field `Q.xs`: push_back/push_back/
  push_front, len, front/back, index order, is_some, pop_front/pop_back,
  push_front+pop, empty/None, push_back+map) and `run2` **4095** (13 checks
  `LinkedList<String>` field `L.xs`: push_back/push_front/push_back, len,
  front/back, pop_back/pop_front/pop_front, empty/None, push_front+map, lazy
  map side effect empty) — rustc identical (8191/4095) — plus `run3` **63**
  as subset check for `Vec<String>` field push_back/push_front+pop+push; two
  trap parities (`boom1` empty `VecDeque<String>` field
  `pop_front().unwrap()`, `boom2` empty `LinkedList<String>` field
  `front().expect("empty")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1048 tests, selfhost **9/9** (`whole` **29,383,334 B**, valid;
  `selfhost_run_smoke` 28,923,547 B), fixpoint **c2 == c3 = 29,388,329 B**
  (c1 29,388,991; 91.8 s), guest **1089/1448 MiB** (reserve 600), browser gz
  3.48 MB (big ok, Chrome 159), J5 454 / 8,172 ms (max module 46,872 B),
  J1 1115 tests / 24 suites, dashboard 1059 tests, audit 240/240, dist
  **29,388,991 B** (SHA `95a66ba0…`), gate `--extended` **GATE OK**.

## v2.809 — Field Vec<String> lookups first/last/get/pop

- **Field Vec<String> lookups closed:** `s.xs.first()`, `s.xs.last()`,
  `s.xs.get(i)` and `s.xs.pop()` on a `Vec<String>` struct field now work
  in all Option<String> forms: `if let Some(x) = ..` incl. else, annotated
  and unannotated lets, `== Some(String::from(..))`/`== None`,
  `.map(|x| ..)` (including nested lookup/map chains),
  `is_some_and`/`is_none_or` (lazy), `unwrap`/`expect`/`unwrap_or`/
  `unwrap_or_default`/`unwrap_or_else`, plus statement/`let _ =` discard
  (`s.xs.pop();`, `let _ = s.xs.pop();`, `let _ = s.xs.first();`). `pop`
  mutates the field directly (length in the struct field slot) and requires
  `let mut s`; the error names `s.xs` instead of an internal alias.
- **Implementation:** new helper `field_vec_str_alias(var, field, ctx)`
  (77 locals) checks `is_str_field_vec` and defines an env alias
  (`\u{1}fvs<base>x<idx>`) on the struct field slots `base+foff` with
  `[I32;3]` and `CompositeId::Vec(Ty::Str)`, inheriting the struct
  variable's mutability; callers unbind afterwards. `is_fsv_lookup_expr(e)`
  detects FieldMethodCall string-vec-field lookups
  (`first/last/front/back/pop/pop_back/pop_front` without args, `get` with
  1 arg). `str_opt_chain_src` delegates to it (242 locals unchanged);
  `opt_str_chain_parts` calls `opt_str_chain_parts_fsv` (187 locals:
  mutability precheck, alias, synthetic MethodCall, recursive call, unbind;
  `opt_str_chain_parts` 5,699 -> 5,748, +49). For discard/bare statements
  (`s.xs.pop();`, `let _ = s.xs.first();`) `infer_fieldmethodcall`
  (1,832 -> 1,883, +51) routes to `opt_str_chain_parts(e, ..)` and returns
  Unit; an initial inline block in `check_stmt1_expr` (+104 locals) broke
  the browser `big` smoke with a stack trace in `FnCx::str_slots`; after
  moving it to the `infer_fieldmethodcall` hook, `check_stmt1_expr` stays
  at **2,975** and browser `big ok`. `stmt_vec_pop_discard` grows 96 -> 167
  (String-vec first/last discard branch).
- **Boundaries:** `s.xs.push_back`/`push_front` on struct fields remain
  open (only `push`); `match t.duration_since(earlier) { Ok/Err }` remains
  a Result-match boundary; String patterns for `trim_matches`/
  `trim_end_matches` remain a rustc-1.100 limitation. Frames:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,045**,
  `FnCx::check_stmt1_expr` **2,975**, `FnCx::check_stmt` 1,019,
  `Parser::parse_stmt` 4,247 unchanged; browser `big ok` (Chrome 159, gz
  **3.48 MB**); guest **1089/1448 MiB** (reserve 600).
- **Regression:** `field_vec_string_lookups_map_predicates_rustc_parity`:
  `run` **3967** (12 checks: if-let first/last/get, map first/last,
  is_some_and first, is_none_or last/first, get.unwrap, `let oo = s.xs.first()`
  + if-let, `mm` map, second Vec field `ys.first().unwrap()`), `run2`
  **8191** (13 checks: `s.xs.pop()` if-let/map/is_some_and/is_none/
  statement/`let _ =`, len/empty, push+pop map, lazy map side effect empty
  vs Some) — rustc identical (3967/8191) — plus two trap parities (`boom1`
  empty `s.xs.pop().unwrap()`, `boom2`
  `s.xs.first().map(|x| { panic!("mapboom"); x }).unwrap()`; rustc true x2,
  WASM 2x unreachable).
- **Numbers:** 1047 tests, selfhost **9/9** (`whole` **29,383,671 B**, valid;
  `selfhost_run_smoke` 28,923,884 B), fixpoint **c2 == c3 = 29,388,666 B**
  (c1 29,389,328; 83.8 s), guest **1089/1448 MiB** (reserve 600), browser gz
  3.48 MB (big ok, Chrome 159), J5 454 / 8,205 ms (max module 46,872 B),
  J1 1114 tests / 24 suites, dashboard 1058 tests, audit 240/240, dist
  **29,389,328 B** (SHA `a1f6050e…`), gate `--extended` **GATE OK**.

## v2.808 — Option<String> lookup map and is_some_and/is_none_or

- **`map` on String-option lookups:** `v.pop().map(|s| ..)`,
  `v.first().map(..)`, `v.last().map(..)` on `Vec<String>` and
  `q.front().map(..)`, `q.back().map(..)`, `q.pop_front().map(..)`,
  `q.pop_back().map(..)` on `VecDeque<String>`/`LinkedList<String>` work
  with String->String closures (e.g. `|s| s.to_uppercase()`), as annotated
  and unannotated lets, in `if let Some(u)`, in comparisons
  `== Some(String::from(..))`/`== None` and in `.is_none()`/`.is_some()`.
  Closures are lazy: on `None` closure side effects are not executed.
- **`is_some_and`/`is_none_or` on `Vec<String>` lookups:**
  `v.pop().is_some_and(|s| ..)`/`is_none_or` now work (previously
  `vec_opt_chain`/`opt_method_temp` blocked with `'pop_back' nur fuer
  Vec<skalar>`). `vec_opt_chain` skips `CompositeId::Vec(Ty::Str)` and
  `opt_method_temp` skips the Vec option methods for `Vec(Str)`, so
  `infer_chain` reaches the existing `str_opt_chain_src`/
  `split_chain_pred_slots` route (with lazy predicates).
- **Implementation of `map`:** `str_opt_chain_src` recognises
  `Chain { method: "map", args: [closure] }` with a one-parameter closure
  when the receiver is itself a String-option source (215 -> 242 locals);
  `opt_str_chain_parts` gets a map branch (5,289 -> 5,699, +410): source
  parts `(tg,pp,pl)` are loaded into temps, the closure is executed only in
  the `tg==1` branch (`str_slots` of the closure body with the parameter
  bound to a 2-slot `CompositeId::Str`), and the result `(tag,pp,pl)` comes
  from three result slots; the `None` branch sets tag/length to 0.
  `opt_method_temp` grows 1,419 -> 1,424 (+5), `vec_opt_chain` stays 124.
- **Boundaries:** field-Vec lookups like `s.xs.first().map(...)`/
  `is_some_and` remain out of scope (variable Vecs only);
  `match t.duration_since(earlier) { Ok/Err }` remains a Result-match
  boundary; String patterns for `trim_matches`/`trim_end_matches` remain a
  rustc-1.100 limitation. Frames: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,975**,
  `FnCx::check_stmt` 1,019, `Parser::parse_stmt` 4,247 unchanged; browser
  `big ok` (Chrome 159, gz **3.48 MB**); guest **1088/1447 MiB** (reserve
  601).
- **Regression:** `string_option_lookup_map_predicates_rustc_parity`: `run`
  **16363** (12 checks: `Vec<String>` `pop().is_some_and`/`is_none_or` on
  Some/None/true/false predicates, `pop().map` let/compare/None/is_none,
  `first/last().map` in `if let Some`/compare, empty source + lazy side
  effect), `run2` **8191** (13 checks: `VecDeque<String>` front/back
  `is_some_and`/`is_none_or`/map, pop_front/pop_back map, `LinkedList<String>`
  front map/pop predicates, map closure side effect only on Some, empty
  queue/map lazy) — rustc identical (16363/8191) — plus two trap parities
  (`boom1` empty Vec<String> `v.pop().unwrap()`, `boom2`
  `v.first().map(|s| { panic!("mapboom"); s }).unwrap()` on non-empty Vec;
  rustc true x2, WASM 2x unreachable).
- **Numbers:** 1046 tests, selfhost **9/9** (`whole` **29,347,247 B**, valid;
  `selfhost_run_smoke` 28,887,460 B), fixpoint **c2 == c3 = 29,352,242 B**
  (c1 29,352,904; 79.1 s), guest **1088/1447 MiB** (reserve 601), browser gz
  3.48 MB (big ok, Chrome 159), J5 454 / 8,039 ms (max module 46,872 B),
  J1 1113 tests / 24 suites, dashboard 1057 tests, audit 240/240, dist
  **29,352,904 B** (SHA `fd755a1d…`), gate `--extended` **GATE OK**.

## v2.807 — VecDeque/LinkedList<String> push_back/push_front and front/back

- **String queues closed:** `VecDeque<String>` and `LinkedList<String>`
  support `push_back(String)` and `push_front(String)` (including mixed
  push_front/push_back, empty start, len, indexing and pop combinations);
  `front()`/`back()` return `Option<String>` and support `if let Some(s)`,
  `is_some`/`is_none`, `unwrap`/`expect`/`unwrap_or`/`unwrap_or_default`/
  `unwrap_or_else`, `== Some(String::from(..))`/`== None` and statement
  discard; empty queues yield `None` (trap-free) and `unwrap`/`expect`
  trap.
- **Implementation:** `stmt_str_target` recognises `push_back`/`push_front`
  on `CompositeId::Vec(Ty::Str)`; `check_str_target` extends the MethodCall
  block to these methods (String-variable `push` stays unchanged;
  `push_back`/`push_front` on `CompositeId::Str` are rejected). `push_back`
  uses the existing `VecPushStr` path; `push_front` appends via `VecPushStr`,
  loads the appended String element slots (`Load elem:Str off 0/4`) into two
  I32 temps, shifts old elements right with `MemCopy` by `elem_bytes(Str)=12`
  bytes and stores the new element at index 0 (off 0/4/8=0).
  `check_str_target` grows 2,005 -> 2,206 (+201), `stmt_str_target`
  83 -> 87. `str_opt_chain_src` recognises `front`/`back` on `Vec<String>`
  (211 -> 215); `opt_str_chain_parts` normalises `front`->`first`,
  `back`->`last` (5,283 -> 5,289, +6), so queue `front`/`back` use the
  existing Option<String> infrastructure.
- **Boundaries:** `Vec<String>` itself has no `push_back` in rustc (the
  subset accepts it as an alias; the oracle uses VecDeque/LinkedList);
  `pop().map`/`is_some_and` on String lookups remain open;
  `match t.duration_since(earlier) { Ok/Err }` remains a Result-match
  boundary. Frames: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,975**,
  `FnCx::check_stmt` 1,019, `Parser::parse_stmt` 4,247 unchanged; browser
  `big ok` (Chrome 159); guest **1087/1446 MiB** (reserve 602).
- **Regression:** `vec_string_queue_push_front_back_rustc_parity`: `run`
  **65535** (16 checks VecDeque<String>: push_back/push_front, len/index,
  front/back `if let Some`, `is_some`, pop_front/pop_back, mixed sequences,
  empty default `unwrap_or`, None/is_none, empty pop), `run2` **2047** (11
  checks LinkedList<String>: push_back/push_front, len, front/back, `is_some`,
  pop_back/pop_front, empty None/pop/default) — rustc identical
  (65535/2047) — plus two trap parities (`boom1` empty VecDeque
  `q.pop_front().unwrap()`, `boom2` empty LinkedList
  `l.front().expect("empty")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1045 tests, selfhost **9/9** (`whole` **29,320,322 B**, valid;
  `selfhost_run_smoke` 28,860,535 B), fixpoint **c2 == c3 = 29,325,317 B**
  (c1 29,325,979; 79.5 s), guest **1087/1446 MiB** (reserve 602), browser gz
  3.47 MB (big ok, Chrome 159), J5 454 / 8,243 ms (max module 46,872 B),
  J1 1112 tests / 24 suites, dashboard 1056 tests, audit 240/240, dist
  **29,325,979 B** (SHA `211db198…`), gate `--extended` **GATE OK**.

## v2.806 — Vec<String>::pop for all Option<String> forms

- **`Vec<String>::pop` closed:** `if let Some(s) = v.pop()` with else,
  repetition until empty and state checks; annotated
  `let o: Option<String> = v.pop();` and unannotated `let o = v.pop();`;
  comparisons `v.pop() == Some(String::from(..))` / `== None`; chains
  `is_some`/`is_none`/`unwrap`/`expect`/`unwrap_or`/`unwrap_or_default`/
  `unwrap_or_else`; statement discard `v.pop();` and `let _ = v.pop();`
  (including `push` afterwards).
- **Implementation:** new helper `str_vec_pop_parts(var, method, ctx)`
  (356 locals) checks `CompositeId::Vec(Ty::Str)` and mutability, reserves
  tag/ptr/len temps initialised to 0, and under `len > 0` loads the element
  with `Load(base, idx=last/0, elem=Str, off=0/4)`, sets tag=1 and
  decrements `vbase+1`; `pop_front` additionally shifts with `MemCopy` by
  `elem_bytes(Str)=12` bytes (only when `len > 1`). `str_opt_chain_src`
  recognises `pop`/`pop_back`/`pop_front` on `Vec<String>` (200 -> 211
  locals); `opt_str_chain_parts` delegates in the string-Vec branch
  (5,222 -> 5,283, +61), so annotated/unannotated lets, if-let, comparisons,
  chains and `str_slots` (unwrap/expect/unwrap_or_else) are covered;
  `stmt_vec_pop_discard` calls the helper for `Vec<String>` and discards the
  result (45 -> 96, +51).
- **Boundaries:** `VecDeque<String>`/`LinkedList<String>` lack String
  `push_back`/`push_front` (pop itself delegates but cannot be practically
  constructed with String elements); `v.pop().map(..)`/`is_some_and` on
  `Vec<String>` pop remain open (as does `first().map`);
  `match t.duration_since(earlier) { Ok/Err }` remains a Result-match
  boundary. Frames: `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,045**, `FnCx::check_stmt1_expr` **2,975**,
  `FnCx::check_stmt` 1,019, `Parser::parse_stmt` 4,247 unchanged; browser
  `big ok` (Chrome 159); guest **1087/1445 MiB** (reserve 603).
- **Regression:** `vec_string_pop_rustc_parity`: `run` **8191** (12 checks:
  `if let Some` pop with state/length, empty Vec in else, annotated
  `let o: Option<String>`, `== Some(String::from(..))`/`== None`), `run2`
  **65535** (15 checks: unannotated `let`, pop order, `is_some`/`is_none`,
  `unwrap`/`expect`/`unwrap_or`/`unwrap_or_else`, empty default, `push`
  after pop, statement pop + `let _ = pop`) — rustc identical
  (8191/65535) — plus two trap parities (`boom1` empty Vec<String>
  `let _ = v.pop().unwrap()`, `boom2` empty Vec<String>
  `let _ = v.pop().expect("empty")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1044 tests, selfhost **9/9** (`whole` **29,311,951 B**, valid;
  `selfhost_run_smoke` 28,852,164 B), fixpoint **c2 == c3 = 29,316,946 B**
  (c1 29,317,608; 92.0 s), guest **1087/1445 MiB** (reserve 603), browser gz
  3.47 MB (big ok, Chrome 159), J5 454 / 8,306 ms (max module 46,872 B),
  J1 1111 tests / 24 suites, dashboard 1055 tests, audit 240/240, dist
  **29,317,608 B** (SHA `dabdeb9f…`), gate `--extended` **GATE OK**.

## v2.805 — SystemTime duration_since Err path and expect chain

- **`duration_since` error path:** `if let Err(e) = t.duration_since(earlier)`
  binds `e` as `SystemTimeError`; `e.duration()` returns the error duration
  (`earlier - t`) and supports all existing Duration methods (`as_secs`,
  `as_nanos`, `as_millis`, `as_secs_f64`, `subsec_nanos`, `subsec_millis`,
  `subsec_micros`, etc.). Both directions and `else` work: when
  `t < earlier` the Err branch runs (condition `rv < av`, binding `av - rv`);
  when `t >= earlier` the Ok/else branch runs; `if let Err(_)` works.
  `iflet_duration_since` (356 -> 391 locals) recognises `variant == "Err"`,
  computes the error duration and marks the bound variable with
  `\u{1}stime_err:<name>`; new helper `is_stime_err_var`, and in
  `infer_methodcall` `e.duration()` returns the i64 duration directly
  (identity, `infer_methodcall` 13,039 -> 13,045, +6 locals).
- **Expect chain:** `earlier.duration_since(t).expect("..")` traps like
  `.unwrap()` (previously only `unwrap` was handled).
- **Boundaries:** `match t.duration_since(earlier) { Ok/Err }` remains a
  Result-match boundary; `Vec<String>::pop` remains open. Frames:
  `FnCx::infer_chain` **14,114** unchanged, `FnCx::infer_methodcall`
  **13,045** (+6), `FnCx::check_stmt1_expr` **2,975**, `FnCx::check_stmt`
  1,019, `Parser::parse_stmt` 4,247; browser `big ok` (Chrome 159).
- **Regression:** `systemtime_duration_since_err_and_expect_rustc_parity`:
  `run` **2047** (11 checks: Err(e) with earlier time, `e.duration()`
  as_secs/as_nanos/subsec_nanos, else behaviour, `Err(_)` at equality and
  later time, earlier time 14s, `Ok(d)` for later/equal) and `run2` **127**
  (7 checks: millis 1500 -> as_millis/as_secs/subsec_millis/as_secs_f64,
  7ns -> as_nanos/subsec_micros, Err binding in a variable) — rustc
  identical (2047/127) — plus two trap parities (`boom1`
  `earlier.duration_since(t).unwrap()`, `boom2`
  `earlier.duration_since(t).expect("duration")`; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1043 tests, selfhost **9/9** (`whole` **29,285,517 B**, valid;
  `selfhost_run_smoke` 28,825,730 B), fixpoint **c2 == c3 = 29,290,512 B**
  (c1 29,291,174; 81.7 s), guest **1085/1443 MiB** (reserve 605), browser gz
  3.47 MB (big ok, Chrome 159), J5 454 / 8,740 ms (max module 46,872 B),
  J1 1110 tests / 24 suites, dashboard 1054 tests, audit 240/240, dist
  **29,291,174 B** (SHA `f27bb8e7…`), gate `--extended` **GATE OK**.

## v2.804 — Option discard for peek/front/back/first/last

- **Option discard completed for no-arg container lookups:**
  `let _ = h.peek();`/`h.peek();` on `BinaryHeap`, `let _ = q.front();`/
  `q.back();` and `let _ = q.back();` on `VecDeque`/`LinkedList`, and
  `let _ = v.first();`/`v.last();` on `Vec<scalar>` work as statement and
  `let _ =` discard. `stmt_vec_pop_discard` now checks
  `peek`/`front`/`back`/`first`/`last` plus empty args and delegates to
  `vec_opt_method_temp` (Option result discarded); the call in
  `check_stmt1_expr` is unconditional for MethodCall statements with the
  method check inside the helper, so `check_stmt1_expr` stays at 2,975
  locals while the helper grows 29 -> 45. The parser discard list
  (`parser_is_discard_method`) now includes `peek`/`front`/`back`/`first`/
  `last`, desugaring `let _ = ...` to `Stmt::Expr`.
- **Boundaries:** `Vec<String>::pop` (String element) remains open;
  `Duration::MIN` does not exist in rustc 1.100 (stabilised later, so
  intentionally not added); `SystemTime::duration_since` before
  `UNIX_EPOCH` via `if let Err`/`match` remains a Result-pattern boundary
  (direct chains `.unwrap()`/`.is_err()` exist).
- **Frame/browser:** `FnCx::infer_chain` **14,114**,
  `FnCx::infer_methodcall` **13,039**, `FnCx::check_stmt1_expr` **2,975**,
  `FnCx::check_stmt` 1,019 and `Parser::parse_stmt` 4,247 unchanged,
  browser `big ok` (Chrome 159).
- **Regression:** `vec_option_discard_rustc_parity`: `run` **4095** (12
  checks: BinaryHeap `let _ = h.peek()`/`h.peek()`, length/peek value, empty
  heap; Vec `let _ = v.first()`/`v.last()`/statement, length/values, empty
  Vec; VecDeque front/back statement and `let _`, values, pop combination,
  empty VecDeque), `run2` **127** (7 checks: LinkedList front/back statement
  and `let _`, values, pops, empty list; Heap pop+peek; VecDeque
  pop+front/back) — rustc identical (4095/127) — plus three trap parities
  (`boom1` empty Heap `let _ = h.peek().unwrap()`, `boom2` empty VecDeque
  `let _ = q.front().unwrap()`, `boom3` empty Vec `let _ = v.last().unwrap()`;
  rustc true x3, WASM 3x unreachable).
- **Numbers:** 1042 tests, selfhost **9/9** (`whole` **29,275,029 B**, valid;
  `selfhost_run_smoke` 28,815,242 B), fixpoint **c2 == c3 = 29,280,024 B**
  (c1 29,280,686; 88.4 s), guest **1085/1443 MiB** (reserve 605), browser gz
  3.47 MB (big ok, Chrome 159), J5 454 / 7,800 ms (max module 46,872 B),
  J1 1109 tests / 24 suites, dashboard 1053 tests, audit 240/240, dist
  **29,280,686 B** (SHA `0c17281d…`), gate `--extended` **GATE OK**.

## v2.803 — Vec pop discard statements and `let _ =`

- **Vec pop discard closed:** `v.pop();`, `let _ = v.pop();`, `v.pop_back();`,
  `let _ = v.pop_back();`, `v.pop_front();`, `let _ = v.pop_front();` work
  for `Vec<scalar>`, `VecDeque`, `LinkedList` and `BinaryHeap` (heap pop via
  the existing max semantics). The parser discard list now includes
  `pop_back`/`pop_front` (desugaring `let _ = ...` to `Stmt::Expr`); a new
  helper `stmt_vec_pop_discard(var, method, args)` in `check_stmt1_expr`
  detects the `CompositeId::Vec` variable and calls `vec_opt_method_temp`,
  discarding the Option result. Empty pops are trap-free;
  `let _ = v.pop().unwrap()` on an empty Vec traps like rustc. Existing
  Option chains (`is_some`/`unwrap`/`unwrap_or`/`if let`/annotated `let`)
  remain unchanged.
- **Boundaries:** `Vec<String>::pop` (String element) remains a boundary of
  Vec-string pop support, as does `let _ = v.peek()`.
- **Frame/browser:** `FnCx::infer_chain` **14,114** and
  `FnCx::infer_methodcall` **13,039** unchanged; `FnCx::check_stmt1_expr`
  grows 2,969 -> 2,975 (+6 locals; an inline branch with +13 had made the
  browser `big` smoke fail with a stack trace in `FnCx::str_slots`; moving it
  into `stmt_vec_pop_discard` (29 locals) fixes it), `FnCx::check_stmt` 1,019
  and `Parser::parse_stmt` 4,247 unchanged, browser `big ok` (Chrome 159).
- **Regression:** `vec_pop_discard_rustc_parity`: `run` **255** (8 checks
  Vec<i32>: `let _ = v.pop()`, `v.pop()`, state/index, empty/extra pops,
  `Vec::new` empty, `let _ = v.len()`), `run2` **1023** (10 checks: VecDeque
  pop_front/pop_back statement and `let _`, index/length, empty extra pops;
  BinaryHeap `let _ = h.pop()`, remaining maximum via `if let Some`,
  `h.pop()`, empty pops) — rustc identical (255/1023) — plus two trap
  parities (`boom1` empty Vec `let _ = v.pop().unwrap()`, `boom2` empty
  VecDeque `let _ = q.pop_front().unwrap()`; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1041 tests, selfhost **9/9** (`whole` **29,273,112 B**, valid;
  `selfhost_run_smoke` 28,813,324 B), fixpoint **c2 == c3 = 29,278,107 B**
  (c1 29,278,769; 78.3 s), guest **1085/1443 MiB** (reserve 605), browser gz
  3.47 MB (big ok, Chrome 159), J5 454 / 8,334 ms (max module 46,872 B),
  J1 1108 tests / 24 suites, dashboard 1052 tests, audit 240/240, dist
  **29,278,769 B** (SHA `ae459373…`), gate `--extended` **GATE OK**.

## v2.802 — Wildcard `let _ =` for mutating methods and String pop

- **Wildcard let discard:** `let _ = s.pop();` (String variable) and
  `let _ = f.name.pop();` (String struct field) now work: the parser
  recognises unannotated `let _ = <MethodCall|FieldMethodCall>;` with a
  mutating method (`parser_is_discard_method`: pop, clear, push, push_str,
  push_back, push_front, truncate, insert, insert_str, remove, retain,
  replace_range, make_ascii_uppercase, make_ascii_lowercase, append, extend,
  extend_from_slice, sort, sort_by, sort_by_key, sort_unstable, reverse,
  dedup, swap, swap_remove, fill, resize, set_extension) and desugars it to
  `Stmt::Expr { expr }`. All existing statement paths run (check_str_target
  for String variable/field targets, FieldMethodCall pop/clear/push/
  truncate, Vec sort/dedup etc.) and the result is discarded immediately as
  in Rust; `let _ = s.pop();` on an empty String/field is trap-free and
  repeated pops drain correctly.
- **Non-mutating forms unchanged:** `let _ = s.trim()`, `let _ = "abc"`,
  `let _ = n + 1`, `let _ = format!(..)` stay on the old let path (regression
  included in the oracle).
- **Implementation note:** the first typecheck approach with a synthetic
  `Stmt` clone failed in selfhost (`Box::new`/enum clone); the parser
  desugaring avoids that completely. Frames: `FnCx::infer_chain` **14,114**
  and `FnCx::infer_methodcall` **13,039** unchanged, `FnCx::check_stmt`
  1,019 unchanged; `Parser::parse_stmt` grows 4,188 -> 4,247 (+59 locals for
  `w0: Expr`), browser `big ok` (Chrome 159).
- **Boundaries:** `let _ = v.pop()` for Vec remains unsupported (no
  statement discard for Vec pop yet), string patterns for `trim_matches`/
  `trim_end_matches` (rustc 1.100 limitation) and `push("...")` with a
  String argument remain open.
- **Regression:** `wildcard_let_discard_rustc_parity`: `run` **2047** (11
  checks variable: `let _ = s.pop()` state, clear, push/push_str, truncate,
  insert, insert_str, remove, retain, replace_range, empty pops, Vec
  sort/dedup, `let _ = s.trim()`, `let _ = n + 1`), `run2` **4095** (12
  checks field: pop, clear, push/push_str, truncate, insert, insert_str,
  remove, retain, make_ascii_uppercase/lowercase, empty pops) — rustc
  identical (2047/4095) — plus two trap parities (`boom1` empty String
  `let _ = s.pop().unwrap()`, `boom2` empty field
  `let _ = f.name.pop().unwrap()`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1040 tests, selfhost **9/9** (`whole` **29,264,515 B**, valid;
  `selfhost_run_smoke` 28,804,728 B), fixpoint **c2 == c3 = 29,269,509 B**
  (c1 29,270,172; 79.2 s), guest **1085/1443 MiB** (reserve 605), browser gz
  3.46 MB (big ok, Chrome 159), J5 454 / 7,920 ms (max module 46,872 B),
  J1 1107 tests / 24 suites, dashboard 1051 tests, audit 240/240, dist
  **29,270,172 B** (SHA `dd8b15f4…`), gate `--extended` **GATE OK**.
- **v2.801 — Pop closure adapters on String variables and fields** (for
  reference below).

## v2.801 — Pop closure adapters on String variables and fields

- **Pop adapters closed:** `s.pop().is_some_and(|c| ..)`,
  `s.pop().is_none_or(|c| ..)`, `s.pop().unwrap_or_default()` (default
  `'\0'`/0) and `s.pop().unwrap_or_else(|| ..)` work on String variables
  and struct fields (`f.name.pop()...`). Closures are lazy:
  `is_some_and` runs only on `Some`, `is_none_or`/`unwrap_or_else` only on
  `None` (side-effect checks in the oracle), `unwrap_or_else` with a
  parameterless closure/block body.
- **Implementation without `infer_chain` changes:** the existing
  `vec_opt_chain` (called by both `infer_chain` branches for
  `unwrap_or_default`/`unwrap_or_else` and `is_some_and`/`is_none_or`) uses
  its `!hit` fallback to call `opt_method_temp(r0x, &mut tag, &mut val,
  &mut vt)`; when that succeeds (String pop variable via the
  `opt_method_temp` pop branch, field pop via `opt_field_method_temp` from
  v2.800) it delegates to `opt_chain_finish`, which already implements all
  adapters with lazy closures/defaults. Top frames unchanged:
  `FnCx::infer_chain` **14,114**, `FnCx::infer_methodcall` **13,039**;
  `vec_opt_chain` grows 115 -> 124 locals (+9), `opt_method_temp` stays
  1,419, browser `big ok` (Chrome 159).
- **Boundaries:** `let _ = s.pop()` (unit wildcard-let), string patterns
  for `trim_matches`/`trim_end_matches` (rustc 1.100 limitation) and
  `push("...")` with a String argument remain open.
- **Regression:** `string_pop_adapters_rustc_parity`: `run` **523775**
  (19 checks on a String variable: is_some_and true/false, is_none_or
  true/false, unwrap_or_else Some/None, unwrap_or_default on empty ->
  `'\0'`, lazy side effects for is_some_and/is_none_or/unwrap_or_else
  incl. Some/None), `run2` **523775** (same 19 checks on a struct field) —
  rustc identical (523775/523775) — plus two trap parities (`boom1` empty
  String `s.pop().unwrap_or_else(|| unreachable!())`, `boom2` empty field
  `f.name.pop().unwrap_or_else(|| unreachable!())`; rustc true x2, WASM 2x
  unreachable).
- **Numbers:** 1039 tests, selfhost **9/9** (`whole` **29,258,728 B**, valid;
  `selfhost_run_smoke` 28,798,942 B), fixpoint **c2 == c3 = 29,263,723 B**
  (c1 29,264,385; 99.7 s), guest **1085/1443 MiB** (reserve 605), browser gz
  3.46 MB (big ok, Chrome 159), J5 454 / 9,918 ms (max module 46,872 B),
  audit 239/239, dist **29,264,385 B** (SHA `a9e5afa8…`), gate `--extended`
  **GATE OK** (dashboard 1050 tests).

## v2.800 — Field pop chain methods without frame growth

- **Field pop chains:** `f.name.pop().is_some()`, `.is_none()`, `.unwrap()`,
  `.expect("x")` and `.unwrap_or('q')` now work on String struct fields
  (including state checks after each pop and `push`/`push_str` afterwards).
  Implementation without touching `infer_chain`: at the top of
  `opt_method_temp`, a binding-free `matches!(e, Expr::FieldMethodCall { .. })`
  routes to the new helper `opt_field_method_temp`, which checks
  `method == "pop" && args.is_empty() && is_str_field` and calls
  `opt_field_pop_temp` (alias + `opt_method_temp` on a synthetic
  `MethodCall`, unbind). The existing `infer_chain` option-chain branch
  (`unwrap`/`is_some`/`is_none`/`unwrap_or`/`expect`) uses the same
  `opt_method_temp` call as for variables, so `FnCx::infer_chain` stays at
  **14,114** and `FnCx::infer_methodcall` at **13,039**; `opt_method_temp`
  grows by only 5 locals (1,414 -> 1,419), the new helper has 33 locals,
  browser `big ok`. (The v2.799 attempt with a direct pattern hook in
  `infer_chain` had +16 locals and caused a browser stack overflow.)
- **Boundaries:** closure/default adapters on `pop()` (`is_some_and`,
  `is_none_or`, `unwrap_or_default`, `unwrap_or_else`) remain open (also on
  variables), as do `let _ = s.pop()` (unit wildcard-let), string patterns
  for `trim_matches`/`trim_end_matches` (rustc 1.100 limitation) and
  `push("...")` with a String argument.
- **Regression:** `string_field_pop_chains_rustc_parity`: `run` **262143**
  (18 checks: field pop `is_some`/`is_none`/`unwrap`/`expect`/`unwrap_or`,
  state after each pop, `== Some('m')`, empty field, `push` + pop), `run2`
  **2047** (11 checks: two fields, empty field, `unwrap_or`/`expect`/
  `is_none`, `push_str` + pop) — rustc identical (262143/2047) — plus two
  trap parities (`boom1` empty field `g.name.pop().unwrap()`, `boom2` empty
  field `g.name.pop().expect("x")`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1038 tests, selfhost **9/9** (`whole` **29,253,452 B**, valid;
  `selfhost_run_smoke` 28,793,666 B), fixpoint **c2 == c3 = 29,258,447 B**
  (c1 29,259,109; 99.0 s), guest **1085/1442 MiB** (reserve 606), browser gz
  3.46 MB (big ok), J5 454 / 10,408 ms (max module 46,872 B), dist
  **29,259,109 B** (SHA `572600b3…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 1049 tests).

## v2.799 — trim_start_matches string patterns, String::clear, String::pop statements/field options

- **`trim_start_matches` with string patterns:** `s.trim_start_matches("ab")`,
  `s.trim_start_matches(&p)` (String variable), field receivers
  (`f.name.trim_start_matches("xy")`, also with `&q`) and chains
  (`sp.name.trim().trim_start_matches("xy")`,
  `s.trim_start_matches("ab").starts_with/ends_with/contains/len`) work.
  An empty pattern is a no-op, partial prefix (`"abab"` with `"aba"` ->
  `"b"`), full match (`"abab"` with `"ab"` -> `""`) and non-match match
  rustc; char patterns and closures are unchanged. New helper
  `str_trim_start_matches_str_from` loops with `BUILTIN_STR_EQ_IDX` and a
  `pl > 0` guard. Rustc 1.100 supports string patterns only for
  `trim_start_matches` (no `DoubleEndedSearcher` for `trim_matches`/
  `trim_end_matches`); the typecheck rejects string patterns there with a
  German diagnostic.
- **`String::clear` on variables and fields:** `s.clear()` and
  `s.name.clear()` set the length to 0 (ptr/cap stay); subsequent
  `push`/`push_str` grow safely and empty strings remain empty. Variable:
  `check_stmt1_expr` string branch; field: `clear` intercept gated with
  `!is_str_field`, `infer_fieldmethodcall` string branch sets `fb+1 = 0`.
- **`String::pop` statements and field options:** `s.pop();` (variable)
  now actually removes the last character and discards the Option result;
  previously the statement fell into the path-`pop` branch (`str_path_pop`)
  and produced wrong results. New helper `stmt_str_pop_var` checks the
  path marker, so `PathBuf::pop()` still uses `str_path_pop`. `f.name.pop();`
  (field statement), `let o: Option<char> = f.name.pop();`,
  `f.name.pop() == Some('b')` and `== None` are supported via
  `stmt_field_pop_str`/`opt_field_pop_temp` (alias + `opt_method_temp`,
  unbind); `if let Some(c) = f.name.pop()` already worked. `infer_methodcall`
  pop uses `str_pop_method` (path-marker guard + String fallback).
  Boundaries: field pop chain methods (`f.name.pop().is_some()`, `.unwrap()`,
  `.is_none()`), `let _ = s.pop()` (general unit wildcard-let boundary) and
  string patterns for `trim_matches`/`trim_end_matches` (rustc limitation)
  remain open.
- A first version with a field-pop chain hook in `infer_chain` raised
  `FnCx::infer_chain` from 14,114 to 14,130 locals and made the browser
  `big` smoke fail with stack overflow; the hook was reverted (field pop
  chains remain a boundary), after which frame top **14,114** and
  `infer_methodcall` **13,039** are unchanged and browser `big ok`.
  Regression `string_trim_start_matches_clear_pop_rustc_parity`: `run`
  **65535** (16 checks: trim_start_matches string literal/String var/field/
  chain, char pattern, empty pattern, partial prefix, full match, non-match,
  chain methods), `run2` **134217727** (27 checks: clear variable/field +
  push/push_str, pop statement variable, if-let/annotated let/None, field
  pop if-let/annotated let/`== Some`/`== None`/statement) — rustc identical
  (65535/134217727) — plus two trap parities (`boom1` empty string
  `s.pop().unwrap()`, `boom2` empty field `let o: Option<char> =
  f.name.pop(); o.unwrap()`; rustc true x2, WASM 2x unreachable).
- **Numbers:** 1037 tests, selfhost **9/9** (`whole` **29,245,846 B**, valid;
  `selfhost_run_smoke` 28,786,060 B), fixpoint **c2 == c3 = 29,250,841 B**
  (c1 29,251,503; 100.8 s), guest **1084/1442 MiB** (reserve 606), browser gz
  3.46 MB (big ok), J5 454 / 10,431 ms (max module 46,872 B), dist
  **29,251,503 B** (SHA `4f250d5c…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 1048 tests).

## v2.798 — String field methods round 2: split_once if-let, mutating field methods, truncate parity

- **Direct `if let Some((a, b)) = s.name.split_once(sep)` / `rsplit_once(sep)`
  on String struct fields:** the parser special case in `parse_if_let` moved
  into helper `rewrite_split_once_iflet` and now covers `FieldMethodCall`
  too (`FieldGet` receiver, `find`/`rfind` as `FieldMethodCall`, `StrSlice`
  binds on the field). Works with `else`, `_` binds, `&sep`, char/int
  separator, empty/leading/trailing/multiple separator cases. Option chains
  (`let o = s.name.split_once(..)`, `is_some()`, `is_some_and(..)`) were
  already covered by v2.797.
- **Mutating String field methods:** `s.name.push('X')`, `truncate(n)`,
  `insert(i, ch)`, `insert_str(i, s)`, `remove(i)` (char return),
  `retain(|c| ..)`, `replace_range(a..b, s)`, `make_ascii_uppercase()` and
  `make_ascii_lowercase()` work on `let mut` struct fields; `push_str` stays.
  Implementation: `push(char)` direct via `str_push_char_cap` (fext==3) or
  alloc+`str_append_slots`; `make_ascii_*` via `str_ascii_case_inplace`; the
  other mutators run in the `is_str` branch of `infer_fieldmethodcall` via
  `str_field_alias` + synthetic `MethodCall` + `infer` and `env_unbind`.
  After reallocating mutations the 3-slot field cap (`fb+2`) is reset to the
  current length so later `push_str`/`push(char)` grow safely (cap stress
  is in the oracle). The early `check_stmt` field intercepts for `push` and
  `truncate` are gated with `!is_str_field`, so String fields reach the new
  path while Vec fields stay unchanged.
- **`truncate` rustc parity:** rustc `String::truncate(new_len)` is a no-op
  when `new_len > len` (no panic). The string branches in `infer_methodcall`
  (also for field aliases) and `check_stmt1_expr` (String variable) now
  assign the length only when `0 <= n <= len` instead of trapping;
  rustc-verified with field and var `truncate(9)` on `"abc"` staying `"abc"`.
  Trap parities exist for insert/remove/replace_range out-of-bounds.
- **Boundaries:** string patterns for `trim_matches`/`trim_start_matches`/
  `trim_end_matches` remain unsupported (char patterns/closure only);
  `clear`/`pop` on String remain open (var and field); `push("...")` with a
  String argument remains an error (use `push_str`). Frame: top **14,114**
  unchanged, `infer_methodcall` **13,039** (-12), browser `big ok`.
  Regression `string_field_mutators_and_split_once_rustc_parity`: `run`
  **8191** (13 checks: field split_once/rsplit_once if-let incl. else, `_`,
  `&sep`, char separator, empty/lead/trail/multi), `run2` **524287**
  (19 checks: all mutating field methods, char return, realloc+push_str cap
  stress, two fields, empty field, field and var truncate no-op) — rustc
  identical (8191/524287) — plus three trap parities (`boom1` insert(9),
  `boom2` remove(9), `boom3` replace_range(0..9) on `"abc"`; rustc true x3,
  WASM 3x unreachable).
- **Numbers:** 1036 tests, selfhost **9/9** (`whole` **29,159,561 B**, valid;
  `selfhost_run_smoke` 28,699,775 B), fixpoint **c2 == c3 = 29,164,559 B**
  (c1 29,165,218; 90.5 s), guest **1082/1439 MiB** (reserve 609), browser gz
  3.46 MB (big ok), J5 454 / 8,830 ms (max module 46,872 B), dist
  **29,165,218 B** (SHA `e4f00394…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 1047 tests).

## v2.797 — String field methods and field option chains

- **String field methods (`FieldMethodCall` on String struct fields) are
  generalised:** `try_trim`/`trim_start`/`trim_end`/`to_uppercase`/
  `to_lowercase`/`to_ascii_uppercase`/`to_ascii_lowercase`, `repeat(n)`,
  `trim_matches`/`trim_start_matches`/`trim_end_matches` (char patterns),
  `replace(a,b)` and `replacen(a,b,n)` now work directly in expression/
  comparison context and in annotated/unannotated lets. New top-level
  helper `str_field_ret_method(m, n)` classifies the returning methods;
  `is_str_operand` recognises them on String fields; `str_slots` creates
  a temporary env alias `str_field_alias` pointing at the struct field
  slots (`CompositeId::Str`), synthesises a `MethodCall` on the alias,
  delegates to `str_slots` and unbinds afterwards. Boolean/i32 field
  methods `starts_with`, `ends_with`, `contains`,
  `eq_ignore_ascii_case`, `byte_at` (1 arg) run in
  `infer_fieldmethodcall` via the same alias + synthetic `MethodCall`
  through `infer`. Chains work (`s.name.trim().starts_with(\"A\")`,
  `s.name.trim().eq_ignore_ascii_case(\"abc\")`,
  `s.name.trim().to_lowercase().contains(\"abc\")`,
  `s.name.to_ascii_uppercase().starts_with(\" ABC\")`,
  `s.name.trim_start_matches(' ').ends_with(\"C \")`), including
  Vec-struct field elements (`v[0].name.starts_with(..)`).
- **Option chains on field methods:** `s.name.find(\"bc\") == Some(1)`,
  `rfind(..) == Some(4)`, `get(1..3) == Some(\"bc\")`,
  `strip_prefix(\"ab\") == Some(\"cabc\")`, `strip_suffix(..)`, plus
  `== None`/`!= Some`, `is_some`/`is_none`/`is_some_and`/`is_none_or`,
  `unwrap`/`unwrap_or`/`unwrap_or_default`, `let o = s.name.get(1..3)`
  (`Option<&str>` local) and `if let Some(t) = s.name.get(1..3)`/
  `strip_prefix(..)`/`find(..)`/`rfind(..)` with optional else all work.
  Extended: `str_find_expr`/`str_find_option_base`
  (FieldMethodCall `find`/`rfind` -> FieldGet receiver),
  `str_opt_chain_src` (extracts FieldMethodCall into FieldGet +
  method/args), `opt_str_chain_parts` (FieldMethodCall extraction for
  tag/string-view binding) and option comparison detection in
  `infer_binary` (`have_pair` recognises FieldMethodCall). Statement
  `if let Some` on string field methods uses a `str_field_alias`
  fallback inside the existing map-field alias block in `check_stmt`
  (rewrite to MethodCall alias, recursive `check_stmt`, `env_unbind`);
  an earlier separate `check_stmt` block with local `Stmt` clones
  raised the frame and broke browser `big` with a stack trace in
  `FnCx::check_stmt1_expr`; integrating it into the existing `fvar`
  block (no new `Stmt` local) fixes it, browser `big ok`.
- **Boundaries:** `s.name.split_once(..)`/`rsplit_once(..)` in the
  if-let tuple path is not supported (parser special case only for
  `MethodCall`, not `FieldMethodCall`); String patterns for
  `trim_matches`/`trim_start_matches`/`trim_end_matches` remain
  unsupported (char patterns only); mutating String field methods
  besides `push_str` remain out of scope. Frame unchanged: top **14,114**,
  `infer_methodcall` **13,051**, browser `big ok`. Regression
  `string_field_methods_and_chains_rustc_parity`: `run` **67108863**
  (26 checks: base field methods, trim/upper/lower/ascii/replace/
  replacen/repeat/trim_matches, field chains), `run2` **536870911**
  (29 checks: find/rfind/get/strip option chains, is_some/is_none/
  is_some_and/is_none_or/unwrap/unwrap_or/unwrap_or_default, locals,
  `if let Some` with else, two String fields) — rustc identical
  (compiles and runs) — plus two trap parities (`boom1`
  `s.name.find(\"zz\").unwrap()`, `boom2` `s.name.get(9..12).unwrap()`;
  rustc `true` x2, WASM 2x `unreachable`).
- **Numbers:** 1035 tests, selfhost **9/9** (`whole` **29,122,138 B**, valid),
  fixpoint **c2 == c3 = 29,127,136 B** (c1 29,127,795; 84.8 s), guest
  **1081/1438 MiB** (reserve 610), browser gz 3.45 MB (big ok), J5
  454 / 7,884 ms (max module 46,872 B), dist **29,127,795 B**
  (SHA `240d99ce…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1046 tests).

## v2.796 — Option<String> local comparisons and string chain methods

- **Option<&str>/Option<String> locals compare against string literals:**
  `o == Some("bc")`, `o != Some("x")`, `o == None`/`!= None`,
  `Some("bc") == o`, `Some(String::from("bc"))`, `Some(&var)`,
  `Some(var.as_str())`, `Some(var.clone())` now work on option locals
  stored as `__opt_String`: `Option<&str>` from
  `String::get(range)`/`strip_prefix`/`strip_suffix`/`Path::to_str()`,
  `Option<&String>` from `Vec<String>::first/last/get` and
  `HashMap`/`BTreeMap<String,String>::get` (with `Some(&var)`), and
  annotated `let o: Option<String> = Some(String::from(".."))`/`None`.
  Implementation: in the option comparison path (`infer_binary`), the
  enum variable detection records `opt_str_local =
  enum_is_opt_string(ei)`; in the Some branch, before scalar payload
  comparison, the argument is materialised via `str_slots` and compared
  using `BUILTIN_STR_EQ_IDX` on payload ptr/len (`obase+1`/`obase+2`)
  combined with the tag check (`tag == 1 && str_eq`); `!=` is the
  negation (so None correctly yields `!= Some(..)` true). Previously
  locals failed with "string-literal nur in ..."; direct chains were
  already covered in v2.789/v2.792/v2.795.
- **String chain methods on chain receivers:** `starts_with`, `ends_with`,
  `contains`, `eq_ignore_ascii_case` and `byte_at` (1 argument each) now
  also work when the receiver is itself a string-returning chain call:
  `s.trim().starts_with("A")`, `s.trim().ends_with("C")`,
  `s.trim().contains("bC")`, `s.trim().contains(&pat)`,
  `s.trim().contains('b')`, `s.trim().starts_with(' ')`,
  `s.trim().eq_ignore_ascii_case("abc")`,
  `s.trim().to_uppercase().starts_with("ABC")`,
  `s.trim().to_lowercase().contains("abc")`,
  `p.to_str().unwrap().starts_with("/a")`,
  `p.display().to_string().ends_with(".txt")`,
  `p.to_string_lossy().contains(".txt")`,
  `p2.with_extension("md").display().to_string().ends_with(".md")`,
  and empty string/pattern cases. Implementation: new fallback at the
  end of `infer_chain` (after path-specific `ends_with`/`starts_with`
  branches have already taken over): when `is_str_operand(&rce)` holds,
  the receiver is materialised via `str_slots` into a temporary 3-slot
  string (`\u{1}sc<slot>`, `CompositeId::Str`, immutable; pending
  assignments + synthetic `MethodCall`) and delegated to
  `infer_methodcall`; the env binding is removed afterwards. Mutating
  string methods on temporary chain receivers remain rejected.
  Boundary: FieldMethodCall receiver chains such as
  `s.name.trim().starts_with(..)` are not recognised as string operands
  (remain errors).
- **Numbers:** 1034 tests, selfhost **9/9** (`whole` **29,087,458 B**, valid),
  fixpoint **c2 == c3 = 29,092,455 B** (c1 29,093,115; 147.6 s), guest
  **1080/1436 MiB** (reserve 612), browser gz 3.45 MB (big ok), J5
  454 / 8,276 ms (max module 46,872 B), dist **29,093,115 B**
  (SHA `7ae98abd…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1045 tests). Frame top 14,114 (+211), `infer_methodcall`
  unchanged 13,051.

## v2.795 — Path rest: expression chains, PathBuf::new/as_path, path helpers

- **The Path rest is closed:** `Path`/`PathBuf` chains such as
  `p.display().to_string()`, `p.to_str().unwrap()`,
  `p.file_name().unwrap().to_str().unwrap()`,
  `p.parent().unwrap().display().to_string()`,
  `p.with_extension("md").to_str().unwrap()`, `p.to_string_lossy()` and
  `p.as_os_str().to_string_lossy()` now work directly in expression/
  condition context (`if ... == "..."`), not only as
  `let s: String = ...`. `PathBuf::new()` yields the empty path
  (previously "unknown function"), `as_path()` is available as identity
  (incl. path marker propagation); unannotated `let ap = b.as_path();` is
  recognised as a string/path (`try_let_option` allowlist). Path helper
  injection in `prepare` (`__wrs_path_*`) now also triggers for sources
  that only use `PathBuf::from(` (previously e.g.
  `__wrs_path_ends_with` was missing without `Path::new`).
- **`Path::to_str()` is additionally wired as a complete `Option<&str>`
  source** (`str_opt_chain_src`): `.is_some()`, `.is_none()`,
  `.is_some_and(|s| ..)`/`.is_none_or(|s| ..)` (lazy, string-view bind),
  `.unwrap()`/`.expect("msg")`, `.unwrap_or("..")`,
  `.unwrap_or_default()`, `== Some("..")`/`!= Some(..)`/`== None`
  (direct), annotated `let o: Option<&str> = p.to_str();` and
  unannotated `let o = ...`, and `if let Some(s) = ...` incl. else (new
  statement helper `iflet_str_opt_chain` in `check_stmt`, translating
  `str_opt_chain_src` sources via `opt_str_chain_parts` into tag and
  string-view bindings). Extended: `is_str_operand` (MethodCall/Chain
  `display`/`as_path`, chain-unwrap with `to_str`/`as_os_str`, call
  `PathBuf::new`), `is_path_expr` (`as_path`), `str_slots`
  (`PathBuf::new` empty string, `as_path` identity), `check_let_str_fill`
  (`PathBuf::new`/`as_path`), `lib.rs` `src_has_path_ends`
  (`PathBuf::from(`). Boundaries: Option<&str> locals with
  `== Some("literal")`/`!= Some(...)` remain the pre-existing gap
  (direct chains `p.to_str() == Some(..)` work); general string chain
  methods on chain receivers (`s.trim().starts_with(..)`,
  `p.to_str().unwrap().starts_with(..)`) remain a boundary; `as_path()`
  is also accepted on Path values (`Path::new` variables) as subset
  extension (rustc 1.100 only stabilises `as_path` on PathBuf; the oracle
  uses PathBuf::as_path). Frame unchanged (`infer_methodcall` **13,051**,
  top frame **13,903**), browser big ok. Regression
  `path_display_and_pathbuf_rest_rustc_parity`: part A (only
  `PathBuf::from`, no `Path::new` source) `run` **266338303**, `run2`
  **524287** plus two trap parities (`boom1` `PathBuf::from("/")`
  file_name unwrap, `boom2` `PathBuf::from("a/b")`
  strip_prefix("c") unwrap; rustc `true` x2, WASM 2x `unreachable`);
  part B (`Path::new` + `PathBuf::new`) `run` **1073217535**, `run2`
  **255** — 56 checks in total over expression chains, `to_str` option
  chains/Option<&str> locals/if-let, `PathBuf::new`/push/pop/
  set_extension/as_path and path helpers without `Path::new` (rustc
  identical; compiles and runs).
- **Numbers:** 1033 tests, selfhost **9/9** (`whole` **29,065,497 B**, valid),
  fixpoint **c2 == c3 = 29,070,494 B** (c1 29,071,154; 105.8 s), guest
  **1080/1436 MiB** (reserve 612), browser gz 3.45 MB (big ok), J5
  454 / 18,701 ms (max module 46,872 B), dist **29,071,154 B**
  (SHA `1a0b5154…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1044 tests).

## v2.794 — Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH

- **D4 time rest closed:** `Duration::MAX` is available as a constant
  (parser special case like `Duration::ZERO` -> `Expr::Call`, typecheck
  `duration_call` returns the `i64::MAX` max sentinel; the existing
  `as_secs` sentinel logic, `checked_add`/`checked_mul` None and
  `saturating_add` stay consistent; rustc parity verified for `>`,
  `is_zero`, `checked_add(1s).is_none`, `checked_mul(2).is_none`,
  `saturating_add(1s) == MAX` and `as_secs() > 0`; the exact u64 value of
  `as_secs()` is not representable in the i64-nanos model — documented
  boundary). `Duration::div_duration_f64(rhs)` and
  `div_duration_f32(rhs)` added (`is_duration_method` + `duration_method`
  branch + chain-numm branch, helper `dur_div_duration`: cast both
  i64-nanos to f64/f32 and divide; division by ZERO yields inf like
  rustc, no trap; ratios via from_secs/from_millis exact).
  `SystemTime::UNIX_EPOCH` is now usable as expression/let too (parser
  special case -> `Expr::Call`, `infer_call` args-empty -> i64 0);
  unannotated `let t = SystemTime::UNIX_EPOCH;`,
  `duration_since(SystemTime::UNIX_EPOCH)`, `checked_add`/`checked_sub`,
  `+`/`-` Duration and `SystemTime::now()` chains work; trap parity for
  backwards `duration_since` (rustc panic vs. unreachable). Boundary:
  `checked_sub` before UNIX_EPOCH differs from rustc's SystemTime (the
  i64 model returns None, rustc can represent pre-epoch times). Frame:
  top frame 13,880 -> **13,903** (+23), `infer_methodcall` unchanged
  **13,051**, browser big ok. Regression
  `duration_systemtime_rest_rustc_parity`: `run` **32767**, `run2` **511**
  (rustc identical; compiles and runs) covering div_duration f64/f32
  (variable, call and ms/1s ratios), from_secs_f64/f32/subsec/as_nanos/
  as_secs_f64/f32, ZERO/MAX, MAX checked_add/checked_mul/saturating_add,
  SystemTime::UNIX_EPOCH duration_since/checked_add/checked_sub/`+`/`-`
  and now()-elapsed/checked_add — plus two trap parities (`boom1`
  UNIX_EPOCH.duration_since(future) unwrap, `boom2` now.duration_since
  (future) unwrap; rustc `true` x2, WASM 2x `unreachable`).
- **Numbers:** 1032 tests, selfhost **9/9** (`whole` **29,034,767 B**, valid),
  fixpoint **c2 == c3 = 29,039,764 B** (c1 29,040,424; 118.3 s), guest
  **1079/1435 MiB** (reserve 613), browser gz 3.45 MB (big ok), J5
  454 / 10,427 ms (max module 46,872 B), dist **29,040,424 B**
  (SHA `5f8f3d37…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1043 tests).

## v2.793 — String split_once/rsplit_once option chains, tuple locals and unwrap_or

- **`String::split_once(pat)` / `rsplit_once(pat)` are now fully usable as
  Option tuples:** direct chains `.is_some()`, `.is_none()`,
  `.is_some_and(|(a, b)| pred)` and `.is_none_or(|(a, b)| pred)` (tuple
  closure patterns, `_` per element or single `|_|`, lazy on None with
  lazy counters verified; also on struct-field and chain receivers),
  annotated `let p: Option<(&str, &str)> = s.split_once(":");` (and
  rsplit_once, incl. is_some/is_none/predicates/if-let `Some((a, b))`),
  predicates on Option tuple locals (`__opt_@tup(..)` enums with two
  string fields: annotated/unannotated from split_once and
  `Some(("x", "y"))`/`None` literals) and in the let-tuple path
  `let (a, b) = s.split_once(..).unwrap_or((x, y));` (also rsplit_once,
  eagerly evaluated string defaults as literal/variable/`as_str()`
  forms; unwrap/expect trap path unchanged).
  Implementation: `split_once_expr_parts` (receiver MethodCall/
  FieldMethodCall/Chain + separator validation) and `split_once_opt_emit`
  (scan + 5-slot option `__opt_@tup(String,String)`: tag, ptr1, len1,
  ptr2, len2) extracted from `try_let_split_once_opt`; hook in
  `check_let_opt` for annotated tuple locals (`parse_opt_tuple` +
  `tup_ty_at`, 2x `Ty::Str`); new helper `split_once_opt_chain` (5-slot
  temp, tag==1 condition, closure pattern binds a/b as string views at
  base+1/base+3, pending isolation saved_outer/bpre, If assignment for
  is_some_and/is_none_or); hooks in the `infer_chain` top block
  (is_some/is_none) and pred block (is_some_and/is_none_or); tuple
  branch in `opt_pred_slots` for `__opt_@tup(..)` locals with two string
  fields; `split_once_lettuple` extended by `unwrap_or((d1, d2))`
  (`split_once_pattern` validation of defaults, `If(fd >= 0)` with
  parts vs. defaults, mut/env unchanged). Boundary: direct chains
  `.unwrap()`/`.unwrap_or()` as general tuple expression are not
  included (only let-tuple/predicates/is_some/is_none); direct
  `tlist[0].0` reads in the compiler source replaced by `tup_ty_at`
  (selfhost subset). Frame: top frame 13,840 -> **13,880** (+40),
  `infer_methodcall` unchanged **13,051**, browser big ok. Regression
  `split_once_opt_chains_locals_rustc_parity`: `run` **16777215**,
  `run2` **4193791** (rustc identical; compiles and runs) covering
  direct chains incl. lazy counters, if-let Some/else on call,
  struct-field receiver, multi-separator left/right semantics,
  annotated/unannotated/literal Option tuple locals with predicates and
  let-tuple unwrap_or with literal and `as_str()` defaults — plus two
  trap parities (`boom1` let-tuple split_once missing unwrap, `boom2`
  rsplit_once missing expect; rustc `true` x2, WASM 2x `unreachable`).
- **Numbers:** 1031 tests, selfhost **9/9** (`whole` **29,016,142 B**, valid),
  fixpoint **c2 == c3 = 29,021,139 B** (c1 29,021,799; 119.9 s), guest
  **1078/1434 MiB** (reserve 614), browser gz 3.45 MB (big ok), J5
  454 / 9,581 ms (max module 46,872 B), dist **29,021,799 B**
  (SHA `7fcaba45…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1042 tests).

## v2.792 — Option<String> values for map insert/remove, == None on Option<String>

- **The v2.791 boundary "String values in maps for insert/remove chains"
  is closed:** `HashMap<String, String>::remove(k)`,
  `HashMap<String, String>::insert(k, v)` and the BTreeMap counterparts
  expose their `Option<String>` return values to all chains and locals
  via the existing `__opt_String`/`opt_str_chain_parts` paths:
  `.is_some()`, `.is_none()`, `.unwrap()`/`.expect("msg")` (**trap
  `unreachable` on None**, i.e. remove missing or insert new; rustc panic
  parity), `.unwrap_or("..")`/`unwrap_or(String::from(..))` (eager),
  `.unwrap_or_default()` (empty string), `.unwrap_or_else(|| ..)` (lazy,
  closure only in the None branch), `.is_some_and(|s| ..)`/
  `.is_none_or(|s| ..)` (lazy on None, string-view bind or `_`),
  Option comparison `== Some("..")`/`!= Some(..)`/`== None` (incl. on
  locals), existing `if let Some(s) = m.remove(..)`/`m.insert(..)`,
  annotated (`let x: Option<&str>` / `Option<String>`) and unannotated
  Option locals (`try_let_hm_mut_opt` String fallback on 4-slot
  `__opt_String`). Mutation matches rustc: `remove` deletes and returns
  the old string, `insert` overwrites (Some old value) or appends (None);
  the key expression is evaluated exactly once, the value eagerly; the
  map must be mutable (clear German message otherwise).
  Implementation: new helper `hm_mut_str_opt_parts` (layout/mut/arity,
  key slots kps/kls, value slots nvp/nvl for insert, `hm_find_key_tv`
  scan, tag/old-ptr/old-len slots, If with LoadAt-old + StoreAtTy-new or
  MemCopy/len-- for remove and VecPushComp with 4 element slots in the
  insert-None branch); `str_opt_chain_src` recognises map insert/remove
  with `vslots.len() == 2`; `opt_str_chain_parts` branch calls
  `hm_mut_str_opt_parts` once and returns (tag, old-ptr, old-len).
- **Additionally closed: `== None` (and `!= None`) on direct
  `Option<String>` sources.** The option-comparison classification now
  has a `str_opt_chain_src` branch in the None path **before** the generic
  call/method-call inference, so `s.get(9..12) == None`,
  `s.strip_prefix(..) == None`, `s.strip_suffix(..) == None`,
  `Vec<String>::first/last/get == None`,
  `HashMap`/`BTreeMap<String,String>::get == None` and map string
  remove/insert `== None` work directly (the v2.789 note "== None on
  Option<String> sources remains a boundary" is lifted). Boundary:
  `get_mut` remains scalar-only. Frame unchanged (`infer_methodcall`
  **13,051**, top frame **13,840**), browser big ok. Regression
  `hashmap_string_mut_option_chains_rustc_parity`: `run` **536870911**,
  `run2` **1610612736** (rustc identical; compiles and runs) covering
  HashMap<String,String> remove chains incl. lazy/eager counters and
  unwrap_or_else, insert chains (overwrite/None/is_some_and/is_none_or/
  == Some/== None), Option locals annotated/unannotated incl.
  if-let-else, key variable/`&key`, BTreeMap equivalents, direct
  Option<String> comparisons (get/strip_prefix/strip_suffix/
  Vec<String>::first/Map-get == Some/None) — plus five trap parities
  (`boom1` HashMap<String,String> remove missing unwrap, `boom2` insert
  new expect, `boom3` BTreeMap remove missing unwrap, `boom4` remove
  local None unwrap, `boom5` insert local None expect; rustc `true` x5,
  WASM 5x `unreachable`).
- **Numbers:** 1030 tests, selfhost **9/9** (`whole` **28,908,726 B**, valid),
  fixpoint **c2 == c3 = 28,913,723 B** (c1 28,914,383; 106.4 s), guest
  **1075/1430 MiB** (reserve 618), browser gz 3.44 MB (big ok), J5
  454 / 10,403 ms (max module 46,872 B), dist **28,914,383 B**
  (SHA `2efd8e3c…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1041 tests).

## v2.791 — Map insert/remove option chains, locals and get_mut predicates

- **`HashMap::remove(k)`, `HashMap::insert(k, v)` and their BTreeMap
  counterparts (scalar values i32/i64/f32/f64/bool; string keys
  literal/variable/`&key`) now expose their Option return values to all
  chains and locals:** `.is_some()`, `.is_none()`, `.unwrap()`/
  `.expect("msg")` (**trap `unreachable` on None**, i.e. remove on a
  missing key or insert on a new key; rustc panic parity), `.unwrap_or(d)`
  (eager), `.unwrap_or_default()` (0/false), `.unwrap_or_else(|| ..)`
  (lazy, closure only in the None branch), `.is_some_and(|v| pred)`/
  `.is_none_or(|v| pred)` (lazy on None), Option comparison
  `== Some(v)`/`== None` (incl. on locals), existing
  `if let Some(old) = m.remove(..)`/`m.insert(..)`, and annotated /
  unannotated Option locals (`let o: Option<i32> = m.remove("a");` /
  `let o = m.remove("a");` via `tr_hit`/`opt_method_temp` hook and
  `try_let_hm_mut_opt`). Mutation matches rustc: `remove` deletes the
  entry and returns the old value; `insert` overwrites and returns the
  old value (Some) or appends (None). The key expression is evaluated
  exactly once (materialised into slots; side-effect counter verified),
  the value eagerly; the map must be mutable (clear German message
  otherwise). Implementation: `hm_find` split into `hm_find` (str_slots +
  `hm_find_key_tv`) and `hm_find_key_tv` (pre-built key pair); new helper
  `hm_mut_opt_temp` (layout/arity/mut checks, key slots, value slot for
  insert, `hm_find_key_tv` scan, tag/value slots, If with LoadAt+StoreAtTy
  or MemCopy/len-- for remove and VecPushComp in the insert-None branch);
  helper `hm_mut_call_parts` (out-params, selfhost-compliant without Vec
  tuple), `hm_mut_opt_chain` (uses `opt_chain_finish`), hooks in the
  `infer_chain` top and pred blocks; `opt_method_temp` hook for
  insert/remove (option comparison + annotated let via `tr_hit`);
  `try_let_hm_mut_opt` for the unannotated let (`__opt_<scalar>`).
- **`get_mut(k)` predicates on maps:** `.is_some()`, `.is_none()`,
  `.is_some_and(|v| pred)`/`.is_none_or(|v| pred)` for scalar values via
  `hm_get_opt_temp_ex` (allow_mut) + `get_mut_pred_chain`; existing
  `if let Some(v) = m.get_mut(..) { *v += ..; }` is unchanged; other
  chain methods on `get_mut` (unwrap/expect/unwrap_or*/...) are rejected
  with a clear German message (no silent value-copy miscompile).
  Boundaries: String values in maps for insert/remove chains (existing
  if-let unchanged), `get_mut` locals and unwrap. Frame: top frame
  13,760 -> **13,840** (+80), `infer_methodcall` unchanged **13,051**,
  browser big ok. Regression
  `hashmap_insert_remove_option_chains_rustc_parity`: `run` **2130706432**,
  `run2` **32767** (rustc identical; compiles and runs) covering remove
  chains (is_some/is_none/unwrap/expect/unwrap_or/unwrap_or_default/
  is_some_and/is_none_or incl. lazy counters/unwrap_or_else), insert
  chains (overwrite/None/is_none_or/is_some_and/unwrap_or_else), Option
  locals (annotated/unannotated, == Some/None, if-let-else), BTreeMap,
  i64/f64/bool values, key side effect once, key variable/`&key`,
  get_mut predicates incl. lazy counters, if-let mutation + map value
  check — plus six trap parities (`boom1` HashMap remove missing unwrap,
  `boom2` remove missing expect, `boom3` insert new unwrap, `boom4`
  BTreeMap remove missing unwrap, `boom5` insert new expect, `boom6`
  remove local None unwrap; rustc `true` x6, WASM 6x `unreachable`).
- **Numbers:** 1029 tests, selfhost **9/9** (`whole` **28,843,376 B**, valid),
  fixpoint **c2 == c3 = 28,848,373 B** (c1 28,849,033; 99.2 s), guest
  **1073/1427 MiB** (reserve 621), browser gz 3.43 MB (big ok), J5
  454 / 10,513 ms (max module 46,872 B), dist **28,849,033 B**
  (SHA `441443bb…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1040 tests).

## v2.790 — String::find/rfind option chains and locals

- **`String::find(pat)` and `String::rfind(pat)`** (string literal, string
  variable, `&str` values, char patterns `'b'`) are now fully usable in
  Option chains and Option locals: `.is_some()`, `.is_none()`, `.unwrap()`/
  `.expect("msg")` (**trap `unreachable` on None**, rustc panic parity),
  `.unwrap_or(d)` (eager, default materialised into a slot),
  `.unwrap_or_default()` (0), `.unwrap_or_else(|| ..)` (lazy, closure only
  in the None branch), `.is_some_and(|i| pred)`/`.is_none_or(|i| pred)`
  (lazy on None, payload bind or `_`), existing option comparison
  `== Some(k)`/`== None`/`!= Some(..)` (now also on the new locals),
  `if let Some(i) = ...` incl. else, annotated `let o: Option<usize> = s.find(..)`
  / `let o: Option<i32>` and unannotated `let o = s.find(..)` (using the
  `__opt_i32` enum, tag and normalised payload 0 on None). Previously
  only `is_some`/`is_none`/`unwrap_or` on find/rfind chains were covered;
  new are `unwrap`/`expect`/`unwrap_or_default`/`unwrap_or_else`/
  `is_some_and`/`is_none_or` directly on find/rfind plus the locals.
  Implementation: the tail of `vec_opt_chain` (is_some/is_none/unwrap/
  expect/unwrap_or/unwrap_or_default/unwrap_or_else/is_some_and/
  is_none_or incl. lazy closure pending isolation) was extracted as shared
  helper `opt_chain_finish`; new helper `find_opt_chain` uses
  `str_find_expr` + `str_find_option_base` (scan, tag `fd >= 0`, found
  index) and delegates to opt_chain_finish; hooks in the `infer_chain`
  top block and the is_some_and/is_none_or pred block; helper
  `try_let_find_opt` for the unannotated let (called in
  `check_let_unnannotated` before `try_let_str_opt`) and hook in
  `check_let_opt` for `!is_named && elem == Ty::I32 && str_find_expr`.
  **Pending isolation bugfix:** `opt_pred_slots` and
  `opt_string_pred_slots` (is_some_and/is_none_or on Option locals)
  called `take_pending()` only after the closure body without saving
  existing pending statements first, swallowing earlier pendings (e.g.
  the result assignment of the left `&&` operand) into the closure's If
  branch — on None the left operand was skipped
  (`o.is_some_and(..) && e.is_some_and(..) == false` failed). Fix: save
  pendings into `saved_outer` before the closure body and restore them
  after `take_pending()` before pushing the If. Applies to scalar and
  Option<String> locals; combined `&&` predicates are now rustc-equal.
  Boundaries: `FieldMethodCall` receivers (`r.name.find(..)`) remain the
  field-string boundary; intermediate counters after a closure call in
  the same `&&` expression remain subject to the pending model (laziness
  verified in separate branches as usual). Frame: top frame 13,720 ->
  **13,760** (+40), `infer_methodcall` unchanged **13,051**, browser big
  ok. Regression `str_find_option_chains_locals_rustc_parity` =
  **134184959** (26 checks: find/rfind is_some/is_none/unwrap/expect/
  unwrap_or/unwrap_or_default, unwrap_or_else lazy counter,
  is_some_and/is_none_or incl. lazy counters, == Some/None, unannotated
  and annotated Option<usize>/Option<i32> locals incl. combined `&&`
  predicates, if-let-else, empty strings/patterns, char patterns; rustc
  134184959/134184959) plus four trap parities (`boom1` find local None
  unwrap, `boom2` rfind annotated Option<usize> None expect, `boom3`
  direct find None unwrap, `boom4` direct rfind None expect; rustc `true`
  x4, WASM 4x `unreachable`).
- **Numbers:** 1028 tests, selfhost **9/9** (`whole` **28,735,250 B**, valid),
  fixpoint **c2 == c3 = 28,740,250 B** (c1 28,740,907; 87.2 s), guest
  **1070/1423 MiB** (reserve 625), browser gz 3.42 MB (big ok), J5
  454 / 8,566 ms (max module 46,872 B), dist **28,740,907 B**
  (SHA `081735ed…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1039 tests).

## v2.789 — Option<String> container chains (Vec<String> / Map-String)

- **The remaining string-container boundaries from v2.787/v2.788 are
  closed:** `Vec<String>::first()`, `Vec<String>::last()`,
  `Vec<String>::get(i)` (scalar index evaluated once into a slot, bounds
  `0 <= i < len` without trapping) and
  `HashMap<String, String>::get(k)` / `BTreeMap<String, String>::get(k)`
  (key literal, string variable, `&key`) now deliver `Option<String>`
  values directly in all chains. They run over the existing
  `__opt_String` helpers (`str_opt_chain_src`, `opt_str_chain_parts`,
  `str_opt_chain_bool`): `.is_some()`, `.is_none()`, `.unwrap()`/
  `.expect("msg")` (**trap `unreachable` on None/OOB or missing key**,
  rustc panic parity), `.unwrap_or(d)` (eager, default materialised into
  a slot), `.unwrap_or_default()` (empty string, subset extension since
  rustc's `Option<&String>`/`Option<&T>` has no `Default`),
  `.unwrap_or_else(|| ..)` (lazy, closure only in the None branch incl.
  block body and `&fallback`), `.is_some_and(|s| ..)`/`.is_none_or(|s| ..)`
  (lazy on None, payload bind or `_`), Option comparison
  `== Some("..")`/`!= Some(..)` (`is_strchain` extended by
  `str_opt_chain_src(&oe_v)`), existing `if let Some(t) = ...` incl. else,
  annotated `let o: Option<&str> = v.first();` and unannotated
  `let o = v.get(1);` (`try_let_str_opt`/`check_let_opt` paths). The
  unwrapped value is a string view with all string operations (`==`,
  `len()`, `as_str()`, `starts_with` on a bound `let`). `== None` on
  Option<String> sources remains the pre-existing boundary (sources are
  covered via `is_none()`, `unwrap_or("..")` etc.). Implementation:
  `str_opt_chain_src` additionally recognises `Vec(Ty::Str)` for
  `first`/`last`/`get` and maps with `hm_entry_sid >= 0`, `!is_hs_kind`
  and `hm_layout().vslots.len() == 2` for `get`; `opt_str_chain_parts`
  builds tag/ptr/len from `If(len > 0)` for Vec<String> first/last (loads
  elem `Ty::Str` off 0/4), index slot + bounds If for Vec<String> get
  (loads off 0/4 only in the valid branch), and `hm_find` scan with
  `LoadAt` off `voff`/`voff+4` only in the `found==1` branch for map
  string get; option comparison check extended by
  `str_opt_chain_src`. Frame unchanged (`infer_methodcall` **13,051**,
  top frame **13,720**), browser big ok. Regression
  `optstr_container_chains_rustc_parity` = **67108863** (26 checks:
  Vec<String> first/last/get is_some/is_none/unwrap/expect/unwrap_or
  (+fallback reference), unwrap_or_else lazy counter, is_some_and/
  is_none_or incl. lazy counters, == Some(&String)/!= Some, annotated
  Option<&String>/Option<&str> local, if-let-else, index side effect
  once, HashMap/BTreeMap<String,String> get with all chain methods, key
  variable/`&key`, `&fallback`, HashMap equivalents; rustc
  67108863/67108863) plus five trap parities (`boom1` Vec<String> first
  unwrap empty, `boom2` Vec<String> get(5) expect OOB, `boom3`
  HashMap<String,String> missing unwrap, `boom4` HashMap missing expect,
  `boom5` BTreeMap<String,String> missing unwrap; rustc `true` x5, WASM
  5x `unreachable`).
- **Numbers:** 1027 tests, selfhost **9/9** (`whole` **28,687,708 B**, valid),
  fixpoint **c2 == c3 = 28,692,708 B** (c1 28,693,365; 79.9 s), guest
  **1069/1420 MiB** (reserve 628), browser gz 3.42 MB (big ok), J5
  454 / 8,469 ms (max module 46,872 B), dist **28,693,365 B**
  (SHA `07683498…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1038 tests).

## v2.788 — HashMap/BTreeMap get option chains

- **`HashMap::get(k)` and `BTreeMap::get(k)` (scalar values; string keys)
  now return their Option directly in chains** instead of only in
  `if let Some(x) = m.get(k)`: `.is_some()`, `.is_none()`, `.unwrap()`/
  `.expect("msg")` (**trap `unreachable` on missing key**, rustc panic
  parity), `.unwrap_or(d)` (eager, default materialised into a slot),
  `.unwrap_or_else(|| ..)` (lazy, closure only in the None branch),
  `.is_some_and(|x| pred)`/`.is_none_or(|x| pred)` (lazy on None, `x`
  payload bind or `_`), Option comparison `== Some(&v)`/`== None`,
  existing `if let Some(x) = m.get(k)`, and annotated
  `let o: Option<&i32> = m.get("a");` (`tr_hit` in `check_let_opt`).
  Key literals, string variables and `&key` work; values may be scalar
  (i32/i64/f32/f64/bool). `.unwrap_or_default()` returns the scalar zero
  value (subset extension: rustc's `Option<&T>` has no `Default`).
  `HashMap<String, String>` values remain a boundary (helper checks
  `vslots.len() == 1`; baseline unchanged); `get_mut` stays on the
  existing path. Implementation: helper `hm_get_opt_temp` (checks
  `hm_entry_sid`, skips HashSets and multi-slot values via `hm_layout`,
  calls `hm_find` for scan/hit, pushes scan statements, allocates
  tag/value slots with zero default and loads the value via `LoadAt` only
  in the `found==1` branch), extension of `vec_opt_chain` (recognises
  mapping-get with 1 argument beside Vec-get and calls hm_get_opt_temp
  instead of vec_opt_method_temp), `opt_method_temp` hook for get
  (Option comparison, if-let, annotated let). **Comparison route
  generalised:** the previous `vec_get0` special case in option
  comparison classification was replaced by `str_get0 =
  str_opt_chain_src(&oe_v)`, so `m.get("a") == Some(&5)` and
  `v.get(1) == Some(20)` go through `opt_method_temp`, while
  `s.get(a..b) == Some("..")` keeps the string-get route. Frame
  unchanged (`infer_methodcall` **13,051**, top frame **13,720**),
  browser big ok. Regression `hashmap_get_option_chains_rustc_parity` =
  **2097151** (21 checks: is_some/is_none, unwrap/expect, unwrap_or
  Some/None, unwrap_or_else lazy counter, is_some_and/is_none_or incl.
  lazy counters, == Some(&v)/None, annotated Option<&i32> local,
  i64/f64 values, key variable/`&key`, BTreeMap equivalents, if-let-else,
  sequential lookups, overwrite lookup; rustc 2097151/2097151) plus four
  trap parities (`boom1` HashMap missing unwrap, `boom2` HashMap missing
  expect, `boom3` BTreeMap missing unwrap, `boom4` BTreeMap missing
  expect; rustc `true` x4, WASM 4x `unreachable`).
- **Numbers:** 1026 tests, selfhost **9/9** (`whole` **28,655,048 B**, valid),
  fixpoint **c2 == c3 = 28,660,048 B** (c1 28,660,705; 83.2 s), guest
  **1067/1418 MiB** (reserve 630), browser gz 3.41 MB (big ok), J5
  454 / 8,448 ms (max module 46,872 B), dist **28,660,705 B**
  (SHA `0bac6e2b…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1037 tests).

## v2.787 — Vec first/last/get option chains

- **`Vec::first()`, `Vec::last()` and `Vec::get(i)` (also `VecDeque::get`)
  now support all Option chain methods** for scalar elements (non-heap;
  BinaryHeap remains limited to its existing methods). Newly covered:
  `.expect("msg")` (**trap `unreachable` on None/OOB**, rustc panic
  parity), `.unwrap_or_else(|| ..)` (lazy), `.is_some_and(|x| pred)` /
  `.is_none_or(|x| pred)` (lazy on None, `x` payload bind or `_`),
  Option comparison `== Some(&value)`/`== None` (including a new
  `vec_get0` guard in option-comparison classification so
  `v.get(i) == Some(..)` is not misrouted to the string-get route),
  annotated `let o: Option<&i32> = v.first();`/`v.get(i);` (`tr_hit` in
  `check_let_opt`). `.unwrap_or_default()` returns the scalar zero value
  (subset extension: rustc's `Option<&T>` has no `Default`).
  `Vec::get(i)` evaluates the index expression exactly once into a slot
  (side-effect counter verified), checks `0 <= i < len` without trapping
  and loads only in the valid branch; `first`/`last` check `len > 0`.
  Elements are scalar (i32/i64/f32/f64/bool/u8); `Vec<String>::first/
  last/get` remains a boundary (helper skips string vectors; baseline
  unchanged). Implementation: `vec_opt_method_temp` (method list +
  `first`/`last`/`get`, argument validation, `get_idx` slot, `run_cond`
  = bounds for get or `len > 0`, first/last branches before the heap
  scan), `vec_opt_chain` (source detection incl. get with 1 argument,
  forwards inner args), `opt_method_temp` hook moved before the
  empty-args check, `tr_hit` list extended. Frame unchanged
  (`infer_methodcall` **13,051**, top frame **13,720**), browser big ok.
  Regression `vec_first_last_get_rustc_parity` = **1073741823** (30
  checks: first/last/get is_some/is_none/unwrap/expect/unwrap_or incl.
  None/Some references, unwrap_or_else lazy counter, is_some_and/
  is_none_or incl. lazy counters on None/Some, == Some(&..)/== None,
  annotated `Option<&i32>`/`Option<&i64>` locals, Vec<i64>/Vec<f64>,
  VecDeque::get, index side effect once, if let Some/else, simultaneous
  locals; rustc 1073741823/1073741823) plus five trap parities (`boom1`
  first unwrap empty, `boom2` last expect empty, `boom3` get(5) unwrap
  OOB, `boom4` get(5) expect OOB, `boom5` VecDeque get(0) unwrap empty;
  rustc `true` x5, WASM 5x `unreachable`).
- **Numbers:** 1025 tests, selfhost **9/9** (`whole` **28,626,697 B**, valid),
  fixpoint **c2 == c3 = 28,631,697 B** (c1 28,632,354; 78.5 s), guest
  **1066/1417 MiB** (reserve 631), browser gz 3.41 MB (big ok), J5
  454 / 7,862 ms (max module 46,872 B), dist **28,632,354 B**
  (SHA `2c9b5db2…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1036 tests).

## v2.786 — Option<&str> locals for get/strip_prefix/strip_suffix

- **`String::get(range)` (open/inclusive), `strip_prefix(..)` and
  `strip_suffix(..)` can now be bound as annotated and unannotated
  `Option<&str>` locals** (`let o: Option<&str> = s.get(1..3);` /
  `let o = s.get(1..3);`), including chain receivers
  (`s.as_str().get(1..3)`), open/inclusive/empty/invalid ranges and empty
  prefix/suffix patterns. The local is materialised as a view (no copy,
  source unchanged) in the existing `__opt_String` enum (4 slots: tag,
  ptr, len, cap=0) via `opt_str_chain_parts`. All existing Option<String>
  local methods work on it: `.is_some()`, `.is_none()`, `.unwrap()`,
  `.expect("msg")` (**trap `unreachable` on None**, rustc panic parity),
  `.unwrap_or(d)` (eager — function-call defaults are evaluated; verified
  with a counter), `.unwrap_or_default()` (empty string),
  `.unwrap_or_else(|| ..)` (lazy, closure only in the None branch),
  `.is_some_and(|t| ..)`/`.is_none_or(|t| ..)` (predicate only on Some,
  None false/true, `_` allowed), `if let Some(t) = o` incl. else branch;
  the unwrapped value is a string view with all string operations (`==`,
  `len()`, `starts_with`/`ends_with` on a bound `let`). Option<&str>
  comparison against `Some("..")` remains subject to the existing
  Option<String> literal rule (direct chains `s.get(..) == Some("..")`
  stay available); field-method receivers (`r.name.get(..)`) remain a
  boundary (field string methods unchanged). Implementation: helper
  `try_let_str_opt` (recognises via `str_opt_chain_src`, allocates
  `__opt_String` slots, fills tag/ptr/len/cap from `opt_str_chain_parts`,
  defines the env var as `CompositeId::Enum`), called in
  `check_let_unnannotated` before `try_let_split_once_opt`, plus a hook in
  `check_let_opt` (annotated form, `!is_named && elem == Ty::Str`,
  pendings + cap=0). Frame unchanged (`infer_methodcall` **13,051**,
  top frame **13,720**), browser big ok. Regression
  `str_option_locals_rustc_parity` = **134217727** (27 checks: annotated/
  unannotated get Some/None, unwrap/expect/unwrap_or/unwrap_or_default,
  unwrap_or_else lazy and eager-default counters, is_some_and/is_none_or
  incl. lazy counters on None/Some, if let Some/else, open/inclusive/
  empty/invalid ranges, as_str chain, strip_prefix/suffix annotated+
  unannotated, empty patterns, string methods on unwrapped view,
  simultaneous locals; rustc 134217727/134217727) plus five trap parities
  (`boom1` unannotated get OOB unwrap, `boom2` unannotated get(3..1)
  expect, `boom3` strip_prefix mismatch unwrap, `boom4` annotated
  strip_suffix mismatch expect, `boom5` annotated get OOB unwrap; rustc
  `true` x5, WASM 5x `unreachable`).
- **Numbers:** 1024 tests, selfhost **9/9** (`whole` **28,614,498 B**, valid),
  fixpoint **c2 == c3 = 28,619,498 B** (c1 28,620,155; 82.1 s), guest
  **1065/1416 MiB** (reserve 632), browser gz 3.41 MB (big ok), J5
  454 / 7,888 ms (max module 46,872 B), dist **28,620,155 B**
  (SHA `62183f68…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1035 tests).

## v2.785 — Vec/VecDeque/LinkedList/BinaryHeap option method chains

- **Direct Option-returning methods on the Vec representation** (`pop`,
  `pop_front`, `pop_back`, `front`, `back`, `peek`; scalar elements):
  BinaryHeap `pop`/`peek` scan the maximum linearly (existing if-let
  scan), non-heap `pop` is `pop_back`, `peek` is BinaryHeap-only,
  `pop_front`/`pop_back`/`front`/`back` are rejected on BinaryHeap,
  mutating methods require a mutable variable, BinaryHeap requires numeric
  elements. The resulting Option values can be used directly with all
  chain methods: `.is_some()`, `.is_none()`, `.unwrap()`/`.expect("msg")`
  (**trap `unreachable` on None**, rustc panic parity), `.unwrap_or(d)`
  (**eager**: the default is materialised into a slot so function calls
  such as `dflt(&mut k)` are always evaluated; rustc parity),
  `.unwrap_or_default()` (0/0.0/false), `.unwrap_or_else(|| ..)` (lazy,
  closure only in the None branch), `.is_some_and(|x| pred)` /
  `.is_none_or(|x| pred)` (lazy on None, `x` as payload bind or `_`),
  Option comparison `== Some(..)`/`== None`/`!= Some(..)` (via
  `opt_method_temp`), `if let Some(x) = ...` (existing), and annotated
  `let o: Option<T> = v.pop();` (`tr_hit` in `check_let_opt`); an
  unannotated direct let remains rejected with a clear German message.
  Implementation: helpers `vec_opt_method_temp` (tag/value slots
  initialised to 0, `If(len > 0)` sets value/mutation and tag=1, heap
  scan; mut/heap guards) and `vec_opt_chain` (recognises the six sources,
  validates target type/arguments, builds If/result slot; lazy closures
  keep pending statements only in the matching branch), hooks at the
  start of `infer_chain` (top block for is_some/is_none/unwrap/expect/
  unwrap_or/unwrap_or_default/unwrap_or_else and is_some_and/is_none_or
  block), `opt_method_temp` hook for Option comparison/if-let/annotated
  let, `tr_hit` list in `check_let_opt`, and a specific direct-call error
  message. Frame: `infer_methodcall` 13,031 -> **13,051 locals**, top
  frame 13,680 -> **13,720** (+40), browser big ok. Regression
  `vec_deque_heap_option_methods_rustc_parity` = **2147483647** (31
  checks across Vec/VecDeque/LinkedList/BinaryHeap incl. i64/f64, lazy
  counters, eager unwrap_or counter, == Some/None, annotated let, if-let
  else; rustc dereferences Option<&T> receivers on VecDeque/LinkedList/
  BinaryHeap) plus six trap parities (`boom1` Vec pop unwrap, `boom2` Vec
  pop expect, `boom3` VecDeque pop_front unwrap, `boom4` LinkedList
  pop_front expect, `boom5` BinaryHeap peek unwrap, `boom6` BinaryHeap
  pop expect; rustc `true` x6, WASM 6x `unreachable`).
- **Numbers:** 1023 tests, selfhost **9/9** (`whole` **28,589,783 B**, valid),
  fixpoint **c2 == c3 = 28,594,783 B** (c1 28,595,440; 86.6 s), guest
  **1065/1416 MiB** (reserve 632), browser gz 3.40 MB (big ok), J5
  454 / 8,555 ms (max module 46,872 B), dist **28,595,440 B**
  (SHA `60712b54…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1034 tests).

## v2.784 — Option<&str> methods for get/strip_prefix/strip_suffix

- **The `Option<&str>` sources `s.get(..)` (open/inclusive ranges),
  `s.strip_prefix(..)` and `s.strip_suffix(..)` now support all Option
  chain methods** (in addition to `== Some(..)`/`!= Some`,
  `if let Some(..)`, `is_some()`/`is_none()`):
  - **`.unwrap()` / `.expect("msg")`** -> returns the slice; on None
    (get out-of-bounds/invalid range, strip_prefix/suffix without a
    match) it **traps `unreachable`** (rustc panic parity). **Latent bug
    fixed:** a failing `strip_prefix("xy").unwrap()` previously yielded a
    value instead of trapping (rustc panics).
  - **`.unwrap_or(d)`** (eager), **`.unwrap_or_default()`** (empty
    string), **`.unwrap_or_else(|| ..)`** (lazy — closure only in the
    None branch, 0/1 dummy parameter).
  - **`.is_some_and(|x| pred)` / `.is_none_or(|x| pred)`**: predicate only
    on Some (None: false/true), `x` as 2-slot string bind or `_`, bool.
  Path `strip_prefix` stays on the path route (`is_path_expr` guard in
  `str_opt_chain_src`); unannotated `let o = s.get(..)` remains a
  boundary (chains only). Implementation: helpers `str_opt_chain_src`
  (recognises get-range + strip_prefix/suffix on string receivers, not
  paths) and `str_opt_chain_bool`, reusing the existing
  `split_chain_unwrap_slots`/`or_slots`/`or_else_slots`/`pred_slots` on
  `opt_str_chain_parts`; hooks in `str_slots` (early unwrap/expect arm
  with trap, unwrap_or/unwrap_or_else arms, `str_unwrap_default_slots`),
  `is_str_operand` and `infer_chain` (is_some/is_none +
  is_some_and/is_none_or). **Selfhost subset fix:** `if let Range { .. }
  = &args0[0]` (disallowed reference if-let) replaced by temp `ag0` +
  `is_rg` flag; `#[allow(unused_assignments)]` restored on
  `opt_str_chain_parts` (0 build warnings). Frame: top frame 13,660 ->
  **13,680** (+20), `infer_methodcall` stays **13,031**, browser big
  ok. Regression `str_get_strip_option_methods_rustc_parity` =
  **2147483647** (31 checks: get unwrap/expect/unwrap_or/
  unwrap_or_default, open/inclusive ranges, == Some, if let,
  unwrap_or_else lazy counter Some/None, is_some_and/is_none_or lazy
  counter OOB/Some, is_some/is_none; strip_prefix/suffix unwrap/expect/
  unwrap_or/unwrap_or_default, is_some_and/is_none_or, is_some/is_none,
  unwrap_or_else lazy with counter, == Some; rustc 2147483647/2147483647)
  plus five trap parities (`boom1` get OOB unwrap, `boom2` get OOB
  expect, `boom3` strip_prefix mismatch unwrap, `boom4` strip_suffix
  mismatch expect, `boom5` get(3..1) unwrap; rustc
  `true true true true true`, WASM 5x `unreachable`).
- **Numbers:** 1022 tests, selfhost **9/9** (`whole` **28,474,080 B**, valid),
  fixpoint **c2 == c3 = 28,479,083 B** (c1 28,479,737; 104.7 s), guest
  **1061/1408 MiB** (reserve 640), browser gz 3.39 MB (big ok), J5
  454 / 8,593 ms (max module 46,872 B), dist **28,479,737 B**
  (SHA `90012953…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1033 tests).

## v2.783 — String::into_bytes, unannotated Vec<u8>, copy fix

- **`String::into_bytes()` works as annotated and unannotated let**
  (`let v: Vec<u8> = s.into_bytes();` / `let v = s.into_bytes();`) for
  variable, field and chain receivers (`s.clone().into_bytes()`,
  `format!(..).into_bytes()`) and returns an **own heap copy** (cap=len,
  mutation isolated from the string). An unannotated let also infers
  `Vec<u8>` for `as_bytes().to_vec()`, `bytes().collect()` (subset
  extension) and `bytes().to_vec()` (subset extension); field-method
  receivers (`r.name.as_bytes().to_vec()`) are supported annotated too.
  **Correctness fix (latent bug):** `to_vec()`/`collect()` on
  `bytes()`/`as_bytes()` previously returned a **view** into the string
  buffer (setting `v[0]` mutated the string) — it now copies via
  `bytes_collect_chain_build` (for method-call, field and chain
  receivers; direct `bytes()`/`as_bytes()` views stay views).
  `into_bytes()` on `Vec<u8>` bindings (e.g. the `FromUtf8Error` bind
  `e9.into_bytes()` in `string_from_utf8_error.rs`) stays on the existing
  `vec_ref` path (guards `skip_vb`/`skip_fb`). Implementation: U8 branch
  in `check_let_vec` (into_bytes -> `bytes_collect_chain_build`,
  field-inner bytes, copy instead of view), `vbytes_ok` detection in
  `check_let_unnannotated` (synthetic `Vec<u8>` let). Frame unchanged
  (`infer_methodcall` **13,031**, top frame **13,660**), browser big ok.
  Regression `string_into_bytes_to_vec_rustc_parity` = **32767** (15
  checks: into_bytes clone/len/idx, as_bytes().to_vec len/idx, mutation
  isolation (c[0]=120, s unchanged), bytes().collect annotated, "hi"
  byte sum 209, field into_bytes (clone), field as_bytes.to_vec with
  mutation, field bytes().collect, format! chain into_bytes, empty
  string, clone().into_bytes content; rustc 32767/32767). No new trap
  case (pure copies).
- **Numbers:** 1021 tests, selfhost **9/9** (`whole` **28,443,784 B**, valid),
  fixpoint **c2 == c3 = 28,448,787 B** (c1 28,449,441; 92.8 s), guest
  **1060/1407 MiB** (reserve 641), browser gz 3.39 MB (big ok), J5
  454 / 10,694 ms (max module 46,872 B), dist **28,449,441 B**
  (SHA `6239ff3e…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1032 tests).

## v2.782 — chars/bytes next_back, rev terminals, Option methods

- **Character/byte iteration on strings (`s.chars()`, `s.bytes()`)** now
  supports, besides `.next()`/`.last()`:
  - **`.next_back()`** (non-rev: last char/byte, same as `.last()`;
    `rev().next_back()`: first char/byte),
  - **`rev().next()`** (last char/byte), **`rev().last()`** (first
    char/byte) — DoubleEnded semantics: `use_last = (method != "next")
    XOR is_rev` (rustc-verified),
  - **Option methods** on all these chains: `.unwrap()` / `.expect("msg")`
    (**trap `unreachable` on None**, rustc panic parity),
    `.unwrap_or(default)` (eager), `.unwrap_or_default()` (0),
    `.is_some()`/`.is_none()` and Option comparison `== Some(x)`/`!= None`
    (for next_back/rev forms via the existing Option comparison route).
    ASCII/byte semantics of the `chars()` iteration stay as before (bytes
    as i32).
  Implementation: `str_chars_next_expr`/`str_chars_next_parts` recognise
  terminal methods `next`/`last`/`next_back` plus an optional `rev()`
  layer (source `chars`/`bytes` on method-call or chain receivers); new
  helper `str_chars_opt_chain` (tag check, trap guard for unwrap/expect,
  `If(tag==1, payload, default)` for unwrap_or/default, bool for
  is_some/is_none), called inside the existing hook block at the start
  of `infer_chain` (after `checked_duration_since_chain`). Frame:
  `infer_methodcall` stays **13,031**, top frame 13,640 -> **13,660**
  (+20), browser big ok. Regression
  `chars_bytes_next_back_rev_rustc_parity` = **16777215** (24 checks:
  next/last/next_back for chars and bytes, rev().next/last/next_back for
  both, unwrap/expect, unwrap_or, unwrap_or_default, is_none/is_some on
  empty/rev, second string "xy" with rev-next-unwrap, rev-next_back-bytes-
  unwrap, bytes-next_back-unwrap_or_default; rustc 16777215/16777215) plus
  three trap parities (`boom1` chars next_back unwrap empty, `boom2`
  chars rev next expect empty, `boom3` bytes next_back expect empty; rustc
  `true true true`, WASM 3x `unreachable`).
- **Numbers:** 1020 tests, selfhost **9/9** (`whole` **28,422,365 B**, valid),
  fixpoint **c2 == c3 = 28,427,368 B** (c1 28,428,022; 90.5 s), guest
  **1059/1406 MiB** (reserve 642), browser gz 3.39 MB (big ok), J5
  454 / 10,338 ms (max module 46,872 B), dist **28,428,022 B**
  (SHA `68bb9449…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1031 tests).

## v2.781 — Duration mul/div with f64/f32

- **`Duration::mul_f64(rhs)`, `.div_f64(rhs)`, `.mul_f32(rhs)` and
  `.div_f32(rhs)` work** for Duration variables and chain expressions
  (`Duration::from_secs(2).mul_f64(1.5)`, `z.div_f64(2.0).mul_f64(2.0)`);
  f32 factors are promoted to f64 — as in rustc
  (`from_nanos(1_000_000_001).mul_f32(1.0)` stays exact) — and computed
  in f64 nanoseconds (`+0.5`, cast to i64; rustc parity for all oracle
  cases; sub-nanosecond ties are a documented boundary). Guards **trap**
  (`unreachable`) on negative factors, NaN, division by zero/negative and
  result overflow (rustc panics as well; our i64 nanosecond limit is
  9.22e18 ns). Implementation: helper `dur_scale` (argument slot of type
  ft, f32->f64 cast, guard ifs, f64 mul/div, rounding, i64 cast),
  `is_duration_method` + `duration_method` branch before the empty-args
  check, numeric method list + `dur_expr_like` hook in `infer_chain`.
  Regression `duration_scale_f64_f32_rustc_parity` = **32767** (15 checks:
  mul_f64 2s*1.5=3s/as_millis, div_f64 3s/2=1.5s/subsec, 1ms*2.5=2.5ms
  as_nanos, mul_f32 1500ms*2=3s, div_f32 1s/4=250ms, mul_f32 1s*0.5=500ms,
  div_f64 1s/3=333333333ns, chained mul_f64/div_f64/mul_f32/div_f32,
  mul_f64(0.0) is_zero, nested chain div_f64->mul_f64; rustc
  32767/32767) plus four trap parities (`boom1` mul_f64(-1.0), `boom2`
  div_f64(0.0), `boom3` mul_f64(1e30), `boom4` div_f32(-2.0); rustc
  `true true true true`, WASM 4x `unreachable`). Frame: `infer_methodcall`
  stays **13,031**; top frame 13,613 -> **13,640** (+27), browser big ok.
- **Numbers:** 1019 tests, selfhost **9/9** (`whole` **28,390,224 B**, valid),
  fixpoint **c2 == c3 = 28,395,227 B** (c1 28,395,881; 94.8 s), guest
  **1058/1405 MiB** (reserve 643), browser gz 3.38 MB (big ok), J5
  454 / 10,159 ms (max module 46,872 B), dist **28,395,881 B**
  (SHA `d24e08ed…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1030 tests).

## v2.780 — Instant checked_duration_since direct chains

- **`Instant::checked_duration_since(other)` works directly in chains**
  (previously only as an `Option<i64>` local + `if let Some(..)`):
  `.is_some()` (recv >= arg, incl. equality), `.is_none()` (recv < arg),
  `.unwrap()` / `.expect("msg")` (**trap `unreachable` on None**, rustc
  panic parity; equality yields `Some(0)`), `.unwrap_or_default()`
  (0 on None), `.unwrap_or(d)` (eager, `d` on None) and
  `.unwrap_or_else(|| ..)` (lazy — closure only in the None branch, 0/1
  dummy parameter like the existing `unwrap_or_else` paths). Works with
  variable and chain receivers
  (`b.checked_duration_since(a).unwrap().as_secs()`, `a + Duration..`).
  Implementation: helper `checked_duration_since_chain` (receiver and
  argument each stored once in i64 slots `rslot`/`aslot`,
  `ge = rv >= av`, `diff = rv - av`; trap guard `rv < av -> Unreachable`
  for unwrap/expect; select via `If(ge, diff, default)` or lazy
  else-branch) and a hook at the start of `infer_chain` for the seven
  methods (foreign chains fall through with `ok=false`).
  **Selfhost subset fix:** the first draft assigned `da[0].clone()`
  directly to the enum local `arg_e` -> `enum-zuweisung in 'arg_e':
  enum-literal oder enum-variable nötig`; fixed with temp variables
  `pa0`/`pa1`. Frame: `infer_methodcall` stays **13,031**; top frame
  (`infer_chain`) 13,574 -> 13,613 (+39), browser big ok. Regression
  `instant_checked_duration_since_direct_chain_rustc_parity` = **524287**
  (19 checks: is_some/is_none incl. equality, unwrap/expect
  as_millis/subsec_millis/as_secs, unwrap_or_default/unwrap_or both
  branches, unwrap_or_else lazy with counter, equality unwrap is_zero and
  unwrap_or; rustc 524287/524287) plus two trap parities `boom1` (unwrap
  on None) and `boom2` (expect on None; rustc `true true`, WASM 2x
  `unreachable`).
- **Numbers:** 1018 tests, selfhost **9/9** (`whole` **28,366,336 B**, valid),
  fixpoint **c2 == c3 = 28,371,339 B** (c1 28,371,993; 89.6 s), guest
  **1057/1404 MiB** (reserve 644), browser gz 3.38 MB (big ok), J5
  454 / 10,481 ms (max module 46,872 B), dist **28,371,993 B**
  (SHA `e4340476…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1029 tests).

## v2.779 — Result local is_ok_and / is_err_and

- **`Result` locals (`@res(ok, err)` from `let r = f(..)` or annotated
  `let r: Result<i32, i32> = f(..)`) now support `.is_ok_and(|x| ..)`
  and `.is_err_and(|e| ..)`** with rustc semantics: the predicate runs
  **only on the matching tag** (`is_ok_and`: Ok branch, `is_err_and`:
  Err branch); the other state yields **false without a closure call**
  (lazy counter verified in both directions: Err -> `is_ok_and` does not
  call, Ok -> `is_err_and` does not call; `|_|` allowed). `x`/`e` is a
  scalar payload bind (Ok slot `base+1`, Err slot `base+1+ok_slots` via
  `payload_slots`); the closure must return bool. Implementation: the
  `@res` guard in `infer_methodcall` accepts both methods and delegates
  to the new helper `res_pred_slots` (marker parsing via
  `res_marker_names`, payload type via `payload_ty_from_name` — Ok for
  `is_ok_and`, Err for `is_err_and`, scalar only; payload env bind only in
  the matching branch, pendings only in the then branch, result slot via
  `new_i32_slot`, `tx_ifelse_void` with 0 in the else branch, returns
  `res == 1`). Frame `infer_methodcall`: 13,008 -> **13,031 locals**
  (+23, still below the 13,205 limit; browser big ok). Regression
  `result_local_pred_rustc_parity` = **2097151** (21 checks: Ok/Err
  `is_ok_and` true/false/eq, `|_| true` on Err -> false, `is_err_and` on
  Ok -> false, Err eq/>0, lazy counter both directions, `_` bump, i64
  payloads, annotated let; rustc 2097151/2097151). No new trap case (total
  predicates; the closure is not called on a non-matching tag, so no
  payload load).
- **Numbers:** 1017 tests, selfhost **9/9** (`whole` **28,307,908 B**, valid),
  fixpoint **c2 == c3 = 28,312,911 B** (c1 28,313,565; 76.0 s), guest
  **1055/1401 MiB** (reserve 647), browser gz 3.37 MB (frame 13,031, big
  ok), J5 454 / 7,510 ms (max module 46,872 B), dist **28,313,565 B**
  (SHA `d51734ca…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1028 tests).

## v2.778 — Option<String>::is_some_and / is_none_or

- **`Option<String>::is_some_and(|s| ..)` and `.is_none_or(|s| ..)` work**
  for `__opt_String` locals (previously only scalar Option payloads —
  `__opt_String` has payload `Ty::I32` + `payload_custom="String"` and
  hit the scalar guard). Rustc-conforming semantics: the predicate runs
  **only in the Some branch** (None: `is_some_and` -> false,
  `is_none_or` -> true — lazy counter verified); `x` is available as a
  **2-slot string bind** (`s.len()`, `s == "abc"`, `s.starts_with(..)`,
  `s.ends_with(..)`, `s.contains(..)`), `_` allowed; the closure must
  return bool. Implementation: helper `opt_string_pred_slots` (2-slot
  string bind via `env_define_multi` on `base+1`, closure body through
  `infer`, pendings only in the then branch, result slot +
  `tx_ifelse_void`), detected via `enum_is_opt_string(ei)` (name via
  `enum_name_idx` — the first draft read `self.enums[ei].name` and failed
  in the selfhost with the subset rule "element-feld 'name': nur
  skalar-subfelder direkt lesbar").
  **Frame reduction:** the first version added directly inside
  `infer_methodcall` raised the frame from 13,205 to 13,224 locals (+19)
  and made the browser smoke fail the big sample with `Maximum call stack
  size exceeded`; the whole `is_some_and`/`is_none_or` block (scalar +
  string) was therefore moved into the helper `opt_pred_slots`
  (`infer_methodcall` only calls `self.opt_pred_slots(base, kind, method,
  args, expected)`; the string branch dispatches to
  `opt_string_pred_slots`). Frame drops to **13,008 locals** (-197),
  browser big ok. Regression `option_string_pred_rustc_parity` =
  **131071** (17 checks: len Some/None is_some_and/is_none_or,
  starts_with/ends_with/contains, eq false, `_` lazy counter for
  is_some_and/is_none_or on None and Some, is_none_or Some true/false,
  counter stays unchanged on None; rustc 131071/131071, compiled and
  executed; rustc move semantics require fresh Option values per call).
  No new trap case (total predicates, the None branch loads no payload
  slots).
- **Numbers:** 1016 tests, selfhost **9/9** (`whole` **28,277,198 B**, valid),
  fixpoint **c2 == c3 = 28,282,201 B** (c1 28,282,855; 69.6 s), guest
  **1054/1400 MiB** (reserve 648), browser gz 3.37 MB (frame 13,008, big
  ok), J5 454 / 7,967 ms (max module 46,872 B), dist **28,282,855 B**
  (SHA `3856e063…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1027 tests).

## v2.777 — split next_back and rsplit_terminator char patterns

- **`.next_back()` works on the DoubleEnded iterators of the
  `split_next_last` family:** `split_whitespace()`, `lines()`, `split(..)`,
  `rsplit(..)`, `split_terminator(..)`, `rsplit_terminator(..)` (rustc:
  only char/whitespace patterns are DoubleEndedSearcher; `&str`
  separators and `matches`/`splitn`/`rsplitn` do not support `next_back`
  in rustc and remain rejected). Semantics on a fresh iterator: the last
  yielded element — last segment for split/lines/split_whitespace/
  split_terminator, **leftmost** for rsplit/rsplit_terminator
  (rustc-verified). Works with the existing Option methods of the chain:
  `.unwrap()`/`.expect(..)` (trap on None, rustc panic parity),
  `.unwrap_or(..)`, `.unwrap_or_default()`, `.unwrap_or_else(..)` (lazy),
  `.is_some_and(..)`/`.is_none_or(..)`, `if let Some`,
  `== Some(..)`/`== None`. Implementation: alias `next_back` -> `last` in
  `split_next_last_expr` (with source restricted to the six families)
  and normalisation in `opt_str_chain_parts`; the option-comparison guard
  accepts `next_back`. **Additional finding/fix:** `rsplit_terminator`
  was missing in `parser::map_char_pattern_args` — char patterns
  (`rsplit_terminator(',')`) now convert to a string like the other
  split methods. Regression `split_next_back_rustc_parity` = **65535**
  (16 checks: next_back on all six families incl. rsplit/rsplit_terminator
  leftmost, empty cases None, unwrap_or/unwrap_or_default,
  is_some_and/is_none_or, lazy unwrap_or_else counter, Option comparisons
  Some/None, if let) plus two trap parities (`boom1` split_whitespace-empty
  next_back unwrap, `boom2` lines-empty next_back expect; rustc panic,
  WASM unreachable). Frame unchanged (13,205 locals, browser big ok).
- **Numbers:** 1015 tests, selfhost **9/9** (`whole` **28,247,152 B**, valid),
  fixpoint **c2 == c3 = 28,252,155 B** (c1 28,252,809; 88.2 s), guest
  **1053/1401 MiB** (reserve 647), browser gz 3.37 MB, J5 454 / 10,659 ms
  (max module 46,872 B), dist **28,252,809 B** (SHA `83eed7c5…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1026 tests).

## v2.776 — Instant duration_since direct chains

- **`Instant::duration_since(other)` works directly in expressions and
  chains** (previously only via unannotated let / `if let`):
  `b.duration_since(a).as_millis()`, `.as_secs()`,
  `b.duration_since(a).is_zero()`, equality -> 0 and backwards -> **0**
  (Instant semantics, saturating, no panic), also after
  `checked_sub(...).unwrap()` (`let c = b.checked_sub(..).unwrap();
  c.duration_since(a).as_secs()`). Implementation: `duration_since` added
  to `is_duration_method` and delegated in `duration_method` (before the
  empty-args check, with argument count check) to
  `inst_sat_duration_since` (same saturating semantics as
  `saturating_duration_since`). Existing paths remain unchanged:
  unannotated let (`inst_ds`), `if let Ok` via `iflet_duration_since`,
  and the SystemTime Result chains
  `is_ok`/`is_err`/`unwrap`/`unwrap_or_default`/`unwrap_or`/`unwrap_or_else`
  which match before the method dispatch. Regression
  `instant_duration_since_direct_chain_rustc_parity` = **511** (9 checks:
  direct as_millis/as_secs, equality is_zero, backwards is_zero,
  checked_sub direct chain, let control, SystemTime is_ok/is_err/if-let;
  rustc 511/511) plus trap parity `boom1` (SystemTime
  `duration_since(...).unwrap()` on Err: rustc panic, WASM unreachable —
  control that the new direct paths do not alter the Result trap). No
  new trap case from Instant direct. Frame unchanged (13,205 locals,
  browser big ok).
- **Numbers:** 1014 tests, selfhost **9/9** (`whole` **28,246,784 B**, valid),
  fixpoint **c2 == c3 = 28,251,787 B** (c1 28,252,441; 85.7 s), guest
  **1053/1401 MiB** (reserve 647), browser gz 3.37 MB, J5 454 / 9,682 ms
  (max module 46,872 B), dist **28,252,441 B** (SHA `dbefb912…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1025 tests).

## v2.775 — split/lines next/last closures

- **The `Option<&str>` chains of the `split_next_last_expr` family**
  (`split`/`lines`/`split_whitespace`/`rsplit`/`splitn`/`rsplitn`/
  `matches`/`split_terminator` variants) now also support three closure
  methods:
  - **`.unwrap_or_else(|| fallback)`:** **lazy** — the closure body and
    its pendings run only in the None branch (verified with rustc using a
    counter: Some leaves the counter unchanged, None increments it; also
    literal fallback `|| "zz"`). Helper `split_chain_or_else_slots`
    (receiver pendings separated first, body pendings in the else branch,
    2-slot select via `tx_ifelse_void`); in the `str_slots` chain arm for
    `unwrap_or_else`; `is_str_operand` recognises the chains for all five
    methods now.
  - **`.is_some_and(|x| pred)`** and **`.is_none_or(|x| pred)`:** the
    predicate runs **only in the Some branch** (None: `is_some_and` ->
    false, `is_none_or` -> true; rustc semantics verified); `x` is
    available as a 2-slot string bind (`x == "ccc"`,
    `x.starts_with("c")`), `_` allowed; the closure must return bool.
    Helper `split_chain_pred_slots` (receiver pendings; the `x` slots are
    filled only in the then branch from pp/pl — no OOB load on None;
    predicate pendings only in the then branch; result slot + select);
    hook at the start of `infer_chain` for `is_some_and`/`is_none_or` on
    `split_next_last_expr`. Regression
    `split_next_last_closures_rustc_parity` = **262143** (17 checks:
    unwrap_or_else lazy Some/None incl. counter and literal fallback,
    is_some_and predicate true/false and lazy counter on None/Some,
    starts_with, is_none_or on None/Some true/false incl. counter; rustc
    262143/262143). No new trap case (selection/predicates). Frame:
    `infer_methodcall` stays 13,205 locals, browser big ok.
- **Numbers:** 1013 tests, selfhost **9/9** (`whole` **28,243,179 B**, valid),
  fixpoint **c2 == c3 = 28,248,182 B** (c1 28,248,836; 88.4 s), guest
  **1053/1401 MiB** (reserve 647), browser gz 3.37 MB, J5 454 / 9,801 ms
  (max module 46,872 B), dist **28,248,836 B** (SHA `d6539aca…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1024 tests).

## v2.774 — Duration::abs_diff

- **`Duration::abs_diff(other)` yields the absolute difference as a
  Duration** (rustc: |a - b|, no panic): `Duration::from_secs(1).abs_diff(3s)`
  and the reverse -> 2s, equality -> 0, millisecond parts exact
  (1500ms vs 1000ms -> 500ms/`subsec_millis` 500). Works for Duration
  variables, Duration **parameters** (`fn diff(a: Duration, b: Duration)`)
  and chains (`Duration::from_secs(5).abs_diff(2s)`, also
  `.abs_diff(..).as_millis()`). Implementation: helper `dur_abs_diff`
  (argument into an i64 slot, `diff = rv - bslot`,
  `If(diff < 0, 0 - diff, diff)`), `abs_diff` added to
  `is_duration_method` with a `duration_method` branch before the
  empty-args check; the `infer_chain` numeric list accepts `abs_diff`
  and delegates to `dur_abs_diff` when `dur_expr_like(&rce)`.
  `infer_methodcall` stays frame-neutral (13,205 locals, browser big
  ok). Regression `duration_abs_diff_rustc_parity` = **255** (8 checks:
  both directions 1s/3s, equality is_zero, 1500ms-1000ms as_millis/
  subsec_millis, chain literal 5s-2s, chain as_millis, parameter helper;
  rustc 255/255). No new trap case (pure difference).
- **Numbers:** 1012 tests, selfhost **9/9** (`whole` **28,179,591 B**, valid),
  fixpoint **c2 == c3 = 28,184,594 B** (c1 28,185,248; 88.9 s), guest
  **1052/1399 MiB** (reserve 649), browser gz 3.36 MB, J5 454 / 9,674 ms
  (max module 46,872 B), dist **28,185,248 B** (SHA `0ae12fbc…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1023 tests).

## v2.773 — split/lines next/last with unwrap/expect/unwrap_or

- **`Option<&str>` results from `s.split(..).next()/last()/.nth(k)`,
  `s.lines()...`, `s.split_whitespace()...`, `s.rsplit(..)`,
  `splitn`/`rsplitn` and `matches`** (the `split_next_last_expr` family)
  now support, besides `if let Some(x)` and `is_some/is_none`:
  - **`.unwrap()` / `.expect("msg")`**: yield the hit as an `&str` view;
    on an empty result they **trap** (`unreachable`), rustc panic parity
    (previously these chains failed with "verkettete methode 'last'
    nicht unterstuetzt").
  - **`.unwrap_or(default)`**: evaluated eagerly (the default runs even
    for Some — verified with a counter), picks the default string on
    None.
  - **`.unwrap_or_default()`**: empty string on None.
  Implementation: helpers `split_chain_unwrap_slots` (opt_str_chain_parts
  + `If(tag != 1) unreachable`) and `split_chain_or_slots` (eager
  default, 2-slot select via `tx_ifelse_void`); `str_slots` Chain arm for
  unwrap/expect extended with `split_next_last_expr(&r0)`; `unwrap_or`
  placed inside the existing Chain arm (note: the first draft as a
  separate arm shadowed the env/Path `unwrap_or` arm and broke 3
  regressions — moved into the existing arm); `str_unwrap_default_slots`
  with a split branch; `is_str_operand` recognises the chains so direct
  comparisons (`s.split_whitespace().last().unwrap() == "ccc"`) and let
  bindings work. Regression `split_next_last_unwrap_rustc_parity` =
  **4095** (12 checks: last/next split_whitespace, unwrap_or default/
  valid, unwrap_or_default empty, lines last expect/next unwrap, direct
  comparison, split("-")-last, eager default both branches with counter)
  plus two trap parities (`boom1` whitespace-last-unwrap, `boom2`
  lines-next-expect on empty; rustc panic, WASM unreachable).
- **Numbers:** 1011 tests, selfhost **9/9** (`whole` **28,161,783 B**, valid),
  fixpoint **c2 == c3 = 28,166,786 B** (c1 28,167,440; 92.2 s), guest
  **1051/1398 MiB** (reserve 650), browser gz 3.36 MB (frame 13,205, big
  ok), J5 454 / 9,912 ms (max module 46,872 B), dist **28,167,440 B**
  (SHA `14c174f4…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 1022 tests).

## v2.772 — Instant::saturating_duration_since

- **`Instant::saturating_duration_since(other)` works** in all common
  forms: unannotated and annotated lets
  (`let d = b.saturating_duration_since(a);`, `let d: Duration = ...`),
  direct calls, chains (`b.saturating_duration_since(a).as_millis()`,
  `a.saturating_duration_since(b).is_zero()`) and
  `Instant::now().saturating_duration_since(a)`. Semantics: the Duration
  difference `recv - other` when `recv >= other` (equality -> 0), else
  **0** (saturation, no panic) — rustc-verified. Implementation: helper
  `inst_sat_duration_since` (argument via `systime_i64` into an i64 slot,
  `If(rv >= av, rv - av, 0)`), called from `duration_method` (before the
  empty-args check) after adding `saturating_duration_since` to
  `is_duration_method`; additionally the instant let path (`inst_ds`)
  accepts both method names. **Important:** the first draft hooked
  directly into `infer_methodcall` — costing **+25 locals** in the frame
  (13,205 -> 13,230) and making the browser smoke fail the big sample
  with `Maximum call stack size exceeded`; moving it into
  `duration_method` is frame-neutral (13,205, big ok). Regression
  `instant_saturating_duration_since_rustc_parity` = **4095** (12 checks:
  forward 50ms/as_secs/subsec_millis, backward 0/is_zero, equality,
  annotated 2s/as_millis 2000, chains as_millis/is_zero,
  duration_since control, now() chain; rustc 4095/4095). No new trap
  case (pure saturation).
- **Numbers:** 1010 tests, selfhost **9/9** (`whole` **28,123,646 B**, valid),
  fixpoint **c2 == c3 = 28,128,649 B** (c1 28,129,303; 69.8 s), guest
  **1050/1397 MiB** (reserve 651), browser gz 3.36 MB, J5 454 / 7,715 ms
  (max module 46,872 B), dist **28,129,303 B** (SHA `1a154e51…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1021 tests).

## v2.771 — Duration::saturating_sub fix

- **Correctness fix:** `Duration::saturating_sub` previously ran through
  the generic i64 `saturating_sub` path (which only clamps on i64
  overflow), so `Duration::from_secs(1).saturating_sub(Duration::from_secs(3))`
  produced **-2 s** instead of **Duration::ZERO** (making `as_secs()`,
  `as_millis()` and `is_zero()` wrong). The new helper
  `dur_saturating_sub` evaluates the argument once into an i64 slot,
  forms `diff = rv - bslot` and returns `If(diff < 0, 0, diff)` (rustc:
  saturate to 0). Two hooks: in `infer_methodcall_single` for let-marked
  Duration variables (`is_dur_var(var)`) and in the `infer_chain` numeric
  block for Duration expressions (`dur_expr_like(&rce)`, e.g.
  `Duration::from_secs(1).saturating_sub(..)`). The generic i64
  `saturating_sub` is unchanged (`1i64.saturating_sub(3) == -2`, MIN
  clamp). Regression `duration_saturating_sub_rustc_parity` = **511**
  (8 checks: negative clamp as_secs/as_millis/is_zero, positive 5-3=2,
  chain literal, 1500ms-1000ms=500ms/as_millis/subsec_millis, equality,
  direct chain `is_zero`, i64 control -2; rustc 511/511). No new trap
  case (pure saturation). Boundary: Duration parameters carry no marker
  (only let variables and Duration expressions).
- **Numbers:** 1009 tests, selfhost **9/9** (`whole` **28,111,761 B**, valid),
  fixpoint **c2 == c3 = 28,115,764 B** (c1 28,116,418; 83.2 s), guest
  **1049/1396 MiB** (reserve 652), browser gz 3.36 MB, J5 454 / 9,593 ms
  (max module 46,872 B), dist **28,116,418 B** (SHA `d14bb82c…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1020 tests).

## v2.770 — Option<String>::map

- **`Option<String>::map(|s| ..)` works for string-preserving closures
  (String -> String):** `|s| s` (identity), `format!`,
  `s.trim().to_string()`, `s.to_uppercase()`, `s.clone()`,
  `String::from(..)`, `s.replace(..)`, `s.repeat(..)` and chained maps
  (`x.map(..).map(..)`); annotated and unannotated lets, `Some`/`None`
  carriers, `if let Some(t)`, `.is_none()` and `unwrap_or_default` on the
  result. Implementation: a new branch in `option_closure_make` for
  `enm == "__opt_String"` (3-slot result `s0/tag+ptr+len`, closure
  parameter as a 2-slot string bind on `rbase+1`, body via `str_slots`,
  `tx_ifelse_void` with an empty string in the None branch). Boundary:
  type-changing map (`|s| s.len() as i32`) remains a boundary (German
  diagnostic). Regression `option_string_map_rustc_parity` = **1023**
  (10 checks: identity, format!, trim+to_string, to_uppercase, None,
  clone, String::from, replace, repeat, chained map; rustc 1023/1023).
  No new trap case (pure selection).
- **Numbers:** 1008 tests, selfhost **9/9** (`whole` **28,093,410 B**, valid),
  fixpoint **c2 == c3 = 28,098,413 B** (c1 28,099,067; 90.4 s), guest
  **1049/1395 MiB** (reserve 653), browser gz 3.35 MB, J5 454 / 9,592 ms
  (max module 46,872 B), dist **28,099,067 B** (SHA `85e370fe…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1019 tests).

## v2.769 — Instant checked_duration_since

- **`Instant::checked_duration_since(other)` works as an Option<i64>
  local** (unannotated `let d = b.checked_duration_since(a);`) and as
  **`if let Some(x) = ...`** (method-call and chain receivers):
  `Some(diff)` if `recv >= arg` (equality -> `Some(0)`), else `None` —
  no panic (rustc semantics). The local supports the Option methods
  `is_some`/`is_none`/`unwrap_or`/`unwrap_or_default`/`unwrap_or_else`/
  `unwrap` (trap on None, rustc `unwrap` panic parity) and
  `if let Some(x)`. Implementation: helper
  `try_let_checked_duration_since` (rv/av via `systime_i64`, ge guard,
  2-slot `__opt_i64` via `InitGroup`) in the unannotated let dispatch;
  `iflet_duration_since` now also accepts variant `Some` + method
  `checked_duration_since` (same guard/bind mechanics as
  `duration_since`/`Ok`). Boundary: methods directly on the call
  (`a.checked_duration_since(b).unwrap_or_default()`) remain a boundary
  — use a local let. Regression
  `instant_checked_duration_since_rustc_parity` = **1887** (10 checks:
  Some/None, unwrap_or_default both directions, if-let Some/None/
  equality, direct if-let chain, unwrap) plus trap parity (`boom1`:
  `let d = a.checked_duration_since(b); d.unwrap()` on None; rustc
  panic, WASM unreachable).
- **Numbers:** 1007 tests, selfhost **9/9** (`whole` **28,071,251 B**, valid),
  fixpoint **c2 == c3 = 28,076,254 B** (c1 28,076,908; 89.8 s), guest
  **1048/1395 MiB** (reserve 653), browser gz 3.35 MB, J5 454 / 9,538 ms
  (max module 46,872 B), dist **28,076,908 B** (SHA `44ab5a2d…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1018 tests).

## v2.768 — Option scalar unwrap_or_default

- **`Option<i32/i64/bool/f32/f64/char>::unwrap_or_default()` works** —
  `Some(x)` yields `x`, `None` the type default (0, false, 0.0, `'\0'`).
  Implementation: helper `opt_scalar_unwrap_or_default` (tag equality +
  `If(then=payload, else=zero_texpr(pt))`) in the `__opt_` dispatch;
  Option<String> keeps its existing str_slots path.
- **Structural frame reduction:** the eight inline
  `n.starts_with("__opt_")` calls in the Enum arm of `infer_methodcall`
  were replaced by a single precomputed `is_opt` flag — lowering the
  `infer_methodcall` frame from **13,543 to 13,205 locals** (-338 slots).
  This was needed because the first dist build of this wave made the
  browser smoke fail the **big sample** with `Maximum call stack size
  exceeded` (25 extra slots from one new starts_with call); after the
  flag refactor: **big ok**. Regression
  `option_scalar_unwrap_or_default_rustc_parity` = **32767** (16 checks:
  i32/i64/bool/f64/f32/char with Some+None, unannotated let, call
  argument via `get(o)`; rustc 32767/32767). No new trap case (pure
  selection).
- **Numbers:** 1006 tests, selfhost **9/9** (`whole` **28,044,909 B**, valid),
  fixpoint **c2 == c3 = 28,049,912 B** (c1 28,050,566; 87.8 s), guest
  **1047/1394 MiB** (reserve 654), browser gz 3.35 MB, J5 454 / 10,458 ms
  (max module 46,872 B), dist **28,050,566 B** (SHA `99fac908…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1017 tests).

## v2.767 — from_utf8 is_err_and

- **`String::from_utf8(bytes).is_err_and(|_| predicate)` and
  `str::from_utf8(&bytes).is_err_and(|_| ..)` work:** the predicate runs
  **only in the Err branch** (verified with rustc using a `&mut` counter:
  invalid bytes 1x, valid 0x), the closure takes exactly one parameter
  (`_` or a named dummy i32 — FromUtf8Error methods remain a boundary),
  the body must be bool, the receiver call is validated once.
  Implementation: helper `utf8_is_err_and` (validation, closure body,
  `If(ok==0, body, false)`) and a hook in `infer_chain` right after
  `is_ok_and`. Regression `from_utf8_is_err_and_rustc_parity` = **255**
  (8 checks: Err-true, Ok-false, `|_| false`, let-bool, str::from_utf8
  form, lazy counter; rustc 255/255). No new trap case (pure predicate;
  the from_utf8 unwrap trap is unchanged).
- **Numbers:** 1005 tests, selfhost **9/9** (`whole` **28,035,495 B**, valid),
  fixpoint **c2 == c3 = 28,040,498 B** (c1 28,041,152; 88.3 s), guest
  **1047/1391 MiB** (reserve 657), browser gz 3.35 MB, J5 454 / 10,274 ms
  (max module 46,872 B), dist **28,041,152 B** (SHA `0ce42c40…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1016 tests).

## v2.766 — from_utf8 is_ok_and

- **`String::from_utf8(bytes).is_ok_and(|s| predicate)` and
  `str::from_utf8(&bytes).is_ok_and(|s| ..)` work:** the predicate runs
  **only in the Ok branch** (verified with rustc using a `&mut` counter:
  valid bytes 1x, invalid 0x -> result false), the closure takes exactly
  one parameter (`s` as a 2-slot string bind or `_`), the body must be
  bool (German diagnostic otherwise), the receiver call is validated
  once. Implementation: helper `utf8_is_ok_and` (validation, closure
  bind, `If(ok==1, body, false)`) and a hook in `infer_chain` after
  `is_ok`/`is_err`. Regression `from_utf8_is_ok_and_rustc_parity` =
  **511** (9 checks: Ok-true/Ok-false/Err-false, `|_| true`, let-bool,
  str::from_utf8 form, lazy counter; rustc 511/511). No new trap case
  (pure predicate; the from_utf8 unwrap trap is unchanged). `is_err_and`
  remains a boundary (Err payload FromUtf8Error).
- **Numbers:** 1004 tests, selfhost **9/9** (`whole` **28,004,901 B**, valid),
  fixpoint **c2 == c3 = 28,009,904 B** (c1 28,010,558; 90.0 s), guest
  **1046/1390 MiB** (reserve 658), browser gz 3.35 MB, J5 454 / 9,887 ms
  (max module 46,872 B), dist **28,010,558 B** (SHA `fc452db5…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1015 tests).

## v2.765 — from_utf8 unwrap_or_else

- **`String::from_utf8(bytes).unwrap_or_else(|_| fallback)` works (lazy)** —
  previously only unwrap/expect/unwrap_or_default/unwrap_or: the closure
  body and its pendings run only in the Err branch (verified with rustc
  using a `&mut` counter: valid bytes keep the counter at 0, invalid at
  1). Receivers `String::from_utf8(b)` and `str::from_utf8(&b)` (the
  latter with a `&str` fallback + `.to_string()`), annotated and
  unannotated lets; closures with 0 or 1 parameter (`|_|`/`|e|`, the
  latter bound as a dummy i32). Implementation: a new branch in
  `from_utf8_chain_slots` (pre-pendings before the closure, closure
  pendings into the Err branch, 2-slot select like unwrap_or_default)
  plus `unwrap_or_else` in the from_utf8 detection of `str_slots` and
  `is_str_operand` (`check_let_str_fill` already routed it). Regression
  `from_utf8_unwrap_or_else_rustc_parity` = **511** (9 checks: Err/Ok
  annotated, unannotated, lazy counter both branches, str::from_utf8
  fallback/valid; rustc 511/511). No new trap case (the fallback only
  selects; the existing from_utf8 unwrap trap is unchanged).
- **Numbers:** 1003 tests, selfhost **9/9** (`whole` **27,974,583 B**, valid),
  fixpoint **c2 == c3 = 27,979,586 B** (c1 27,980,240; 93.6 s), guest
  **1046/1389 MiB** (reserve 659), browser gz 3.35 MB, J5 454 / 10,387 ms
  (max module 46,872 B), dist **27,980,240 B** (SHA `1af3217b…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1014 tests).

## v2.764 — ASCII classification

- **Four more `char` predicates:** `is_ascii_hexdigit` (0-9/A-F/a-f),
  `is_ascii_punctuation` (the four ASCII punctuation ranges 0x21-0x2F,
  0x3A-0x40, 0x5B-0x60, 0x7B-0x7E), `is_ascii_graphic` (0x21-0x7E) and
  `is_ascii_control` (ASCII Cc: 0x00-0x1F and 0x7F — deliberately without
  0x80-0x9F, unlike the existing `is_control`). Implemented as a constant
  fold in `char_pred_const` (literal receivers in `if` position) plus
  runtime branches in the `infer_methodcall` predicate dispatch (variable
  receivers, `for ch in s.chars()` loops). Regression
  `ascii_classification_rustc_parity` = **255/2047/255/3/7** (5 tables:
  hexdigit boundaries incl. g/G/z, all punctuation ranges plus
  non-punctuation, graphic/control edges, `"0aFg !"` char counting, DEL
  `\u{7f}`: is_ascii_control + is_control true, graphic false; rustc
  identical). No new trap case (pure predicates). Known pre-existing
  quirk: literal receivers outside `if` (`'x'.is_ascii_graphic() == false`,
  `let b: bool = ...`) remain a boundary because the const fold yields
  i32 (applies to all char predicates).
- **Numbers:** 1002 tests, selfhost **9/9** (`whole` **27,951,782 B**, valid),
  fixpoint **c2 == c3 = 27,956,785 B** (c1 27,957,439; 103.4 s), guest
  **1045/1388 MiB** (reserve 660), browser gz 3.34 MB, J5 454 / 8,908 ms
  (max module 46,872 B), dist **27,957,439 B** (SHA `64fd4c85…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1013 tests).

## v2.763 — duration_since defaults

- **`SystemTime::duration_since(...)` results support the Result comfort
  methods:** `unwrap_or_default()` (Duration::ZERO on Err),
  `unwrap_or(Duration::from_secs(..))` (eager — the default is evaluated
  and only chosen on Err) and `unwrap_or_else(|_| Duration::from_secs(..))`
  (lazy — the closure body and its pendings run only in the Err branch,
  verified with rustc using a `&mut` counter: Ok keeps the counter at 0,
  Err at 1). Receivers: `t.duration_since(u)` and
  `SystemTime::now().duration_since(..)`. Implementation: the new helper
  `duration_since_chain_defaults` (out params `ok`/`out`, method-call and
  chain receivers, rv/av via `systime_i64`, ge guard + i64 result slot)
  and a hook in `infer_chain` right after the `unwrap` path. Regression
  `duration_since_defaults_rustc_parity` = **511** (9 checks:
  default/Ok/Err, eager unwrap_or, both unwrap_or_else branches incl. the
  lazy counter, SystemTime::now chain; rustc 511/511). No new trap case
  (defaults only select; the `unwrap` trap from v2.761 is unchanged).
  Selfhost fixes: `Result<Option<TExpr>>` is forbidden in the subset
  (out params), `arg_e = da[0].clone()`/`recv_e = ast_of(..)` (index/call
  assignment to enum locals) -> locals `pa0`/`pa1`/`rv1`.
- **Numbers:** 1001 tests, selfhost **9/9** (`whole` **27,938,448 B**, valid),
  fixpoint **c2 == c3 = 27,943,451 B** (c1 27,944,105; 104.8 s), guest
  **1044/1387 MiB** (reserve 661), browser gz 3.34 MB, J5 454 / 8,696 ms
  (max module 46,872 B), dist **27,944,105 B** (SHA `a223b2bf…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1012 tests).

## v2.762 — str and char eq_ignore_ascii_case

- **`str::eq_ignore_ascii_case(&other)` works on string variables**
  (literal, `as_str()` variable or string expression as argument):
  length equality plus a byte-wise comparison with ASCII lowercasing
  (only `A-Z` is folded, punctuation stays distinct: `"a[b]"` != `"a{B}"`).
  **`char::eq_ignore_ascii_case(&other)`** works on i32/char variables
  (`c.eq_ignore_ascii_case(&b)`, `&'A'`): both sides are lowered via the
  new helper `char_lower_expr` only in `A-Z` and then compared
  (non-letters stay exact, `'['` != `'{'`). Implementation: a `char`
  branch in `infer_methodcall` (after `to_ascii_uppercase`) and a `str`
  branch in the `CompositeId::Str` arm (between `ends_with` and
  `contains`) with a length/byte loop; `char_lower_expr` is a free
  function placed **after** the `TExpr` definition (selfhost fix: before
  that the own parser did not yet know the brace variant `TExpr::Bin { .. }`
  -> "erwartet ';' nach let"). Boundaries: chain/call/field receivers
  (`s.trim().eq_ignore_ascii_case`, `String::from(..).eq_ignore_ascii_case`,
  field strings) remain boundaries like the other string methods.
  Regression `ascii_case_compare_rustc_parity` = **255/63** (15 checks:
  str literal/HELLO/Hello/length difference/empty/punctuation/as_str
  variable, char a/A z/Z a/c `[`/`{` `'5'` a/'B'; rustc identical). No new
  trap case (pure predicate).
- **Numbers:** 1000 tests, selfhost **9/9** (`whole` **27,888,296 B**, valid),
  fixpoint **c2 == c3 = 27,893,299 B** (c1 27,893,953; 100.1 s), guest
  **1042/1385 MiB** (reserve 659), browser gz 3.33 MB, J5 454 / 10,220 ms
  (max module 46,872 B), dist **27,893,953 B** (SHA `772a2d99…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1011 tests).

## v2.761 — thread::sleep mock and Instant::duration_since

- **`std::thread::sleep(Duration)` is a deterministic mock no-op** (the
  argument is type-checked and its side effects are kept, return Unit)
  instead of a trap, so wait-style tests run under rustc and the mock.
  **`Instant::duration_since(other)` yields a Duration value** (i64
  nanoseconds) instead of the previous `@res(i64,i32)` shape, so
  `as_millis()`/`as_secs()`/`subsec_millis()`/`as_nanos()` work on the
  let result. Semantics verified with rustc 1.100.0: **saturates to 0**
  when `other` is later than the receiver (no panic — the original trap
  plan was wrong and was dropped). Instant is tracked via a marker
  `\u{1}inst:<var>` (analogous to the duration marker), set for
  `Instant::now()` and propagated through `+`/`-` with Instant operands
  (`let a = Instant::now(); let b = a + Duration::from_millis(1500);`).
  The `.unwrap()` path (`duration_since_unwrap_call`) now traps when
  `recv < arg` for SystemTime (rustc `Result::unwrap` panic parity), while
  Instant `.unwrap()` (a non-rustc extension) saturates. Regression
  `instant_elapsed_and_sleep_rustc_parity` = **63** (8 checks: two sleeps,
  as_millis/as_secs/subsec_millis/as_nanos on 1500 ms, positive
  duration_since let; rustc 63/63) plus parity for `boom1` (Instant
  negative -> **0**, no trap) and `boom2` (SystemTime `unwrap` on Err ->
  rustc panic, WASM unreachable). Selfhost fix: `inst_arg =
  da[0].clone()` (index assignment to an enum local) -> local
  `pa0`/`pa1`.
- **Numbers:** 999 tests, selfhost **9/9** (`whole` **27,851,015 B**, valid),
  fixpoint **c2 == c3 = 27,856,018 B** (c1 27,856,672; 121.8 s), guest
  **1041/1383 MiB** (reserve 665), browser gz 3.33 MB, J5 454 / 9,283 ms
  (max module 46,872 B), dist **27,856,672 B** (SHA `4f13adff…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1010 tests).

## v2.760 — match on String::from_utf8

- **`match String::from_utf8(vec) { Ok(s) => { .. }, Err(_) => { .. } }`
  works** (previously only the `if let Ok(s)` form): the new helper
  `match_from_utf8` in the MatchCall dispatch (analogous to
  `match_fs_read_to_string`) uses `utf8_bytes_loc` and `utf8_validate`
  into an ok slot; the Ok arm binds the string view (2 slots), the Err
  arm only supports `_` (an error binding yields a German diagnostic);
  statement and value arms are supported (types must match), with a `_`
  fallback for the Err arm. Regression
  `from_utf8_match_rustc_parity` = **57** (5 checks: Ok-arm bind compare,
  Err arm on invalid bytes, value matches for Ok/Err with a -1 default;
  rustc 57/57) plus trap parity (`boom1`:
  `String::from_utf8(invalid).unwrap()`; rustc panic, WASM unreachable —
  existing v2.508 behaviour).
- **Numbers:** 998 tests, selfhost **9/9** (`whole` **27,820,803 B**, valid),
  fixpoint **c2 == c3 = 27,825,806 B** (c1 27,826,460; 95.3 s), guest
  **1039/1382 MiB** (reserve 666), browser gz 3.32 MB, J5 454 / 9,106 ms
  (max module 46,872 B), dist **27,826,460 B** (SHA `0112d61e…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1009 tests).

## v2.759 — Path and Vec join expressions

- **`Path::join` works as an expression, in unannotated lets and in
  chains:** `let j = p.join("x.txt");`, `p.join("y").ends_with(..)`,
  `p.join("z.rs").file_name()`, `u.join("sub").join("f.txt")` and
  `j.strip_prefix(..)` on the let result. Implementation:
  `is_str_operand` recognizes method-call `join` on path receivers,
  `is_path_expr` recognizes `join` (method call + chain) as a path
  expression (further path ops on the result), plus a guard in
  `check_let_unnannotated` (early return `handled=false` so
  `try_let_option`/`try_let_result` no longer pre-infer the shape). The
  same guard also covers **unannotated `Vec<String>::join` lets**
  (`let t = v.join(",");`; annotated and comparison forms already worked).
  Regression `path_and_vec_join_expressions_rustc_parity` = **127**
  (7 checks: let comparison against Path::new, chain ends_with, file_name
  on the join result, parent after an intermediate binding, strip_prefix
  on the let, Vec join let, double join; rustc 127/127). No new trap case
  (pure construction).
- **Numbers:** 997 tests, selfhost **9/9** (`whole` **27,774,929 B**, valid),
  fixpoint **c2 == c3 = 27,779,932 B** (c1 27,780,586; 142.0 s), guest
  **1038/1380 MiB** (reserve 668), browser gz 3.32 MB, J5 454 / 11,214 ms
  (max module 46,872 B), dist **27,780,586 B** (SHA `222ac6c0…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1008 tests).

## v2.758 — Option string tuple literals

- **`let o: Option<(String, String)> = Some((a, b));` (and `None`) works**
  as an annotated Option-tuple local, closing the construction side of
  v2.756 (`split_once` results): `o.is_some()`/`is_none()` and
  `if let Some((k, v)) = o` with string binds (2-slot views). Fix:
  `opt_tuple_values` handled string elements with `infer(Var)`, which does
  not know multi-slot string variables ("unbekannte variable") — string
  elements now go through `str_slots` (ptr/len pair) instead of `infer`.
  Regression `option_string_tuple_literal_rustc_parity` = **108** (6
  checks: Some((a,b)) is_some + bound lengths, None is_none, skipped Some
  arm on None, mixed expressions with string comparison; rustc 108/108).
  No trap case in this wave (pure construction; the Option unwrap traps
  from v2.757 cover the Option<String> path).
- **Numbers:** 996 tests, selfhost **9/9** (`whole` **27,768,307 B**, valid),
  fixpoint **c2 == c3 = 27,773,310 B** (c1 27,773,964; 121.2 s), guest
  **1038/1380 MiB** (reserve 668), browser gz 3.32 MB, J5 454 / 7,948 ms
  (max module 46,872 B), dist **27,773,964 B** (SHA `639d80fc…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1007 tests).

## v2.757 — Option<String> methods

- **`Option<String>` locals support the usual methods** (previous boundary
  from v2.755): `unwrap_or_default()`, `unwrap_or(..)` (eager, default
  chosen only on `None`), `unwrap_or_else(|| ..)` (lazy, closure body and
  its pendings moved into the `None` branch), `unwrap()` and
  `expect(msg)` (trap on `None`, rustc panic parity). Implementation: new
  `str_slots` branch for method calls on `__opt_String` variables (tag
  equality + 2-slot select via temporaries), method filter extended in
  `check_let_str_fill` (annotated lets) and `is_str_operand`
  (unannotated lets/comparisons) plus a guard in
  `check_let_unnannotated` (early return `handled=false` so
  `try_let_option` no longer infers and rejects the option-string shape).
  Regression `option_string_methods_rustc_parity` = **511** (10 checks:
  unwrap_or_default None/Some, unwrap_or, unwrap_or_else, unwrap, expect,
  unannotated forms, comparison `b.unwrap_or_default() == "q"`; rustc
  511/511) plus trap parity (`boom1`: `unwrap()` on `None`; `boom2`:
  `expect("m")` on `None`; rustc panic, WASM unreachable).
- **Numbers:** 995 tests, selfhost **9/9** (`whole` **27,764,696 B**, valid),
  fixpoint **c2 == c3 = 27,769,699 B** (c1 27,770,353; 106.5 s), guest
  **1038/1380 MiB** (reserve 668), browser gz 3.31 MB, J5 454 / 7,798 ms
  (max module 46,872 B), dist **27,770,353 B** (SHA `37839b4f…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1006 tests).

## v2.756 — split_once option locals

- **`let r = s.split_once(pat);` (and `rsplit_once`) now works as an
  Option local** (previously only direct if-let and let-tuple forms):
  the new helper `try_let_split_once_opt` in the unannotated let dispatch
  builds the 5-slot enum `__opt_@tup(String,String)` (tag, two string
  views) directly via `str_find_scan` (forward/backward) and `str_slots`;
  the pattern helper `split_once_pattern` accepts string literals,
  variables, `clone`/`as_str`/`to_string` identities and ASCII char
  literals. Receivers: method call (variable), field method call (field)
  and chain (e.g. `t.trim()`). This makes `r.is_some()`/`is_none()`,
  `if let Some((k, v)) = r` (generic @tup if-let with string binds) and
  use as a value in conditions work. Boundaries: `r.unwrap()` on the
  tuple option and `match` on the local remain open. Selfhost fixes:
  `&args[0]` as a custom argument -> local `pa0/pa1`;
  `self.locals.push(slots[si])` -> local `sti`. Regression
  `split_once_option_local_rustc_parity` = **447** (9 checks:
  split_once/rsplit_once with if-let, None case + is_none, skipped Some
  arm, as_str pattern; rustc 447/447). No new trap case (option local;
  the split_once let-tuple/unwrap trap parity was already covered in
  v2.749).
- **Numbers:** 994 tests, selfhost **9/9** (`whole` **27,725,977 B**, valid),
  fixpoint **c2 == c3 = 27,730,980 B** (c1 27,731,634; 86.1 s), guest
  **1037/1379 MiB** (reserve 669), browser gz 3.31 MB, J5 454 / 8,460 ms
  (max module 46,872 B), dist **27,731,634 B** (SHA `6d2c14cc…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1005 tests).

## v2.755 — env::args rest forms

- **`env::args()` works in more forms as an empty mock** (mock: 0 args;
  rustc always has argv[0], hence mask checks like `env::current_dir`):
  `for a in env::args()` runs 0 times (synthetic empty `Vec<String>` +
  ForIter rewrite in `check_for_iter`, body checked with a String
  binding), `let v: Vec<String> = env::args().collect();` yields an empty
  Vec (hooks in `check_let_vec`: chain collect + call env::args -> empty
  `VecLit`), and `let a: Option<String> = env::args().next();` resp.
  `.nth(0)` bind `None` (hooks in `check_let_opt`: slot zeroing;
  unannotated `next()` lets remain a boundary, as does
  `unwrap_or_default` on `Option<String>`; `args_os` remains a boundary).
  Regression `env_args_rest_forms_rustc_parity` = **255** (9 checks:
  count>=0, for-loop sum, collect + v.iter sum, annotated next/nth
  is_some||is_none, skip(1000).count>=0; rustc 255/255; all checks are
  deliberately true under both rustc and the mock). No trap case in this
  wave (empty args mock, values differ by design).
- **Numbers:** 993 tests, selfhost **9/9** (`whole` **27,670,683 B**, valid),
  fixpoint **c2 == c3 = 27,675,686 B** (c1 27,676,340; 95.3 s), guest
  **1035/1376 MiB** (reserve 672), browser gz 3.31 MB, J5 454 / 9,528 ms
  (max module 46,872 B), dist **27,676,340 B** (SHA `06c151b7…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1004 tests).

## v2.754 — char::to_digit

- **`char::to_digit(radix)` works as an Option value** (previous boundary
  from v2.751): the new branch in `opt_method_temp` (following the
  `checked_*` family) evaluates the radix at runtime, traps outside
  `2..=36` (rustc panic parity), computes the digit value via the new
  helper `char_digit_value_slot` (mixed upper/lower letters and digits,
  values 0-35) and returns tag + value slots. This makes `unwrap_or`,
  `is_some`/`is_none`, `unwrap` (trap on `None`) and `expect(msg)` work,
  including a for-loop over `"9aF".chars()`. Regression
  `char_to_digit_rustc_parity` = **1023** (11 checks: unwraps across
  16/10/36, `a.to_digit(10)`, `/`-None, for-loop `is_some`, binary
  boundary `5` in radix 2, `A` unwrap/expect, i32 casts; rustc
  1023/1023) plus trap parity (`boom1`: `'g'.to_digit(16).unwrap()`;
  `boom2`: radix 1; `boom3`: radix 37; rustc panic, WASM unreachable).
- **Numbers:** 992 tests, selfhost **9/9** (`whole` **27,649,495 B**, valid),
  fixpoint **c2 == c3 = 27,654,498 B** (c1 27,655,152; 79.6 s), guest
  **1034/1376 MiB** (reserve 672), browser gz 3.30 MB, J5 454 / 8,375 ms
  (max module 46,872 B), dist **27,655,152 B** (SHA `d7bf13a5…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1003 tests).

## v2.753 — env::current_dir

- **`std::env::current_dir()` works as a deterministic `Ok("")` mock**
  (like SystemTime at the epoch): `is_ok()`/`is_err()`, `unwrap()`/
  `expect(msg)` (string view, ports as strings), `unwrap_or_default()`,
  `unwrap_or(..)` (yields the Ok value "", default not chosen) and
  `unwrap_or_else(|| ..)` (closure not evaluated on Ok); the `unwrap()`
  path sets the path marker (`is_path_expr`), so `ends_with`/
  `with_extension`/`strip_prefix` work on the result (selfhost trigger
  `src_has_path_ends` extended with `env::current_dir(`). The old
  `is_env_fn` branch treated current_dir as a static Err — switched to Ok;
  this updated the existing regression
  `env_io_instant_and_duration_checked_edges` to `is_ok` (the shared
  source is now rustc-true, mask 6855 unchanged). Boundary (documented):
  `if let Ok(d)`/`match Ok/Err` on current_dir remain open. Regression
  `env_current_dir_standard_forms_rustc_parity` = **511** (9 checks:
  is_ok/is_err, unwrap/expect with as_os_str().len(), unwrap_or_default,
  unwrap_or_else with PathBuf default, unwrap_or with PathBuf default,
  ends_with on the unwrap result, with_extension; rustc 511/511; all
  checks are deliberately true under both rustc and the mock, exact
  values differ by design).
- **Numbers:** 991 tests, selfhost **9/9** (`whole` **27,615,473 B**, valid),
  fixpoint **c2 == c3 = 27,620,476 B** (c1 27,621,130; 71.3 s), guest
  **1033/1374 MiB** (reserve 674), browser gz 3.30 MB, J5 454 / 8,076 ms
  (max module 46,872 B), dist **27,621,130 B** (SHA `9b06283f…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1002 tests).

## v2.752 — Path::extension

- **`Path::extension()` works as `.unwrap()`/`.expect(msg)` forms**
  (string view, trap on `None`) with exact rustc semantics:
  `file.txt` -> `txt`, `a.b.c` -> `c`, `file.` -> empty string
  (`Some("")`), `..hidden` -> `hidden`, `.hidden` -> `None`,
  `.hidden.txt` -> `txt`, `x/./y.rs` -> `rs`, case preserved.
  Implementation: fourth generated helper `__wrs_path_extension_off`
  (file name via `__wrs_path_file_name_off`, last dot > start; only a
  leading dot yields -1) in `lib.rs::path_helpers`, trigger extended
  with `.extension(`; `str_path_part_slots` picks the helper by kind and
  uses `__wrs_path_trim_end` for the end; detection in `str_slots`,
  `is_str_operand` (unwrap/expect chains) and the `pp_hit` lists
  extended with `extension`. The `unwrap_or("")` form already existed.
  Regression `path_extension_unwrap_rustc_parity` = **255** (8 checks:
  txt/c, empty ext after `file.`, `..hidden`, `.hidden.txt`, tar.gz via
  expect, `x/./y.rs`, `TXT` case; rustc 255/255) plus trap parity
  (`boom1`: `.hidden`; `boom2`: `a/..`; rustc panic, WASM unreachable).
- **Numbers:** 990 tests, selfhost **9/9** (`whole` **27,601,454 B**, valid),
  fixpoint **c2 == c3 = 27,606,457 B** (c1 27,607,111; 78.2 s), guest
  **1032/1374 MiB** (reserve 674), browser gz 3.30 MB, J5 454 / 9,302 ms
  (max module 46,872 B), dist **27,607,111 B** (SHA `2531e8b6…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1001 tests).

## v2.751 — char is_digit and is_control

- **`char::is_digit(radix)` works** (ASCII semantics like rustc): the
  radix is evaluated **at runtime** (`is_digit(10 + i)`, `r as u32`),
  digits are `0-9`, `a-z`, `A-Z` with values 0-35; a radix outside
  `2..=36` traps (rustc panic "to_digit: invalid radix").
  **`char::is_control`** covers the Cc ranges exactly
  (`U+0000-U+001F`, `U+007F-U+009F`) and is also constant-folded for
  literals. `to_digit(radix)` remains a boundary (Option return),
  literal receivers (`'7'.is_digit(10)`) remain a boundary. Regression
  `char_is_digit_and_control_rustc_parity` = **1007** (10 checks:
  digit matrix 0-9/a-z/A-Z across radix 10/16/17/36, for-loop over
  `s.chars()` with a radix variable, radix sum over 2..36 on `"09azAZ"`
  == 116, `is_control` on `\n`/space; rustc 1007/1007) plus trap parity
  (`boom1`: `is_digit(1)`; `boom2`: `is_digit(37)`; rustc panic, WASM
  unreachable).
- **Numbers:** 989 tests, selfhost **9/9** (`whole` **27,598,228 B**, valid),
  fixpoint **c2 == c3 = 27,603,231 B** (c1 27,603,885; 94.7 s), guest
  **1032/1373 MiB** (reserve 675), browser gz 3.30 MB, J5 454 / 8,773 ms
  (max module 46,872 B), dist **27,603,885 B** (SHA `01da2efe…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 1000 tests).

## v2.750 — Path file_name/file_stem/parent

- **`Path::file_name()`, `Path::file_stem()` and `Path::parent()` work as
  `.unwrap()`/`.expect(msg)` forms** (ports as strings, trap on `None`,
  rustc panic parity) with exact component semantics: `file_name` skips
  `.` components and yields `None` for `..`/root, `file_stem` honours
  leading dots (`.hidden` stays whole, `file.` -> `file`, `a.b.c` -> `a.b`),
  `parent` removes the last (normal) component, preserves the absolute
  root (`/a` -> `/`, `//a//b//` -> `//a`) and yields `None` for root/empty
  (like rustc). Implementation: three generated helpers
  `__wrs_path_file_name_off`, `__wrs_path_file_stem_len`,
  `__wrs_path_parent_len` in `lib.rs::path_helpers` (trigger via
  `.file_name(`/`.file_stem(`/`.parent(` next to `Path::new`/`PathBuf::new`,
  obfuscated like the existing triggers), wired into `str_slots` via
  `str_path_part_slots` and path-marker propagation for
  `parent().unwrap()` in `is_path_expr` (so `..join(..)`/`ends_with` on
  chains work). Regression `path_file_parts_rustc_parity` = **8191**
  (13 checks: file_name/file_stem/parent on `dir/sub/file.txt`,
  tar.gz stem, `/a/b` parent, `/a` -> `/`, `a/.` -> `a`, `.hidden`,
  `a/..`, `a.b.c`, `file.`, expect form, `//a//b//`; rustc 8191/8191)
  plus trap parity (`boom1`: file_name on `/`; `boom2`: file_stem on
  `..`; `boom3`: parent on `/`; rustc panic, WASM unreachable).
- **Numbers:** 988 tests, selfhost **9/9** (`whole` **27,569,213 B**, valid),
  fixpoint **c2 == c3 = 27,574,216 B** (c1 27,574,870; 80.9 s), guest
  **1031/1372 MiB** (reserve 676), browser gz 3.28 MB, J5 454 / 9,087 ms
  (max module 46,872 B), dist **27,574,870 B** (SHA `0fde3106…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 999 tests).

## v2.749 — split_once let-tuples and insert expressions

- **`let (k, v) = s.split_once(pat).unwrap();` works** (previously only the
  if-let form): new `split_once_lettuple` branch in the let-tuple dispatch —
  receiver variable or field, pattern as string literal, variable,
  `clone`/`as_str`/`to_string` identity or ASCII char literal (`'='` ->
  one-char string), `unwrap()` or `expect(..)`; search via `str_find_scan`
  (forward/backward), trap on `None` (rustc panic), views `[0,i)` and
  `[i+pl,len)`. `rsplit_once` uses rfind semantics. In addition
  **`Option::insert(v)` is an expression** (`let x = a.insert(4); *x`) —
  always setting (tag 1 + payload), argument eager; the get_or_insert
  branch was extended with `method == "insert"`. Selfhost fix: enum
  assignment from `sa[0].clone()` -> typed intermediates `sep_v1/sep_v2`.
  Regression `split_once_tuple_and_option_insert_rustc_parity` = **2047**
  (11 checks: split_once char, rsplit_once char, String/as_str pattern +
  expect, string literal pattern, `_` binding, field receiver, insert
  None/Some with value return; rustc 2047/2047) plus trap parity
  (`boom1`: split_once without match; `boom2`: insert with division
  argument; rustc panic, WASM unreachable/divide by zero).
- **Numbers:** 987 tests, selfhost **9/9** (`whole` **27,492,589 B**, valid),
  fixpoint **c2 == c3 = 27,497,592 B** (c1 27,498,246; 69.9 s), guest
  **1028/1368 MiB** (reserve 680), browser gz 3.28 MB, J5 454 / 8,106 ms
  (max module 46,872 B), dist **27,498,246 B** (SHA `d825476a…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 998 tests).

## v2.748 — Path::read_dir alias

- **`Path::read_dir()` aliases `fs::read_dir`** (like
  `exists`/`is_file`/`is_dir`): `let v: Vec<String> = d.read_dir();` and
  `Path::new(p).read_dir()` (variable and chain receivers), annotated
  Vec binding (identical to the already-working annotated
  `fs::read_dir`). Documented subset extension: `fs::read_dir` returns
  `Vec<String>` of **file names** (without path prefix), missing
  directories yield an empty Vec (rustc: `Err`), subdirectories are not
  listed (files only). Implementation: `check_let_vec` recognizes
  method-call/chain `read_dir` and synthesizes `Call{fs::read_dir}`
  (selfhost fix: enum assignment from call -> typed intermediate
  variable `rd_rcv`). Oracle: a rustc std::fs program (same three files)
  computes the logical mask **15** (len==3, name-length sum 18, loop hit
  `bb.txt`, counting iteration); WASM yields 15 identically. Extension
  points are checked separately (`missing(0)=1`; rustc reference
  `read_dir(missing).is_err()==true`). Regression
  `path_read_dir_alias_rustc_mask_parity` = **15** (mask; rustc 15,
  compiled and executed) + extension check 1.
- **Numbers:** 986 tests, selfhost **9/9** (`whole` **27,455,206 B**, valid),
  fixpoint **c2 == c3 = 27,460,209 B** (c1 27,460,863; 90.7 s), guest
  **1026/1366 MiB** (reserve 682), browser gz 3.28 MB, J5 454 / 10,331 ms
  (max module 46,872 B), dist **27,460,863 B** (SHA `9a7026ab…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 997 tests).

## v2.747 — get_or_insert expressions

- **`Option::get_or_insert(v)` and `Option::get_or_insert_with(|| v)` are
  expressions now** (previously only the statement form of
  `get_or_insert`): `let v = a.get_or_insert(7); *v`,
  `let w = a.get_or_insert_with(|| 5);`, `*a.get_or_insert(7) + ..` and
  the statement form with a closure. New branch in `infer_methodcall`
  (after mut and scalar payload checks): returns the payload slot as a
  value (`*` is a no-op in the subset); the mutation is
  `If(tag==0) { tag=1; payload=v }`. **Eager/lazy like rustc:**
  `get_or_insert(v)` always evaluates `v` (pending outside the If),
  `get_or_insert_with` evaluates the closure body only on `None` (body
  pending moved into the then block) — lazy probe with a runtime
  division by zero does not trap on `Some`, but does on `None`. Regression
  `option_get_or_insert_with_expression_rustc_parity` = **255** (8 checks:
  statement closure None, get_or_insert value on Some (stays 5), let form
  closure, take + re-insert, i64/bool, lazy Some; rustc 255/255) plus trap
  parity (`boom`: closure on `None`; rustc panic, WASM divide by zero).
- **Numbers:** 985 tests, selfhost **9/9** (`whole` **27,450,657 B**, valid),
  fixpoint **c2 == c3 = 27,455,660 B** (c1 27,456,314; 88.6 s), guest
  **1026/1366 MiB** (reserve 682), browser gz 3.28 MB, J5 454 / 10,188 ms
  (max module 46,872 B), dist **27,456,314 B** (SHA `9f075923…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 996 tests).

## v2.746 — Instant time measurement subset

- **`Instant::now()` is usable** (previously an intentional
  `Unreachable` trap): frozen-clock mock as i64 (same unit as Duration);
  `t.elapsed()` yields Duration 0 in all forms — chains
  (`t.elapsed().as_nanos()`, `Instant::now().elapsed().as_millis()`) and
  as a value (`let e = t.elapsed(); e.as_nanos()`). Instant arithmetic and
  differences run through the existing i64/Duration representation:
  `a + Duration::from_millis(1500)` then `b - a` with `as_millis() == 1500`,
  comparisons `b > a`, `c - a >= Duration::from_secs(1)` — exact rustc
  parity. Implementation: `Instant::now` -> `IntLit(I64, 0)`; new chain
  branch `elapsed` -> `IntLit(I64, 0)`; new method-call branch `elapsed`
  on i64 single variables -> `IntLit(I64, 0)`. Documented boundary:
  `instant.duration_since(other)` still goes through the SystemTime
  Result path (`@res`) instead of Duration — therefore not in the oracle.
  Regression `instant_elapsed_subset_rustc_parity` = **511** (9 checks:
  elapsed chains as_nanos/as_millis/as_secs (var + call), value form,
  1500 ms difference, b > a, 2000 ms difference, Duration comparison;
  rustc 511/511).
- **Numbers:** 984 tests, selfhost **9/9** (`whole` **27,428,501 B**, valid),
  fixpoint **c2 == c3 = 27,433,504 B** (c1 27,434,158; 72.7 s), guest
  **1025/1366 MiB** (reserve 682), browser gz 3.27 MB, J5 454 / 7,952 ms
  (max module 46,872 B), dist **27,434,158 B** (SHA `1be91d14…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 995 tests).

## v2.745 — SystemTime elapsed and result chains

- **`SystemTime::elapsed()` works in chains:** `now.elapsed().is_ok()`
  (always true, frozen-clock mock), `.is_err()` (false), `.unwrap()`
  (Duration 0) including follow-up methods (`as_nanos`/`as_secs`/
  `as_millis`), also on `SystemTime::now()` calls. In addition
  `duration_since(..).is_ok()/is_err()` now work as a **chain on calls**
  (`SystemTime::now().duration_since(UNIX_EPOCH).is_ok()`; previously only
  with a variable receiver). Implementation: two new branches in the chain
  dispatch (`unwrap` detection for `elapsed` -> IntLit i64 0; the
  `is_ok`/`is_err` block extended with elapsed constants and chain
  `duration_since` (rv >= av)). Mock semantics: the clock stands at the
  epoch (0); all oracle checks are true under both rustc and the mock (no
  exact time values, no `is_zero` time checks). Regression
  `systemtime_elapsed_chains_rustc_parity` = **32767** (15 checks: elapsed
  is_ok/is_err, call receiver, unwrap.as_nanos/as_secs, duration_since
  chain is_ok/is_err (var + call), Duration as_secs/as_millis/as_nanos,
  Duration::ZERO.is_zero, from_millis.as_millis, subsec_millis; rustc
  32767/32767).
- **Numbers:** 983 tests, selfhost **9/9** (`whole` **27,425,012 B**, valid),
  fixpoint **c2 == c3 = 27,430,015 B** (c1 27,430,669; 74.5 s), guest
  **1025/1365 MiB** (reserve 683), browser gz 3.27 MB, J5 454 / 7,943 ms
  (max module 46,872 B), dist **27,430,669 B** (SHA `a4c12ecb…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 994 tests).

## v2.744 — Option mutators replace/insert/get_or_insert

- **`let old = a.replace(v);` works unannotated** (synthetic let via the
  existing `take` route, then `tr_hit` + `opt_method_temp` with mut check
  and write-back; the annotated path already existed). In addition the
  **statement forms** `a.take();`, `a.replace(v);`, `a.insert(v);` and
  `a.get_or_insert(v);` work on mutable Option locals (new hook at the top
  of `check_stmt1_expr`; `take` sets tag 0, `replace`/`insert` set tag 1 +
  payload, `get_or_insert` only sets on tag 0; the argument is evaluated
  eagerly, mutability is enforced with a German message, scalar payloads
  only). Selfhost finding: the `enum_name_idx(..).starts_with(..)` chain in
  the statement hook is forbidden in the subset ("verkettete methode
  'starts_with' nicht unterstuetzt (recv 'MethodCall')") — replaced by a
  local string variable. Regression
  `option_replace_insert_mutators_rustc_parity` = **2047** (11 checks:
  unannotated/annotated replace Some/None with old value, take,
  replace/insert statements, get_or_insert None/Some passthrough,
  i64 insert, bool get_or_insert; rustc 2047/2047) plus trap parity
  (`boom1`: `get_or_insert(100/(n-n))`, `boom2`: `insert(100/(n-n))`;
  rustc panic, WASM divide by zero).
- **Numbers:** 982 tests, selfhost **9/9** (`whole` **27,412,182 B**, valid),
  fixpoint **c2 == c3 = 27,417,185 B** (c1 27,417,839; 70.4 s), guest
  **1025/1365 MiB** (reserve 683), browser gz 3.27 MB, J5 454 / 8,138 ms
  (max module 46,872 B), dist **27,417,839 B** (SHA `9ae2818d…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 993 tests).

## v2.743 — Option::zip with tuple payload

- **`Option::zip` works on Option variables and returns
  `Option<(T,U)>`:** the new helper `option_zip_make` (scalar payloads,
  argument evaluated eagerly in `bs0/bs1` before the If; `Some/Some` ->
  tag 1 + receiver and argument payload, otherwise tag 0 + zero slots)
  builds the 3-slot enum `__opt_@tup(T,U)` via `ensure_opt_named` (parser
  marker `@tup(ta,tb)`). Mixed types are allowed when the argument is an
  Option **variable** (`Option<i32>.zip(Option<i64>)`); inline `Some(..)`
  takes the receiver's type (`a.zip(None)` therefore needs the tuple
  annotation, like rustc). Wired into `try_let_option` (unannotated) and
  `check_let_opt` (annotated; marker comparison by string equality,
  canonical scalar names). Selfhost finding: `parse_opt_tuple` elements are
  `(Ty,String)` tuples with a custom-enum field — direct `v[i].0` access
  is forbidden in the subset ("nur skalar-subfelder direkt lesbar"), so
  the annotation is compared as a string instead. Regression
  `option_zip_rustc_parity` = **79** (12 checks: unannotated + if-let,
  annotated, None sides (Some/None, None/Some, None/None), inline Some,
  annotated `zip(None)`, mixed i32/i64, is_none; rustc 79/79) plus trap
  parity (`boom`: `a.zip(Some(100/(n-n)))` — argument eager; rustc
  panic, WASM divide by zero).
- **Numbers:** 981 tests, selfhost **9/9** (`whole` **27,386,734 B**, valid),
  fixpoint **c2 == c3 = 27,391,741 B** (c1 27,392,391; 89.0 s), guest
  **1024/1363 MiB** (reserve 685), browser gz 3.27 MB, J5 454 / 10,343 ms
  (max module 46,872 B), dist **27,392,391 B** (SHA `98762515…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 992 tests).

## v2.742 — Option::filter and is_some_and on locals

- **`Option::filter` works on Option variables** (scalar payloads
  i32/i64/f32/f64/bool): the new helper `option_filter_make` binds the
  closure parameter by value to the payload, infers the bool predicate and
  builds the 2-slot result via a nested If (Some + predicate true ->
  payload, otherwise None); the predicate is **not** evaluated on `None`
  (lazy probe with a runtime division by zero). **`is_some_and`** and
  **`is_none_or`** (Rust 1.82+) return bool and live in the Option-variable
  MethodCall dispatch (closure only in the Some branch, result slot +
  Eq(1)); `let bb: bool = a.is_some_and(..)` and conditions/negations work.
  The dispatcher `option_or_and_xor_make` was extended with `filter`; hooks
  in `try_let_option`/`check_let_opt` next to or/and/xor. rustc-compatible
  closure form: `filter` takes `&T`, so the shared source uses
  `|x| *x > lim` (deref is a no-op in the subset). String/custom payloads,
  `zip` and direct chains remain boundaries. Regression
  `option_filter_is_some_and_rustc_parity` = **16388** (15 checks: filter
  Some/None/annotated/if-let, i64/f64/bool, closure with outer variable,
  is_some_and true/false/None, bool let, is_none_or three cases; rustc
  16388/16388) plus trap parity (`boom1` is_some_and division body on
  Some, `boom2` filter division predicate on Some; rustc panic/WASM trap)
  and a lazy check (`lazy`: None returns 0 without trapping).
- **Numbers:** 980 tests, selfhost **9/9** (`whole` **27,343,831 B**, valid),
  fixpoint **c2 == c3 = 27,348,838 B** (c1 27,349,488; 91.2 s), guest
  **1023/1361 MiB** (reserve 687), browser gz 3.26 MB, J5 454 / 10,401 ms
  (max module 46,872 B), dist **27,349,488 B** (SHA `1bd904c3…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 991 tests).

## v2.741 — Option::xor on locals

- **`Option::xor` works on Option variables** (scalar payloads
  i32/i64/f32/f64/bool): the new helper `option_xor_make` evaluates the
  argument **eagerly** in `bs0/bs1` before the `If` (rustc order) and
  uses a nested If: `Some/None` yields the receiver payload, `None/Some`
  the argument payload, `Some/Some` and `None/None` yield `None`.
  Dispatcher `option_or_and_xor_make`; hooks in `try_let_option` and
  `check_let_opt` next to or/and. String/custom payloads stay boundaries,
  `zip` (tuple payload) remains open. Regression
  `option_xor_rustc_parity` = **2050** (13 checks: all four tag
  combinations incl. Option-variable/inline arguments, annotated form,
  if-let, match, i64, bool incl. `== Some(true)`; rustc 2050/2050) plus
  trap parity (`boom`: `Some(1).xor(Some(100/(n-n)))`; rustc exit 101,
  WASM divide by zero — the argument is evaluated eagerly even with a
  `Some` receiver).
- **Numbers:** 979 tests, selfhost **9/9** (`whole` **27,287,026 B**, valid),
  fixpoint **c2 == c3 = 27,292,033 B** (c1 27,292,683; 91.4 s), guest
  **1021/1359 MiB** (reserve 689), browser gz 3.26 MB, J5 454 / 10,570 ms
  (max module 46,872 B), dist **27,292,683 B** (SHA `47ea83dc…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 990 tests).

## v2.740 — Option::or/and on locals

- **`Option::or` and `Option::and` work on Option variables** (scalar
  payloads i32/i64/f32/f64/bool): the new helper `option_and_or_make`
  evaluates the argument **eagerly** in `bs0/bs1` slots before the `If`
  (rustc order: traps in the non-taken branch still fire); `or` yields
  the receiver on `Some` and the argument otherwise, `and` yields the
  argument on `Some` and `None` otherwise. Wired into unannotated `let`
  (`try_let_option`) and annotated `let r: Option<T>` (`check_let_opt`);
  string/custom payloads stay boundaries, `xor`/`zip` remain open.
  Regression `option_or_and_rustc_parity` = **16383** (14 checks: or/and
  with Some/None arguments, Option variables as arguments, annotated,
  is_some, if-let, match, i64) plus trap parity (`boom`: `and(Some(100/(n-n)))`
  on None; `boom2`: `or(Some(100/(n-n)))` on Some; rustc exit 101, WASM
  divide by zero).
- **Numbers:** 978 tests, selfhost **9/9** (`whole` **27,252,375 B**, valid),
  fixpoint **c2 == c3 = 27,257,382 B** (c1 27,258,032; 90.4 s), guest
  **1019/1358 MiB** (reserve 690), browser gz 3.25 MB, J5 454 / 10,437 ms
  (max module 46,872 B), dist **27,258,032 B** (SHA `0d93f835…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 989 tests).

## v2.739 — Result::ok/err as Option locals

- **`let o = f(..).ok();` and `let e = f(..).err();`** (and the annotated
  `let o: Option<T> = ...`) work for Result-returning calls with scalar
  payloads: the new helper `result_ok_err_make` materializes the call via
  `CallStore` (`[tag, ok, err]`) and builds a 2-slot Option (tag==1 for
  `ok`, tag==0 for `err`; payload slot from the callee metadata
  `fn_ret_ok_at`/`fn_ret_err_at`, ok-slot count via `payload_slots`); one
  side may be `()` (`Result<i32,()>` / `Result<(),i32>`). Wired into
  `try_let_option` (detection also for chain ok/err inits) and
  `check_let_opt` (payload check against the annotation). Direct chains
  such as `f(x).ok().unwrap_or(..)`/`is_some()` remain a boundary
  (selfhost enum-assignment/comparison limits; deliberately out of this
  wave). Selfhost gate findings: `Box::new(vals[i].clone())` and enum
  assignments from `if`/call are not allowed in the subset — replaced by
  typed intermediate variables; the direct-chain detection was removed.
  Regression `result_ok_err_option_rustc_parity` = **65535** (16 checks:
  ok/err Some/None, unwrap_or defaults, is_some/is_none pairs, one-sided
  unit payloads, annotated form, if-let and match on the option locals;
  rustc 65535/65535).
- **Numbers:** 977 tests, selfhost **9/9** (`whole` **27,210,484 B**, valid),
  fixpoint **c2 == c3 = 27,215,491 B** (c1 27,216,141; 70.5 s), guest
  **1018/1356 MiB** (reserve 692), browser gz 3.25 MB, J5 454 / 8,046 ms
  (max module 46,872 B), dist **27,216,141 B** (SHA `6021b7ac…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 988 tests).

## v2.738 — Option map/and_then/or_else on locals

- **`Option::map`, `Option::and_then` and `Option::or_else` work on
  Option variables** (previously only on Option calls such as
  `v.get(i).map(..)`): the new helper `option_closure_make`
  (scalar payloads i32/i64/f32/f64/bool) builds a 2-slot result via an
  `If` on `tag == 1`; `map` binds the payload parameter and infers the
  closure body, `and_then`/`or_else` use `option_field_values` for the
  Option body (Some/None/Option variable/call; If-bodies remain a
  boundary). `or_else` returns the receiver on `Some` without evaluating
  the closure; `map`/`and_then` on `None` are lazy as well (oracle with
  division-by-zero bodies in the non-taken branches). Wired into
  unannotated `let` (`try_let_option`) and annotated `let r: Option<T>`
  (`check_let_opt`); string/custom payloads and chain expressions remain
  boundaries. Selfhost gate finding: `Box::new(vals[i].clone())` is not
  allowed in the subset (Box argument must be var/enum literal/call) —
  replaced by typed intermediate variables. Regression
  `option_map_and_then_or_else_rustc_parity` = **4095** (12 checks; rustc
  4095/4095) plus trap parity (`boom`: `and_then(|x| Some(100 / (x - 3)))`
  on Some(3)).
- **Numbers:** 976 tests, selfhost **9/9** (`whole` **27,172,402 B**, valid),
  fixpoint **c2 == c3 = 27,177,409 B** (c1 27,178,059; 94.2 s), guest
  **1017/1355 MiB** (reserve 693), browser gz 3.24 MB, J5 454 / 10,577 ms
  (max module 46,872 B), dist **27,178,059 B** (SHA `c550d705…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 987 tests).

## v2.737 — String::split_at

- **`let (a, b) = s.split_at(i);` works for strings** (previously only
  `Vec::split_at` was recognized and rejected with "keine vec-variable"):
  the `split_at_lettuple` branch falls back to the string path for
  non-vec receivers (`is_str_operand`), reads the pair via `str_slots`,
  checks `0 <= i <= len` (otherwise a trap like the rustc panic), and
  defines both bindings as string views (`[ptr, i]` and
  `[ptr+i, len-i]`, cap 0). Receivers are string variables and string
  fields; `_` names are allowed. Byte semantics: non-ASCII char
  boundaries are not checked (documented boundary; rustc panics there).
  Regression `string_split_at_rustc_parity` = **2047** (11 checks: middle,
  edges 0/len, field receiver, `_` binding, lengths, contents; rustc
  2047/2047) plus trap parity (`boom`: `split_at(9)` on "abc").
- **Numbers:** 975 tests, selfhost **9/9** (`whole` **27,104,721 B**, valid),
  fixpoint **c2 == c3 = 27,109,728 B** (c1 27,110,378; 84.6 s), guest
  **1015/1352 MiB** (reserve 696), browser gz 3.24 MB, J5 454 / 9,784 ms
  (max module 46,872 B), dist **27,110,378 B** (SHA `76151ceb…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 986 tests).

## v2.736 — Path::strip_prefix component semantics

- **`Path::strip_prefix(base).unwrap()` / `.expect(msg)`** return the
  component-conforming remainder instead of a string-prefix remainder:
  two new generated helpers `__wrs_path_strip_prefix_off` (forward match
  like starts_with, byte offset of the next kept element or -1) and
  `__wrs_path_trim_end` (end of the last kept element, trailing slashes
  and dots normalized). The remainder is `[off, trim_end)`; on Err
  (root status mismatch, too short/different: `/a/b`.strip_prefix(`a`),
  `a/b`.strip_prefix(`/a`), `/xab`.strip_prefix(`xa`)) unwrap/expect trap
  like rustc. Raw behavior matches rustc: `/a/./b`.strip_prefix(`/a`) =
  `b`, `a//b/c`.strip_prefix(`a`) = `b/c`, empty pattern yields the
  trimmed path, `/a/b/c`.strip_prefix(`/a/b/c/`) = empty. The `prepare`
  trigger also recognizes `.strip_prefix(`; the path marker from v2.734 is
  reused; string strip_prefix keeps string semantics. Regression
  `path_strip_prefix_component_rustc_parity` = **1073741823** (30 Ok
  truth-table cases incl. root mix, double/trailing slashes, dots,
  empty pattern/path, remainder `../b`; plus two Err traps; rustc
  1073741823/1073741823).
- **Numbers:** 974 tests, selfhost **9/9** (`whole` **27,081,370 B**, valid),
  fixpoint **c2 == c3 = 27,086,377 B** (c1 27,087,027; 89.8 s), guest
  **1014/1351 MiB** (reserve 697), browser gz 3.22 MB, J5 454 / 10,629 ms
  (max module 46,872 B), dist **27,087,027 B** (SHA `9bb21139…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 985 tests).

## v2.735 — Path::starts_with component semantics

- **`Path::starts_with` compares path components** instead of string
  prefixes: the generated helper block now also contains
  `__wrs_path_starts_with` (forward comparison, slash/`.` normalization,
  CurDir only leading, `..` normal, empty pattern true, absolute and
  relative patterns require the same root status — `/a/b`.starts_with(`a`)
  = false). The `prepare` trigger also recognizes `.starts_with(` next to
  `.ends_with(` (still only with `Path::new(`/`PathBuf::new(`). The path
  marker from v2.734 is reused; strings keep string semantics. Regression
  `path_starts_with_component_rustc_parity` = **1073741823** (26
  truth-table cases incl. root/relative mix, /xab-xa, empty pattern/path,
  trailing/double slashes, `.`/`..`; plus with_file_name/to_path_buf
  propagation and string controls; rustc 1073741823/1073741823).
- **Numbers:** 973 tests, selfhost **9/9** (`whole` **27,012,568 B**, valid),
  fixpoint **c2 == c3 = 27,017,575 B** (c1 27,018,225; 87.5 s), guest
  **1011/1348 MiB** (reserve 700), browser gz 3.21 MB, J5 454 / 9,372 ms
  (max module 46,872 B), dist **27,018,225 B** (SHA `b6ec518f…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 984 tests).

## v2.734 — Path::ends_with component semantics

- **`Path::ends_with` compares path components** instead of string
  suffixes: a generated helper `__wrs_path_ends_with` (appended by
  `prepare` only for sources with `Path::new(`/`PathBuf::new(` +
  `.ends_with(`) walks both paths backwards, skips repeated slashes and
  normalized `.` components (leading `.` stays CurDir), treats `..` as a
  normal component, returns true for an empty pattern, and accepts
  absolute patterns only against an absolute, fully consumed base
  (`/a/b`.ends_with(`/b`) = false, `/a/b`.ends_with(`b`) = true).
  Path variables are marked via the `\u{1}path:<name>` alias (from
  `Path::new`/`PathBuf::new`, propagated through with_extension/
  with_file_name/to_path_buf); string variables keep string semantics.
  `Path::starts_with` still uses string semantics (documented remaining
  boundary). Regression `path_ends_with_component_rustc_parity` =
  **1073741886** (30 truth-table cases incl. /xab-ab, absolute/relative
  patterns, trailing/double slashes, `.`/`..`, empty path, root; plus
  with_file_name/to_path_buf propagation and two string controls; rustc
  1073741886/1073741886).
- **Numbers:** 972 tests, selfhost **9/9** (`whole` **26,989,697 B**, valid),
  fixpoint **c2 == c3 = 26,994,704 B** (c1 26,995,354; 85.5 s), guest
  **1010/1347 MiB** (reserve 701), browser gz 3.21 MB, J5 454 / 10,270 ms
  (max module 46,872 B), dist **26,995,354 B** (SHA `e95ee767…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 983 tests).

## v2.733 — fs::write bytes

- **`fs::write(p, &v)` / `fs::write(p, v)` accept `Vec<u8>`** in addition
  to strings: the byte path takes the vector's ptr/len (`vec_ref`, U8
  elements only; Vec fields work too), the string path is unchanged. The
  content is copied into the VFS as before; mutating the vector after the
  write does not change the file. `vec![..]` literals with values >127,
  `bytes().collect()` sources and the `fs::read` roundtrip work.
  Regression `fs_write_bytes_rustc_parity` = **1023** (10 checks: 4-byte
  content incl. 0/200, overwrite, bytes().collect() source, mutation after
  write, roundtrip; rustc 1023/1023).
- **Numbers:** 971 tests, selfhost **9/9** (`whole` **26,957,484 B**, valid),
  fixpoint **c2 == c3 = 26,962,491 B** (c1 26,963,141; 84.5 s), guest
  **1009/1345 MiB** (reserve 703), browser gz 3.21 MB, J5 454 / 9,385 ms
  (max module 46,872 B), dist **26,963,141 B** (SHA `0d192b96…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 982 tests).

## v2.732 — Path::with_file_name and to_path_buf

- **`Path::with_file_name(name)`** is implemented (helper
  `str_path_with_file_name_slots`): trailing slashes are ignored, the last
  component is replaced (including an empty name), and root/parent/dotdot
  cases (`/`->`/x`, `/a`->`/x`, `c.txt`->`d`, `/a/b/`->`/a/x`,
  `/a/..`->`/a/../x`) follow rustc. **`to_path_buf()`** is an identity
  alias (like `clone`/`as_os_str`). `with_extension`/`with_file_name`/
  `to_path_buf` are now also recognized in unannotated lets and expression
  contexts (`is_str_operand`, `try_let_option` whitelist), and
  `to_string_lossy`/`to_owned`/`into_owned`/`as_os_str`/`to_str` are
  exempted from the unannotated Option heuristic. Regression
  `path_with_file_name_and_to_path_buf_rustc_parity` = **32767** (15
  checks; rustc 32767/32767).
- **Numbers:** 970 tests, selfhost **9/9** (`whole` **26,956,270 B**, valid),
  fixpoint **c2 == c3 = 26,961,277 B** (c1 26,961,927; 88.8 s), guest
  **1009/1345 MiB** (reserve 703), browser gz 3.20 MB, J5 454 / 9,963 ms
  (max module 46,872 B), dist **26,961,927 B** (SHA `8c009807…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 981 tests).

## v2.731 — Path convenience methods and metadata results

- **`p.exists()`, `p.is_file()`, `p.is_dir()`** work on path strings
  (variables and chain receivers such as `Path::new("x").exists()`); they
  map to the existing `fs::exists`/`fs::is_file`/`fs::is_dir` paths
  (`infer_methodcall` for method calls, `infer_chain` for chains).
  `p.metadata()` works in `match`/`if let Ok(m)` with a variable receiver
  (`match_fs_metadata`/`iflet_fs_metadata`); `m.is_file()`/`m.len()` stay
  in the existing metadata branch (guarded via the `\u{1}meta:` alias).
  `fs::metadata(p).is_ok()`/`.is_err()` return bool. An inline chain in
  `if let` remains a parser boundary. Regression
  `path_metadata_methods_rustc_parity` = **4095** (11 checks; rustc
  4095/4095).
- **Numbers:** 969 tests, selfhost **9/9** (`whole` **26,861,804 B**, valid),
  fixpoint **c2 == c3 = 26,866,811 B** (c1 26,867,461; 88.5 s), guest
  **1005/1340 MiB** (reserve 708), browser gz 3.20 MB, J5 454 / 10,365 ms
  (max module 46,872 B), dist **26,867,461 B** (SHA `03cc3d28…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 980 tests).

## v2.730 — fs::read bytes

- **`fs::read(p)` returns the VFS content as `Vec<u8>`:**
  `.unwrap()`/`.expect(msg)` trap on a missing file, `.unwrap_or_default()`
  yields an empty vec, and the annotated direct form
  `let b: Vec<u8> = fs::read(p)` is a documented subset extension (missing
  file -> empty). The content is copied into its own buffer (`alloc` +
  `MemCopy`, `cap = len`), isolated from later VFS writes; `.len()`,
  indexing, `for`/`iter` and mutation work. New helper
  `fs_read_bytes_init`; detection in the `check_let_vec` U8 branch
  (call plus chain unwrap/expect/unwrap_or_default). Regression
  `fs_read_bytes_rustc_parity` = **255** (9 checks; rustc 255/255) plus
  trap parity (`boom`: rustc exit 101, WASM trap) and an extension check
  (direct form missing -> 0/7).
- **Numbers:** 968 tests, selfhost **9/9** (`whole` **26,849,762 B**, valid),
  fixpoint **c2 == c3 = 26,854,769 B** (c1 26,855,419; 88.7 s), guest
  **1004/1339 MiB** (reserve 709), browser gz 3.19 MB, J5 454 / 10,400 ms
  (max module 46,872 B), dist **26,855,419 B** (SHA `8b131822…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 979 tests).

## v2.729 — fs::read_to_string result methods

- **`fs::read_to_string` result methods:** `.unwrap()` now traps on a
  missing file (previously it silently returned an empty string),
  `.expect(msg)` is supported (1 argument, traps on Err; the message is
  not reproduced), `.unwrap_or(default)` returns the content or the
  eagerly evaluated default string, and `.is_ok()`/`.is_err()` return a
  bool (also negated, as `let`, and in conditions). New helpers
  `fs_read_to_string_parts` (found + content slots, 0/0 default) and
  `fs_read_to_string_found` share the lookup; hooks live in `str_slots`
  (unwrap/expect/unwrap_or; `is_str_operand` extended) and `infer_chain`
  (is_ok/is_err). Regression
  `fs_read_to_string_result_methods_rustc_parity` = **1023** (10 checks)
  plus trap parity (`boom`: rustc exit 101, WASM trap).
- **Numbers:** 967 tests, selfhost **9/9** (`whole` **26,833,346 B**, valid),
  fixpoint **c2 == c3 = 26,838,353 B** (c1 26,839,003; 85.7 s), guest
  **1003/1338 MiB** (reserve 710), browser gz 3.19 MB, J5 454 / 10,259 ms
  (max module 46,872 B), dist **26,839,003 B** (SHA `74cf0ec6…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 978 tests).

## v2.728 — fs::read_to_string result forms

- **`fs::read_to_string` now works as a Result in the usual shapes:**
  `match fs::read_to_string(p) { Ok(v) => .., Err(_) => .. }` binds the
  VFS content as a String (`match_fs_read_to_string` binds `found` and
  loads the content via `LoadAt` offsets 12/16 inside the Ok arm;
  `Ok(_)`, `Err(_)` and `_` are allowed), string-valued matches run
  through `str_fs_read_match_slots` (temp pair + `str_if_assign` per
  arm, arm bodies and tail in one env scope), and `if let Ok(v)` /
  `if let Err(e)` work in statement position
  (`iflet_fs_read_to_string`; the VFS scan stays before the `if`).
  `.unwrap_or_default()` returns the content or an empty string.
  A missing file yields the previous empty string only for a direct
  annotated `let`; Result forms distinguish Ok/Err. The old boundary
  test `fs_error_ok_bind_lehnt_ab` became the positive
  `fs_error_ok_bind_liest_inhalt`. Regression
  `fs_read_to_string_forms_rustc_parity` = **1023** (10 checks;
  rustc-compiled and executed).
- **Numbers:** 966 tests, selfhost **9/9** (`whole` **26,794,993 B**, valid),
  fixpoint **c2 == c3 = 26,800,000 B** (c1 26,800,650; 82.7 s), guest
  **1002/1337 MiB** (reserve 711), browser gz 3.18 MB (staging smoke 3.19 MB),
  J5 454 / 9,569 ms (max module 46,872 B), dist **26,800,650 B**
  (SHA `8f347538…`), gate `--extended` **GATE OK** (audit 240/240,
  dashboard 977 tests).

## v2.727 — for matches

- **`for x in s.matches(pat)`** works now: the new branch
  `check_for_matches` collects via the existing
  `str_matches_collect_stmt` collector (non-overlapping, `str_eq` at
  every position, a hit advances by the pattern length) into a temp vec
  and iterates it forward (`idx = 0`, `idx < len`, `idx += 1`). An empty
  pattern traps like the other matches features (documented subset
  boundary). Var/chain/field receivers; `continue` is rejected.
  Regression `for_matches_rustc_parity` = **8191** (13 checks incl.
  `abab`, `aaa`/`aa`, `aaaa`/`aa` and `abcabc`/`abc` (non-overlap), no
  match, empty string (0 iterations), field/call receivers, break,
  length sum; rustc-compiled and executed).
- **Numbers:** 965 tests, selfhost **9/9** (`whole` **26,672,256 B**, valid),
  fixpoint **c2 == c3 = 26,677,263 B** (c1 26,677,913; 62.7 s), guest
  **998/1332 MiB** (reserve 716), browser gz 3.17 MB, J5 454 / 7,628 ms
  (max module 46,872 B), dist **26,677,913 B** (SHA `9041fee5…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 976 tests).

## v2.726 — for splitn

- **`for x in s.splitn(n, sep)`** works now with the forward limit: the
  new branch `check_for_splitn` collects via `str_splitn_collect_stmt`
  (limit slot, n<=0 → empty list, rest segment at the n-th hit) into a
  temp vec and iterates it forward (`idx = 0`, `idx < len`, `idx += 1`)
  — rustc semantics including a dynamic `n` (`usize`). Var/chain/field
  receivers; `continue` is rejected like in the other split loops.
  Regression `for_splitn_rustc_parity` = **16383** (14 checks incl.
  n=0/1/2/5, rest segment, `a,b,,c` n=3, trailing separator, empty
  string (one empty segment), only separator, `::` separator, dynamic
  `usize` n, field/call receivers, break, length sum; rustc-compiled
  and executed).
- **Numbers:** 964 tests, selfhost **9/9** (`whole` **26,641,168 B**, valid),
  fixpoint **c2 == c3 = 26,646,175 B** (c1 26,646,825; 63.5 s), guest
  **997/1331 MiB** (reserve 717), browser gz 3.17 MB, J5 454 / 7,588 ms
  (max module 46,872 B), dist **26,646,825 B** (SHA `1d132bd8…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 975 tests).

## v2.725 — for rsplit_terminator

- **`for x in s.rsplit_terminator(sep)`** works now: the existing
  `check_for_rsplit` branch has a `term` mode — the segments come from
  `split_collect_stmt(..., term=true)` (forward terminator vec, the
  trailing empty segment is dropped) and are iterated backwards
  (`idx = len-1`, condition `idx >= 0`, step `idx -= 1`), which is
  exactly the rustc order from back to front. The vec creation lives in
  the small return helper `rsplit_collect_stmt` (selfhost subset: an
  `if` expression with an enum from calls was not allowed).
  Var/chain/field receivers; `continue` is rejected like in the other
  split loops. Regression `for_rsplit_terminator_rustc_parity` =
  **4079** (12 checks incl. trailing separator, `a,b,,`, `a,,b`, empty
  string (0 iterations), only-separator, single word, `::` separator,
  field/call receivers, break, length sum; rustc-compiled and executed).
- **Numbers:** 963 tests, selfhost **9/9** (`whole` **26,607,234 B**, valid),
  fixpoint **c2 == c3 = 26,612,241 B** (c1 26,612,891; 62.7 s), guest
  **996/1329 MiB** (reserve 719), browser gz 3.17 MB, J5 454 / 7,580 ms
  (max module 46,872 B), dist **26,612,891 B** (SHA `97773c62…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 974 tests).

## v2.724 — float exp precision <1e-4

- **`format!("{:.p}e", x)`** and **`{:.p}E`** now work for magnitudes
  **< 1e-4** (previously a trap in the `__exp_prec` guard): the new
  generated helper `__wrs_precsmall` (reusing the `__wrs_sm_*` big-int
  functions) takes the exact decimal expansion of N = mant·5^k, keeps
  the first p+1 significant digits, rounds **half-to-even** at the cut
  (exact ties → last digit even) and propagates an overflow as
  `1.0e(e10+1)`; subnormals (5e-324 → `4.94066e-324` at p=5), f32
  values and negative signs included; p stays limited to 0..15 as
  before, `>= 1e23` still traps. Regression
  `float_exp_precision_small_magnitude_rustc_parity` = masks
  **262143x6** (108 checks in 6 segments: 12 f64 values × p
  0/1/2/3/5/10/15 incl. 5e-324/1e-100/2.2e-200/0.00009999999999999999,
  3 negative, 6 `{:.p}E`, 3 f32 values incl. 1.4e-45; rustc-compiled
  and executed).
- **Numbers:** 962 tests, selfhost **9/9** (`whole` **26,590,303 B**, valid),
  fixpoint **c2 == c3 = 26,595,310 B** (c1 26,595,960; 62.5 s), guest
  **995/1329 MiB** (reserve 719), browser gz 3.16 MB, J5 454 / 7,701 ms
  (max module 46,872 B), dist **26,595,960 B** (SHA `65000497…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 973 tests).

## v2.723 — small floats <1e-4 + lexer exact negative exponents

- **Small float magnitudes** (`|x| < 1e-4`) now work for
  `format!("{}", x)`, `format!("{:?}", x)` and `format!("{:e}", x)`
  (previously an `unreachable` trap): the new generated helper
  `__wrs_dbgsmall` (plus `__wrs_sm_trim/mul/copy/cmp/add/sub/digits`)
  computes the exact decimal expansion (N = mant·5^k as base-1e9
  `Vec<i64>` limbs, normalization to 61 quotient bits via bit-oriented
  long division against 10^k, then the shortest search m=1..17 with
  round-half-to-even and the interval check including the
  **asymmetric lower interval** at powers of two; f32 uses the 2^28
  widened interval and the subnormal parity shift; output positional
  for Display resp. `d.dddde±k` for Debug). `__dbg_float_parts`
  delegates at `ax < 0.0001` and applies the sign.
- **Second (real) fix:** the lexer converted negative decimal exponents
  as `mant / (repeatedly multiplied 10^k)` — double-rounded from
  k > 22 and up to **5 ulp** wrong (1e-100, 2.2e-200, 5e-324,
  0.00009999999999999999). The new `dec_float_neg` performs an exact
  big-int long division (base-2^32 limbs, normalization, 61 bits,
  sticky/half-even, single-step subnormal grid); 40,000 random
  literals match `str::parse::<f64>` bit-exactly. Subset finding:
  shift counts must have the same type as the value
  (`1u64 << (qb as i64)`, rustc-compatible). Regression
  `float_small_magnitude_rustc_parity` = masks
  **8388607/8388607/2097151** (67 checks in 3 segments: `{}`/`{:?}`
  for 15 f64 values incl. 1e-5/1.2345678901234567e-10/1e-100/5e-324/
  1e-300/f64::MIN_POSITIVE range, 4 negative, `{:e}` for 6, 8 f32
  values incl. 1.4e-45, f32-negative and f32-`{:e}`; rustc-compiled and
  executed).
- **Numbers:** 961 tests, selfhost **9/9** (`whole` **26,572,509 B**, valid),
  fixpoint **c2 == c3 = 26,577,516 B** (c1 26,578,166; 68.2 s), guest
  **994/1326 MiB** (reserve 722), browser gz 3.13 MB, J5 454 / 7,546 ms
  (max module 44,968 B), dist **26,578,166 B** (SHA `f30763e1…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 972 tests).

## v2.722 — String to_owned

- **`String::to_owned()`** is now an identity like `clone()`: the
  identity method lists (`unwrap_clone_expr`, map projection,
  `str_slots` chain arms, `is_str_operand`, string init paths) include
  `to_owned`, and `has_clone_src`/`clone_src_name` recognise it for
  clone semantics. Works for annotated lets, comparisons (`== "ab"`,
  `!= "x"`), `.len()`, `push_str(&s.to_owned())`,
  `format!("{}", s.to_owned())`, struct field receivers
  (`p.s.to_owned()`) and chains (`s.to_owned().to_owned()`). Not
  supported (documented boundary): unannotated `let u = s.to_owned();`
  (clone has a special path there, to_owned does not). Regression
  `string_to_owned_identity_rustc_parity` = **767** (10 cases incl.
  chains and field receivers; rustc-compiled and executed).
- **Numbers:** 960 tests, selfhost **9/9** (`whole` **26,505,794 B**, valid),
  fixpoint **c2 == c3 = 26,510,801 B** (c1 26,511,451; 62.5 s), guest
  **988/1320 MiB** (reserve 728), browser gz 3.13 MB, J5 454 / 7,925 ms,
  dist **26,511,451 B** (SHA `176d8e60…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 971 tests).

## v2.721 — env unwrap_or_default

- **`env::var(k).unwrap_or_default()`** (and `std::env::var(k)`) now
  work: `is_str_operand` accepts the chain and `str_slots` returns the
  empty string as a static default — in WASM the environment is empty,
  `env::var` always yields `Err` there, so the default matches rustc for
  an unset variable. Wired into `let s: String = ...`, `== ""`, `.len()`,
  `.is_empty()`, `format!`, `push_str` and `.clone()`. Regression
  `env_var_unwrap_or_default_rustc_parity` = **255** (8 cases with two
  unset variables; rustc-compiled and executed).
- **Numbers:** 959 tests, selfhost **9/9** (`whole` **26,505,201 B**, valid),
  fixpoint **c2 == c3 = 26,510,208 B** (c1 26,510,858; 65.6 s), guest
  **988/1320 MiB** (reserve 728), browser gz 3.13 MB, J5 454 / 7,239 ms,
  dist **26,510,858 B** (SHA `f0340e35…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 970 tests).

## v2.720 — {:.p} any magnitude + lexer exact exponents

- **`format!("{:.p}", x)`** now works for **any finite magnitude** (up to
  f64::MAX): `__wrs_fmt_big` uses a `Vec<u64>` limb list of variable
  length (base 1e9, 1e18 mantissa from `f64_bits`, doubling loop with
  carry push) instead of three fixed limbs; longest output 309 digits.
  Traps only on inf (guard `ax >= 1.0/0.0`).
- **Lexer bugfix (root cause):** the first probes for 9.9e30 diverged by
  1 ulp because the lexer computed positive decimal exponents as
  `mant_u * (repeatedly multiplied 10^e)` — beyond e > 22 `10^e` is no
  longer exact in f64 and the double rounding produced wrong literals
  (e.g. 9.9e30 bits-1). The new big-int converter
  `dec_float_pos(mant_u, e)` (base-2^32 limbs, ×10 loop, bit-length
  detection, right shift with half/sticky and round-to-nearest-even,
  `f64::from_bits` scaling) now yields rustc-exact literals; the bits of
  9.9e30 match. Regression
  `float_fmt_precision_big_magnitude_rustc_parity` = **511** (9 cases:
  1e23/1.5e25/9.9e30/1e100/1e300/f64::MAX, negative values, p=0..5;
  rustc-compiled and executed).
- **Numbers:** 958 tests, selfhost **9/9** (`whole` **26,502,341 B**, valid),
  fixpoint **c2 == c3 = 26,507,348 B** (c1 26,507,998; 62.9 s), guest
  **988/1320 MiB** (reserve 728), browser gz 3.13 MB, J5 454 / 7,459 ms
  (max module 38,955 B), dist **26,507,998 B** (SHA `ce78e880…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 969 tests).

## v2.719 — {:.p} >= 1e22

- **`format!("{:.p}", x)`** now also works for magnitudes **>= 1e22**
  (up to < 1e23): a new generated helper `__wrs_fmt_big(x, prec, neg)`
  (appended from `lib.rs` to all format branches) computes the exact
  f64 integer digits via the 3-limb method (mantissa/exponent from
  `f64_bits`, doubling loop, base-1e9 limbs l0/l1/l2, `__wrs_pad9` for
  9-digit zero padding) and appends `.` + p zeros;
  `float_str_slots_fmt` calls it for 1e22 <= ax < 1e23 via a CallStore
  (String ABI = 3 slots!) and still traps from 1e23. Key findings: for
  `{:.p}` rustc prints the EXACT f64 value (not the shortest form), so
  the shortest helper is not enough; the first IR variant failed on the
  String ABI (n=2 instead of 3 → leftover on the stack) and was
  replaced by the helper. `has_float` now also detects `digit.digit`
  and `digit e digit` literals. Regression
  `float_fmt_precision_1e22_rustc_parity` = **16383** (14 cases incl.
  p=0/1/2/3/4/5, negative values, 1.25e22/7.77e22/8.5e22 exact values,
  1e21, f32; rustc-compiled and executed).
- **Numbers:** 957 tests, selfhost **9/9** (`whole` **26,502,208 B**, valid),
  fixpoint **c2 == c3 = 26,507,215 B** (c1 26,507,865; 62.9 s), guest
  **988/1320 MiB** (reserve 728), browser gz 3.12 MB, J5 454 / 7,998 ms
  (max module 38,862 B), dist **26,507,865 B** (SHA `0f9e4db2…`), gate
  `--extended` **GATE OK** (audit 240/240, dashboard 968 tests).

## v2.718 — float display < 1e23

- The float formatters now support magnitudes **< 1e23** (previously
  < 1e22): the guard in the `__dbg_float_parts` large path and in the
  `__exp_prec` helper was raised from `1.0e22` to `1.0e23`; `{}`, `{:?}`
  and `{:e}` now work for 1e22 including neighbours like 1.5e22, 4.2e22,
  8.5e22, 9.9e22, negative values, 17-digit mantissas and f32 values
  (e.g. `format!("{:?}", 1e22f32)` == `"1e22"`). Digit extraction and
  the shortest/rounding windows keep producing rustc-exact strings;
  `>= 1e23` traps deliberately (new documented boundary), the two
  existing trap tests were moved to 1e23. `{:.p}` (decimal precision)
  keeps the old 1e22 boundary (mid path uses u64 arithmetic; separate
  item). Regression `float_display_magnitude_1e22_rustc_parity` =
  **8191** (13 cases incl. 1e22/1.5e22/9.9e22, `{:e}` with 17 digits,
  4.2e22 debug, negative, 1e21, f32; rustc-compiled and executed).
- **Numbers:** 956 tests, selfhost **9/9** (`whole` **26,477,548 B**, valid),
  fixpoint **c2 == c3 = 26,482,555 B** (c1 26,483,205; 72.1 s), guest
  **986/1318 MiB** (reserve 730), browser gz 3.12 MB, J5 454 / 8,157 ms,
  dist **26,483,205 B** (SHA `6aab9e6e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 967 tests).

## v2.717 — Vec join compare

- **`v.join(sep)`** now also works in string comparisons
  (`== "a,b"`, `!= ..`, `.len()`, `push_str(&v.join(..))`):
  `is_str_operand` recognises `join` as `MethodCall` and
  `FieldMethodCall` when the receiver is a Vec with Str elements
  (`vec_ref(.., "str")`); the existing `str_join_slots` lowering becomes
  reachable from comparison/argument contexts. Regression
  `vec_join_compare_rustc_parity` = **1023** (10 cases incl.
  Vec<String>/Vec<&str> from split, empty separator, multi-char
  separator, empty vec (`== ""`), single element, len, `push_str`;
  rustc-compiled and executed).
- **Numbers:** 955 tests, selfhost **9/9** (`whole` **26,477,548 B**, valid),
  fixpoint **c2 == c3 = 26,482,555 B** (c1 26,483,205; 69.2 s), guest
  **986/1318 MiB** (reserve 730), browser gz 3.12 MB, J5 454 / 8,136 ms,
  dist **26,483,205 B** (SHA `23212ed0…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 966 tests).

## v2.716 — for rsplit

- **`for x in s.rsplit(sep)`** works now: the new branch
  `check_for_rsplit` collects via `str_rsplit_collect` into a temp vec
  and iterates it through an index loop (`LoadAt` stride 12, off 0/4) —
  giving the rustc order from back to front (including the trailing
  empty segment). Var/chain/field receivers; `continue` in the body is
  rejected like in the other split loops. Selfhost finding on the way:
  a direct assignment `rs_sep = args[0].clone()` to an enum variable is
  not allowed in the subset — fixed with a typed intermediate
  (`let rs1: Expr = ...`). Regression `for_rsplit_rustc_parity` =
  **255** (8 cases incl. order cba, index counting, trailing separator,
  single segment, empty string (one empty segment), match in the body,
  `:` separator; rustc-compiled and executed).
- **Numbers:** 954 tests, selfhost **9/9** (`whole` **26,475,530 B**, valid),
  fixpoint **c2 == c3 = 26,480,537 B** (c1 26,481,187; 75.7 s), guest
  **986/1318 MiB** (reserve 730), browser gz 3.12 MB, J5 454 / 7,309 ms,
  dist **26,481,187 B** (SHA `bbdf677e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 965 tests).

## v2.715 — matches next/last/nth

- **`s.matches(pat).next()`**, `.last()` and `.nth(k)` work now as
  `Option<&str>`: the new collector `str_matches_collect_stmt` scans
  non-overlapping (`str_eq` at each position, a hit pushes `(rp+i,
  plen)` and jumps `i += plen`, otherwise `i += 1`) into a temp vec;
  next/last run through the new `hit10` branch (tag = `len>0`, index 0
  resp. `len-1`), nth through `hit8` mode 5 (tag = `k >= 0 && k < len`,
  load at `k`). Wired into if-let, option comparisons (`== Some(..)`,
  `== None`, `!= Some(..)`) and `.is_some()/.is_none()`;
  var/chain/field receivers; an empty pattern traps like split
  (documented subset boundary). Regression
  `str_matches_next_last_nth_rustc_parity` = **32767** (17 cases incl.
  next/last/nth 0/1/2/5, non-overlapping (`aaa` / `aa`), `abab`, empty
  string (None), dynamic `usize` k, `!=`, is_some/is_none, if-let bind;
  rustc-compiled and executed).
- **Numbers:** 953 tests, selfhost **9/9** (`whole` **26,444,445 B**, valid),
  fixpoint **c2 == c3 = 26,449,452 B** (c1 26,450,102; 84.8 s), guest
  **985/1316 MiB** (reserve 732), browser gz 3.11 MB, J5 454 / 7,073 ms,
  dist **26,450,102 B** (SHA `743dbd96…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 964 tests).

## v2.714 — Vec iter position compare

- **`v.iter().position(pred) == Some(k)`** (and `!= Some(k)`, `== None`,
  `!= None`) work now for Vec elements (scalar/String): the option
  comparison path (`got_opt`) calls the existing `analyze_iter_position`
  + `emit_position_scan` before the string sources and materialises
  `[tag, index]` in a 2-slot temp; `if let Some(i)` and
  `.is_some()/.is_none()` were already supported, `rposition` yields
  the last match index. Regression
  `vec_iter_position_compare_rustc_parity` = **8191** (15 cases incl.
  duplicates (rposition = last index), empty vec (None), Vec<String>,
  `!=`, if-let bind; rustc-conform with `*x`, compiled and executed).
- **Numbers:** 952 tests, selfhost **9/9** (`whole` **26,378,656 B**, valid),
  fixpoint **c2 == c3 = 26,383,663 B** (c1 26,384,313; 80.8 s), guest
  **982/1312 MiB** (reserve 736), browser gz 3.11 MB, J5 454 / 9,064 ms,
  dist **26,384,313 B** (SHA `18698dfa…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 963 tests).

## v2.713 — chars/bytes rev position

- **`s.chars().rev().position(pred)`** and
  **`s.bytes().rev().position(pred)`** work now as `Option<usize>`: the
  detection recognises the `rev()` wrapper before `chars()`/`bytes()`
  (`str_chars_position_expr`), the scan runs backwards (`revscan` =
  `rev0 || revpos0`; init `len-1`, condition `ii >= 0`, step
  `ii -= 1`) and a hit stores `len-1-ii` (`revpos0`). Wired into
  if-let, option comparisons (`== Some(k)`, `== None`, `!= Some(..)`)
  and `.is_some()/.is_none()`. **`rposition` on `Rev<Chars>` is
  rejected** (rustc: no `ExactSizeIterator`); `bytes().rposition`
  stays unchanged. Regression `chars_rev_position_rustc_parity` =
  **15871** (15 cases incl. multiple hits (last char wins), bytes-rev,
  empty string, `&&` predicate, if-let bind, negation;
  rustc-compiled and executed).
- **Numbers:** 951 tests, selfhost **9/9** (`whole` **26,374,709 B**, valid),
  fixpoint **c2 == c3 = 26,379,716 B** (c1 26,380,366; 81.0 s), guest
  **982/1312 MiB** (reserve 736), browser gz 3.11 MB, J5 454 / 9,285 ms,
  dist **26,380,366 B** (SHA `e1b9e941…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 962 tests).

## v2.712 — rsplit_terminator next/last/nth

- **`s.rsplit_terminator(sep).next()`**, `.last()` and `.nth(k)` work
  now as `Option<&str>`: the vec comes from
  `split_collect_stmt(term=true)` (forward terminator semantics, the
  trailing empty segment is dropped) and is mirrored for the reverse
  view — next/last through the extended `hit5` branch (`rterm5`:
  last = index 0, next = `len-1`), nth through `hit8` mode 4
  (`idx = len-1-k`, tag `k >= 0 && k < len`). Wired into if-let,
  option comparisons and `.is_some()/.is_none()`; var/chain/field
  receivers. Regression
  `str_rsplit_terminator_next_last_nth_rustc_parity` = **30719**
  (16 cases incl. trailing/non-trailing separator, `a,,b` inner empty
  segment, empty string (oracle: `None`), dynamic `usize` k, `!=`,
  is_some/is_none, if-let bind; rustc-compiled and executed).
- **Numbers:** 950 tests, selfhost **9/9** (`whole` **26,371,221 B**, valid),
  fixpoint **c2 == c3 = 26,376,228 B** (c1 26,376,878; 81.9 s), guest
  **981/1311 MiB** (reserve 737), browser gz 3.11 MB, J5 454 / 9,214 ms,
  dist **26,376,878 B** (SHA `7859ea0e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 961 tests).

## v2.711 — rsplit next/last/nth

- **`s.rsplit(sep).next()`**, `.last()` and `.nth(k)` work now as
  `Option<&str>`: the reversed temp vec comes from `str_rsplit_collect`
  (the existing collector that copies the forward segments backwards
  into the vec). next/last run through the new `hit9` branch in the
  next/last block (tag = `len>0`, index 0 resp. `len-1`), nth through
  the existing `hit7` branch (flag `rsplit7`, tag = `k >= 0 && k < len`,
  load at `k`). Semantics: `rsplit().next()` = last forward segment,
  `.last()` = first, `.nth(k)` = k-th from the end; wired into if-let,
  option comparisons and `.is_some()/.is_none()`; var/chain/field
  receivers. Regression `str_rsplit_next_last_nth_rustc_parity` =
  **32767** (16 cases incl. next/last/nth 0/1/2/9, trailing separator,
  empty string, dynamic `usize` k, `!=`, is_some/is_none, if-let bind;
  rustc-compiled and executed).
- **Numbers:** 949 tests, selfhost **9/9** (`whole` **26,367,609 B**, valid),
  fixpoint **c2 == c3 = 26,372,616 B** (c1 26,373,266; 83.8 s), guest
  **981/1311 MiB** (reserve 737), browser gz 3.10 MB, J5 454 / 9,674 ms,
  dist **26,373,266 B** (SHA `cdb2c0e5…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 960 tests).

## v2.710 — lines/split nth

- **`s.lines().nth(k)`**, **`s.split_whitespace().nth(k)`** and
  **`s.split_terminator(sep).nth(k)`** work now as `Option<&str>`: a
  dedicated `nth` branch (`hit8`) sits **before** the next/last branch
  and collects per mode via `lines_collect_stmt`, `split_ws_collect_stmt`
  resp. `split_collect_stmt(term=true)` into a temp vec, sets the tag to
  `k >= 0 && k < len` and loads the element at index `k` (dynamic `k`
  included). Wired into `if let Some(x)`, option comparisons
  (`== Some(..)`, `== None`, `!= Some(..)`) and
  `.is_some()/.is_none()`; var/chain/field receivers. Regression
  `str_lines_split_nth_rustc_parity` = **16383** (15 cases incl. lines
  0/1/2/3/9, split_whitespace with multiple spaces, split_terminator
  with trailing separator, dynamic `usize` k, is_some/is_none, empty
  string, if-let bind; rustc-compiled and executed).
- **Numbers:** 948 tests, selfhost **9/9** (`whole` **26,347,092 B**, valid),
  fixpoint **c2 == c3 = 26,352,099 B** (c1 26,352,749; 84.3 s), guest
  **980/1310 MiB** (reserve 738), browser gz 3.10 MB, J5 454 / 10,168 ms,
  dist **26,352,749 B** (SHA `086fb24b…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 959 tests).

## v2.709 — split nth

- **`s.split(sep).nth(k)`** works now as `Option<&str>`: the new `nth`
  branch in `opt_str_chain_parts` collects via `split_collect_stmt` into
  a temp vec, sets the tag to `k >= 0 && k < len` and loads the element
  at index `k` (dynamic `k` included); wired into `if let Some(x)`,
  option comparisons (`== Some("b")`, `== None`, `!= Some(..)`) and
  `.is_some()/.is_none()`; var/chain/field receivers. Regression
  `str_split_nth_rustc_parity` = **4095** (13 cases incl. nth 0/1/2/3/9,
  dynamic `usize` k, `!=`, is_some/is_none, empty string, if-let bind;
  rustc-compiled and executed).
- **Numbers:** 947 tests, selfhost **9/9** (`whole` **26,316,290 B**, valid),
  fixpoint **c2 == c3 = 26,321,297 B** (c1 26,321,947; 84.3 s), guest
  **979/1308 MiB** (reserve 740), browser gz 3.10 MB, J5 454 / 10,208 ms,
  dist **26,321,947 B** (SHA `1e29febc…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 958 tests).

## v2.708 — splitn/rsplitn next/last

- **`s.splitn(n, sep).next()/last()`** and
  **`s.rsplitn(n, sep).next()/last()`** work now as `Option<&str>`
  sources: temp vec via `split_collect_stmt` with a limit slot
  (`splitn`) resp. `str_rsplitn_collect_stmt` (`rsplitn`), `splitn(0)`
  is treated as an empty list, tag = `len>0`, first/last element via
  `Load`; wired into if-let, option comparisons and
  `.is_some()/.is_none()`. Side finding: `split_collect_stmt`'s `limit`
  is a **slot** (not a value) — the v2.708 call passes a limit slot; the
  v2.668 regression `strings_splitn_collect_rustc_parity` stays green.
  Regression `str_splitn_rsplitn_next_last_rustc_parity` = **4095**
  (13 cases incl. n=0/1, rest segment, is_some/is_none, if-let bind;
  rustc-compiled and executed).
- **Numbers:** 946 tests, selfhost **9/9** (`whole` **26,293,329 B**, valid),
  fixpoint **c2 == c3 = 26,298,336 B** (c1 26,298,986; 82.6 s), guest
  **978/1307 MiB** (reserve 741), browser gz 3.09 MB, J5 454 / 9,293 ms,
  dist **26,298,986 B** (SHA `5b2024e4…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 957 tests).

## v2.707 — bytes rposition

- **`s.bytes().rposition(pred)`** works now as `Option<usize>`: the
  existing `str_chars_position_base` gained a `rev0` variant (init
  `len-1`, condition `ii >= 0`, step `ii -= 1`), wired into
  `if let Some(i)`, option comparisons (`== Some(k)`, `== None`,
  `!= Some(..)`) and `.is_some()/.is_none()`. **`chars().rposition` is
  deliberately rejected** (rustc: `Chars` is not an
  `ExactSizeIterator`, the method does not exist there). Regression
  `bytes_rposition_rustc_parity` = **1023** (10 cases: last/absent
  byte, single-char string, empty string, is_some/is_none, `&&`
  predicate, if-let bind; rustc-compiled and executed).
- **Numbers:** 945 tests, selfhost **9/9** (`whole` **26,266,245 B**, valid),
  fixpoint **c2 == c3 = 26,271,252 B** (c1 26,271,902; 79.7 s), guest
  **976/1306 MiB** (reserve 742), browser gz 3.09 MB, J5 454 / 9,265 ms,
  dist **26,271,902 B** (SHA `a34367fc…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 956 tests).

## v2.706 — chars/bytes position

- **`s.chars().position(pred)`** and **`s.bytes().position(pred)`** work
  now as `Option<usize>`: the new helper `str_chars_position_base`
  builds a byte scan (`[tag,found]` slots, predicate per byte,
  `found=-1`; `pre_setup` is emitted before the loop so the length slot
  is set for the while check). Wired into `if let Some(i) =
  s.chars().position(pred)`, option comparisons (`== Some(k)`,
  `== None`, `!= Some(..)`) and `.is_some()/.is_none()`; var/chain
  receivers. Regression `chars_bytes_position_rustc_parity` = **1023**
  (11 cases incl. chars/bytes, hit/no hit, empty string, `&&` predicate,
  if-let bind; rustc-compiled and executed).
- **Numbers:** 944 tests, selfhost **9/9** (`whole` **26,265,164 B**, valid),
  fixpoint **c2 == c3 = 26,270,171 B** (c1 26,270,821; 78.6 s), guest
  **976/1306 MiB** (reserve 742), browser gz 3.08 MB, J5 454 / 9,938 ms,
  dist **26,270,821 B** (SHA `b5b38ce4…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 955 tests).

## v2.705 — split_terminator next/last

- **`s.split_terminator(sep).next()`** and `.last()` work now as
  `Option<&str>` sources: the `next`/`last` branch in
  `opt_str_chain_parts` collects via `split_collect_stmt` with
  `term_mode=true` into a temp vec (trailing separator correctly
  dropped), sets the tag to `len>0` and loads the first resp. last
  element. Wired into `if let Some(x) = s.split_terminator(sep).next()`,
  option comparisons (`== Some("a")`, `== None`, `!= Some(..)`) and
  `.is_some()/.is_none()`. Regression
  `str_split_terminator_next_last_rustc_parity` = **3903** (13 cases
  incl. trailing/non-trailing separator, empty string, separator only,
  single word, if-let bind, negation; the rustc oracle confirms that
  `"".split_terminator(",")` is empty).
- **Numbers:** 943 tests, selfhost **9/9** (`whole` **26,185,298 B**, valid),
  fixpoint **c2 == c3 = 26,190,305 B** (c1 26,190,955; 79.7 s), guest
  **973/1302 MiB** (reserve 746), browser gz 3.08 MB, J5 454 / 8,965 ms,
  dist **26,190,955 B** (SHA `7e3ddcba…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 954 tests).

## v2.704 — split_whitespace next/last

- **`s.split_whitespace().next()`** and **`s.split_whitespace().last()`**
  work now as `Option<&str>` sources: the `next`/`last` branch in
  `opt_str_chain_parts` collects via the existing `split_ws_collect_stmt`
  into a temp vec (correct whitespace semantics), sets the tag to
  `len>0` and loads the first resp. last element (`last` with index
  `len-1`). An empty string or pure whitespace yields `None`. Wired into
  `if let Some(x) = s.split_whitespace().next()`, option comparisons
  (`== Some("a")`, `== None`, `!= Some(..)`) and
  `.is_some()/.is_none()`. Regression
  `str_split_whitespace_next_last_rustc_parity` = **8191** (13 cases
  incl. leading/trailing spaces, multiple spaces, single word, empty
  string, whitespace only, if-let binds, negations; rustc-compiled and
  executed).
- **Numbers:** 942 tests, selfhost **9/9** (`whole` **26,167,988 B**, valid),
  fixpoint **c2 == c3 = 26,172,995 B** (c1 26,173,645; 133.5 s), guest
  **972/1301 MiB** (reserve 747), browser gz 3.08 MB, J5 454 / 8,015 ms,
  dist **26,173,645 B** (SHA `7bb7234a…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 953 tests). **Pause point.**

## v2.703 — lines next/last option

- **`s.lines().next()`** and **`s.lines().last()`** work now as
  `Option<&str>` sources: the `opt_str_chain_parts` branch (detector
  `split_next_last_expr` for `split` and `lines`) builds byte scans —
  `next` up to the first `\n`, `last` backwards to the last `\n` after
  trimming one trailing `\n`; an empty string yields `None` (tag=0).
  Wired into `if let Some(x) = s.lines().next()`, option comparisons
  (`== Some("a")`, `== None`, `!= Some(..)`) and
  `.is_some()/.is_none()`. Regression
  `str_lines_next_last_rustc_parity` = **4095** (13 cases incl. trailing
  `\n`, `"a\n"` -> last "a", empty string -> None, single-line string,
  negations, if-let bind; rustc-compiled and executed).
- **Numbers:** 941 tests, selfhost **9/9** (`whole` **26,153,445 B**, valid),
  fixpoint **c2 == c3 = 26,158,452 B** (c1 26,159,102; 98.9 s), guest
  **972/1300 MiB** (reserve 748), browser gz 3.08 MB, J5 454 / 10,556 ms,
  dist **26,159,102 B** (SHA `95e4555e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 952 tests).

## v2.702 — split next/last option

- **`s.split(sep).next()`** and **`s.split(sep).last()`** work now as
  `Option<&str>` sources: the new branch in `opt_str_chain_parts` yields
  `(tag=1, ptr, len)` — `next` is the segment up to the first separator
  (or the whole string), `last` the segment after the last separator (or
  the whole string); `split_next_last_expr` recognizes the shape (var,
  chain, field receivers). Wired into `if let Some(x) =
  s.split(sep).next()`, option comparisons (`== Some("a")`, `== None`,
  `!= Some(..)`) and `.is_some()/.is_none()`. Regression
  `str_split_next_last_rustc_parity` = **1023** (10 cases incl. trailing
  separator -> Some(""), empty string -> Some(""), no separator -> whole
  string, if-let binds, negations; rustc-compiled and executed).
- **Numbers:** 940 tests, selfhost **9/9** (`whole` **26,123,791 B**, valid),
  fixpoint **c2 == c3 = 26,128,798 B** (c1 26,129,448; 129.1 s), guest
  **970/1298 MiB** (reserve 750), browser gz 3.07 MB, J5 454 / 7,944 ms,
  dist **26,129,448 B** (SHA `a7e37eec…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 951 tests).

## v2.701 — rev/enumerate+skip/take count

- **`v.iter().rev().skip(2).count()`** (also `skip(2).rev()`,
  `take(2).rev()`, `rev().take(2)`, `enumerate().skip(k)`, dynamic k,
  skip/take > len, empty vec) works now for `Vec<scalar>`: the new
  helper `iter_adapter_count` peels `rev`/`enumerate`/`skip`/`take`
  from the outside in (at most one skip/take), takes the base length via
  `analyze_iter_base` and builds the clamped count (`skip`: `len-k` for
  `k<len`, else 0; `take`: `k` for `k<len`, else `len`). The helper
  only activates when `rev`/`enumerate` is present in the chain — the
  existing skip/take count path stays unchanged. Regression
  `iter_adapter_count_rev_skip_take_rustc_parity` = **1023** (11 cases
  incl. order combinations, dynamic k, skip/take > len, empty vec;
  rustc-compiled and executed).
- **Numbers:** 939 tests, selfhost **9/9** (`whole` **26,052,667 B**, valid),
  fixpoint **c2 == c3 = 26,057,674 B** (c1 26,058,324; 94.2 s), guest
  **967/1295 MiB** (reserve 753), browser gz 3.06 MB, J5 454 / 9,119 ms,
  dist **26,058,324 B** (SHA `3da5d9d9…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 950 tests).

## v2.700 — bytes nth option

- **`s.bytes().nth(k)`** works now via the existing `__wrs_chars_nth`
  helper: the parser collapse (previously `chars()` only) accepts
  `bytes()` receivers too (method call and field method call); the
  helper already reads `as_bytes()[n]`, so the byte semantics are exact.
  This enables `if let Some(b) = s.bytes().nth(k)`, `== Some(b)`,
  `== None` and `.is_some()/.is_none()`. Regression
  `bytes_nth_option_rustc_parity` = **255** (9 cases incl. index 0/mid,
  index == len -> None, large index, is_some/is_none, empty string,
  single-char string; rustc-compiled and executed).
- **Numbers:** 938 tests, selfhost **9/9** (`whole` **26,033,100 B**, valid),
  fixpoint **c2 == c3 = 26,038,107 B** (c1 26,038,757; 65.6 s), guest
  **967/1294 MiB** (reserve 754), browser gz 3.06 MB, J5 454 / 9,362 ms,
  dist **26,038,757 B** (SHA `b4f4985e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 949 tests).

## v2.699 — next/last is_some/is_none

- **`s.chars().next().is_some()`**, `s.chars().last().is_none()` and the
  `bytes()` variants work now: the `infer_chain` branch uses
  `str_chars_next_expr`/`str_chars_next_parts` (tag slot of the
  `[tag,payload]` option), `is_some` compares the tag with 1, `is_none`
  negates it; `unwrap_or` on next/last stays deliberately rejected (only
  implemented for find/rfind). Regression
  `chars_bytes_next_last_is_some_rustc_parity` = **255** (8 cases incl.
  next/last for chars and bytes, empty string, negations; rustc-compiled
  and executed).
- **Numbers:** 937 tests, selfhost **9/9** (`whole` **26,033,048 B**, valid),
  fixpoint **c2 == c3 = 26,038,055 B** (c1 26,038,705; 75.1 s), guest
  **967/1294 MiB** (reserve 754), browser gz 3.06 MB, J5 454 / 8,847 ms,
  dist **26,038,705 B** (SHA `29d94e29…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 948 tests).

## v2.698 — to_degrees/to_radians

- **`x.to_degrees()`** and **`x.to_radians()`** work now for `f64`/`f32`:
  the float dispatch builds `x * factor` with the exact f64 factor
  `57.29577951308232` resp. `0.017453292519943295` (bit-identical to
  `180.0/PI` and `PI/180.0`, verified via Python; written as a literal
  because `std::f64::consts::PI` does not resolve in the selfhost
  subset), the `numm` method list was extended. Regression
  `float_to_degrees_radians_rustc_parity` = **63** (7 cases incl.
  180-degree exactness, zero, negative angle, f32 variants;
  rustc-compiled and executed).
- **Numbers:** 936 tests, selfhost **9/9** (`whole` **26,026,173 B**, valid),
  fixpoint **c2 == c3 = 26,031,180 B** (c1 26,031,830; 70.6 s), guest
  **966/1294 MiB** (reserve 754), browser gz 3.06 MB, J5 454 / 7,879 ms,
  dist **26,031,830 B** (SHA `9c2bd4c7…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 947 tests).

## v2.697 — find/rfind option compare

- **`s.find(pat) == Some(k)`**, `s.rfind(pat) == Some(k)`, `== None` and
  `!= Some(k)` work now: the new helpers `str_find_expr` and
  `str_find_option_base` recognize `find`/`rfind` (var and chain
  receivers), build `[tag,fd]` option slots via `str_find_scan`
  (tag = fd >= 0) and are evaluated in the option comparison **before**
  the `opt_method_temp` branch (which would otherwise infer the
  expression as a normal method and reject it). Regression
  `str_find_option_compare_rustc_parity` = **127** (7 cases incl.
  rfind-Some, None, negation, empty pattern, other char; rustc-compiled
  and executed).
- **Numbers:** 935 tests, selfhost **9/9** (`whole` **26,023,650 B**, valid),
  fixpoint **c2 == c3 = 26,028,657 B** (c1 26,029,307; 84.5 s), guest
  **966/1294 MiB** (reserve 754), browser gz 3.06 MB, J5 454 / 7,788 ms,
  dist **26,029,307 B** (SHA `c85bb71e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 946 tests).

## v2.696 — bytes().next()/last() option

- **`s.bytes().next()`** and **`s.bytes().last()`** work now in option
  comparisons (`== Some(97)`, `== None`, `!= Some(..)`): the new helper
  `bytes_next_last_from_str` builds `[tag, byte]` slots (tag = `len>0`,
  payload = `LoadByte` at position 0 resp. `len-1`),
  `str_chars_next_expr`/`str_chars_next_parts` dispatch for `chars` and
  `bytes`. Regression `bytes_next_last_option_rustc_parity` = **95**
  (7 cases incl. empty string == None, negation, single-char string;
  rustc-compiled and executed).
- **Numbers:** 934 tests, selfhost **9/9** (`whole` **26,007,399 B**, valid),
  fixpoint **c2 == c3 = 26,012,406 B** (c1 26,013,056; 81.7 s), guest
  **965/1293 MiB** (reserve 755), browser gz 3.06 MB, J5 454 / 7,341 ms,
  dist **26,013,056 B** (SHA `6a63a816…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 945 tests).

## v2.695 — chars().last() option

- **`s.chars().last()`** works now in option comparisons
  (`== Some('d')`, `!= Some(..)`, `== None`): the UTF-8 decoding was
  extracted into `chars_next_from_pair(p, l, ctx)`, `chars_last_from_str`
  starts the view at `len-1` (ASCII; empty string -> None via length 0)
  and `str_chars_next_expr`/`_parts` handle `next` and `last`. Regression
  `chars_last_option_rustc_parity` = **31** (6 cases: last char, negation,
  different word, empty == None, next control, wrong char; rustc-compiled
  and executed).
- **Numbers:** 933 tests, selfhost **9/9** (`whole` **25,988,776 B**, valid),
  fixpoint **c2 == c3 = 25,993,783 B** (c1 25,994,433; 65.6 s), guest
  **965/1292 MiB** (reserve 756), browser gz 3.06 MB, J5 454 / 7,690 ms,
  dist **25,994,433 B** (SHA `bfc53120…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 944 tests).

## v2.694 — rev/enumerate count

- **`let n: i32 = s.chars().rev().count() as i32`** (also `bytes`,
  `char_indices`) and `v.iter()/into_iter().rev()/enumerate().count()`
  work now: the count branch treats `rev`/`enumerate` as 1:1 terminals
  (char/byte counters resp. Vec length via `analyze_iter_base`;
  `enumerate` for Vec additionally in the existing block). Regression
  `rev_enumerate_count_rustc_parity` = **63** (6 cases: chars/bytes
  rev-count, Vec iter enumerate/rev, empty string, into_iter enumerate;
  rustc-compiled and executed).
- **Numbers:** 932 tests, selfhost **9/9** (`whole` **25,965,588 B**, valid),
  fixpoint **c2 == c3 = 25,970,595 B** (c1 25,971,245; 59.0 s), guest
  **964/1291 MiB** (reserve 757), browser gz 3.06 MB, J5 454 / 7,915 ms,
  dist **25,971,245 B** (SHA `41c7d302…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 943 tests).

## v2.693 — map/filter-map count

- **`let n: i32 = s.split(sep).map(f).count() as i32`** and
  `s.split(sep).filter(pred).map(f).count()` (also `rsplit`,
  `split_terminator`, `lines`, string/char patterns, chain/field
  receivers) work now for `Vec<&str>`: since `map` is 1:1 and lazy and
  `count` never invokes the map closure (rustc semantics), the new
  dispatch in the count branch uses the existing base/filter counters
  (`str_split_count`/`str_split_term_count`/`str_split_filter_count`/
  `str_lines_count`/`str_lines_filter_count`). Regression
  `str_split_lines_map_count_rustc_parity` = **63** (6 cases:
  split/lines map-count, filter+map-count, split_terminator, rsplit;
  rustc-compiled and executed).
- **Numbers:** 931 tests, selfhost **9/9** (`whole` **25,946,233 B**, valid),
  fixpoint **c2 == c3 = 25,951,240 B** (c1 25,951,890; 66.3 s), guest
  **964/1290 MiB** (reserve 758), browser gz 3.06 MB, J5 454 / 7,124 ms,
  dist **25,951,890 B** (SHA `81a95cf4…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 942 tests).

## v2.692 — split filter count

- **`let n: i32 = s.split(sep).filter(pred).count() as i32`** (also
  `rsplit`, `split_terminator`, string/char patterns, chain/field
  receivers) works now for `Vec<&str>`: the new helper
  `str_split_filter_count` collects via `split_collect_stmt` into a temp
  vec, binds the closure parameter as a string pair and counts the
  matches (predicate per element; pre_setup/pred_pre are separated so
  the split statements run only once before the loop). Regression
  `str_split_filter_count_rustc_parity` = **63** (6 cases: counting/
  filtering empty segments, starts_with filter, split_terminator,
  rsplit, empty string; rustc-compiled and executed).
- **Numbers:** 930 tests, selfhost **9/9** (`whole` **25,924,238 B**, valid),
  fixpoint **c2 == c3 = 25,929,245 B** (c1 25,929,895; 70.3 s), guest
  **963/1290 MiB** (reserve 758), browser gz 3.05 MB, J5 454 / 8,176 ms,
  dist **25,929,895 B** (SHA `cf914f2b…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 941 tests).

## v2.691 — replacen char patterns

- **`let t: String = s.replacen(',', ";", n)`** works now: the parser
  coercion `map_char_pattern_args` (previously split/rsplit/
  split_terminator/matches/find/rfind/contains/starts_with/ends_with/
  strip_prefix/strip_suffix/replace/splitn/rsplitn) now covers
  `replacen` (pattern at position 0); string patterns stay unchanged.
  Regression `str_replacen_char_pattern_rustc_parity` = **31** (5 cases:
  limit 1/2, `'a'` pattern, no match, dynamic k, empty replacement;
  rustc-compiled and executed).
- **Numbers:** 929 tests, selfhost **9/9** (`whole` **25,888,384 B**, valid),
  fixpoint **c2 == c3 = 25,893,391 B** (c1 25,894,041; 64.1 s), guest
  **961/1288 MiB** (reserve 760), browser gz 3.05 MB, J5 454 / 8,015 ms,
  dist **25,894,041 B** (SHA `f0b371f4…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 940 tests).

## v2.690 — rsplit collect

- **`let v: Vec<&str> = s.rsplit(sep).collect()`** works now for
  `Vec<&str>` (string and char patterns, chain/field receivers): the new
  helper `str_rsplit_collect` collects via the existing
  `split_collect_stmt` into a temp vec and copies the elements backwards
  via a VecPushStr loop. Regression
  `str_rsplit_collect_rustc_parity` = **31** (5 cases: order c,b,a;
  chain receiver; empty string; empty segments; char pattern;
  rustc-compiled and executed).
- **Numbers:** 928 tests, selfhost **9/9** (`whole` **25,888,313 B**, valid),
  fixpoint **c2 == c3 = 25,893,320 B** (c1 25,893,970; 66.4 s), guest
  **961/1288 MiB** (reserve 760), browser gz 3.05 MB, J5 454 / 7,466 ms,
  dist **25,893,970 B** (SHA `13038556…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 939 tests).

## v2.689 — find/rfind as values

- **`s.find(pat)`** and **`s.rfind(pat)`** now work in value position:
  `.is_some()`, `.is_none()` and `.unwrap_or(default)` are evaluated
  directly (new helper `str_find_scan`, forward/backward scan over
  `str_eq`, fd = -1 when absent, empty pattern included; var and chain
  receivers). Regression `str_find_rfind_value_rustc_parity` = **255**
  (9 cases incl. is_some/is_none, defaults, empty string with empty
  pattern, chain receiver; rustc-compiled and executed).
- **Numbers:** 927 tests, selfhost **9/9** (`whole` **25,861,495 B**, valid),
  fixpoint **c2 == c3 = 25,866,502 B** (c1 25,867,152; 59.7 s), guest
  **960/1286 MiB** (reserve 762), browser gz 3.04 MB, J5 454 / 7,490 ms,
  dist **25,867,152 B** (SHA `0b72874a…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 938 tests).

## v2.688 — to_ascii_case string aliases

- **`let u: String = s.to_ascii_uppercase()`** and `to_ascii_lowercase()`
  work now as aliases of the existing ASCII case helpers
  (`str_case_from_base`): variables, chains (also
  `String::from(..).to_ascii_lowercase().to_ascii_uppercase()`), literal
  receivers and unannotated lets; `is_str_operand`, the
  `check_let_str_fill` recognizer and the error lists were extended.
  Regression `string_to_ascii_case_rustc_parity` = **31** (5 cases incl.
  chains, empty string, mixed sequence; rustc-compiled and executed).
- **Numbers:** 926 tests, selfhost **9/9** (`whole` **25,816,070 B**, valid),
  fixpoint **c2 == c3 = 25,821,077 B** (c1 25,821,727; 58.7 s), guest
  **958/1284 MiB** (reserve 764), browser gz 3.04 MB, J5 454 / 7,090 ms,
  dist **25,821,727 B** (SHA `fc181edf…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 937 tests).

## v2.687 — chars enumerate/char_indices

- **`for (i, c) in s.chars().enumerate()`** and
  `for (i, c) in s.char_indices()` work now (new helper
  `check_for_chars_enum`, byte index = char index for ASCII, continue and
  break included); additionally `s.char_indices().count()` and
  `s.chars().enumerate().count()` are wired to the char-count alias
  (`str_chars_count`). Regression
  `chars_char_indices_enumerate_rustc_parity` = **127** (7 cases incl.
  enumerate accumulator, continue, char_indices concatenation, count
  aliases, empty string, break; rustc-compiled and executed).
- **Numbers:** 925 tests, selfhost **9/9** (`whole` **25,815,650 B**, valid),
  fixpoint **c2 == c3 = 25,820,657 B** (c1 25,821,307; 60.8 s), guest
  **958/1284 MiB** (reserve 764), browser gz 3.04 MB, J5 454 / 7,181 ms,
  dist **25,821,307 B** (SHA `0e284b49…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 936 tests).

## v2.686 — env result methods

- **`std::env::var(NAME).unwrap_or(String::from("dflt"))`** and
  `unwrap_or_else(|_| String::from("lazy"))` (also unannotated and with a
  `format!` default) work now: `str_slots` handles `env::var` receivers
  (static Err stub) for `unwrap_or` (eager default) and
  `unwrap_or_else` (lazy closure body, VarError parameter bound as a
  dummy, 0/1 params), `is_str_operand` recognizes both forms for
  unannotated lets. Regression
  `env_var_unwrap_or_unwrap_or_else_rustc_parity` = **63/47** (5 cases
  incl. eager default, lazy closure, format! default, is_ok; VarError
  `|_|`; oracle uses remove_var).
- **Numbers:** 924 tests, selfhost **9/9** (`whole` **25,763,094 B**, valid),
  fixpoint **c2 == c3 = 25,768,101 B** (c1 25,768,751; 58.2 s), guest
  **957/1283 MiB** (reserve 765), browser gz 3.03 MB, J5 454 / 7,152 ms,
  dist **25,768,751 B** (SHA `45fa7017…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 935 tests).

## v2.685 — lines/split skip/take collect

- **`let v: Vec<&str> = s.lines().skip(1).collect()`** (also `take(k)`,
  `split(sep)`, `split_terminator`) works now: the new helper
  `str_collect_skip_take` first collects into a temp vec (existing
  split/lines collectors) and then copies the range
  `start=min(k,len)`, `cnt=min(k,len-start)` (take) resp. `len-start`
  (skip) via a VecPushStr loop. k is evaluated once. `skip().take()`
  stays a boundary (as with the other chains). Regression
  `str_split_lines_skip_take_collect_rustc_parity` = **1023** (10 cases
  incl. skip>len, take(0), split_terminator, dynamic k, empty string;
  rustc-compiled and executed). Side finding: MemCopy range copying lost
  elements in the test — replaced by the explicit VecPushStr loop.
- **Numbers:** 923 tests, selfhost **9/9** (`whole` **25,744,540 B**, valid),
  fixpoint **c2 == c3 = 25,749,549 B** (c1 25,750,197; 58.8 s), guest
  **956/1282 MiB** (reserve 766), browser gz 3.03 MB, J5 454 / 7,487 ms,
  dist **25,750,197 B** (SHA `c9ddb455…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 934 tests).

## v2.684 — Vec iter collect chains

- **`let w: Vec<i32> = v.into_iter().rev().collect()`** (also `skip(k)`,
  `take(k)`, `map`, `filter`, 1–2 adapters in any order, `rev` before or
  after the adapters) works now for `Vec<scalar/String>`: the new helper
  `lower_iter_collect_chain` builds one loop (loop direction follows the
  outer `rev`, `skip`/`take` act as a guard on the iteration index, k is
  evaluated once before the loop). Regression
  `vec_iter_collect_rev_skip_take_rustc_parity` = **32767** (15 cases
  incl. into_iter plain/rev/skip/take, map+rev, rev+map, skip+map,
  take+rev, rev+skip, filter+rev, rev+filter, Vec<String> rev/skip,
  i64, f64; rustc-compiled and executed). Side findings:
  `take().rev()` ordering fixed, skip-k evaluated outside the guard,
  `chain(...)` bases deliberately not taken over (rust100
  `filter_collect` stays green), selfhost subset rebuild (two fixed
  adapter slots instead of `Vec<Vec<TStmt>>` indexing).
- **Numbers:** 922 tests, selfhost **9/9** (`whole` **25,697,286 B**, valid),
  fixpoint **c2 == c3 = 25,702,295 B** (c1 25,702,943; 58.2 s), guest
  **955/1280 MiB** (reserve 768), browser gz 3.02 MB, J5 454 / 7,104 ms,
  dist **25,702,943 B** (SHA `66d7106e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 933 tests).

## v2.683 — String::from_iter

- **`let t: String = String::from_iter(s.chars())`** works now (also with
  map/filter/rev/skip and `bytes().map(|b| b as char)`):
  `check_let_str_fill` rewrites the call onto the existing collect chain;
  `call_returns_str` recognizes the form for unannotated lets. Regression
  `string_from_iter_rustc_parity` = **63** (6 cases incl. map, rev,
  filter, skip, bytes source; rustc-compiled and executed).
- **Numbers:** 921 tests, selfhost **9/9** (`whole` **25,616,217 B**, valid),
  fixpoint **c2 == c3 = 25,621,226 B** (c1 25,621,874; 57.5 s), guest
  **951/1276 MiB** (reserve 772), browser gz 3.02 MB, J5 454 / 7,191 ms,
  dist **25,621,874 B** (SHA `c231effc…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 932 tests).

## v2.682 — String::replacen

- **`let t: String = s.replacen(pat, rep, n)`** works now:
  `str_replace_from` gained a limit (pass-1 match counter and pass-2
  replacement counter are capped; `replace` still calls it with `-1`
  = unlimited). Covered: n=0/1/2/large, dynamic n, empty replacement,
  non-overlapping matches (`"aaa".replacen("aa","b",1)` = `"ba"`).
  Boundary: empty pattern with replacen (documented). Regression
  `string_replacen_rustc_parity` = **4095** (12 cases incl. a replace
  control; rustc-compiled and executed).
- **Numbers:** 920 tests, selfhost **9/9** (`whole` **25,610,767 B**, valid),
  fixpoint **c2 == c3 = 25,615,776 B** (c1 25,616,424; 56.1 s), guest
  **951/1276 MiB** (reserve 772), browser gz 3.02 MB, J5 454 / 7,190 ms,
  dist **25,616,424 B** (SHA `708cbaeb…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 931 tests).

## v2.681 — skip/take chain adapters

- **`let t: String = s.chars().skip(1).collect()`**, `...take(2)...`,
  `chars().skip(1).map(..)`, `take(3).filter(..)`, `rev().skip(1)` and the
  `Vec<u8>`/`Vec<char>` targets work now: `collect_chain_parts` accepts
  `skip`/`take` as the first adapter (argument evaluated once before the
  loop) and the builders attach an if guard on the loop index (`j >= k`
  for skip, `j < k` for take). Combinations like `map().skip()` (skip
  after an adapter) deliberately stay out of scope. Regression
  `chars_bytes_skip_take_chains_rustc_parity` = **1023** (10 cases incl.
  rev+skip, take+filter, skip+filter, take(0), skip>len, Vec targets;
  rustc-compiled and executed).
- **Numbers:** 919 tests, selfhost **9/9** (`whole` **25,578,388 B**, valid),
  fixpoint **c2 == c3 = 25,583,397 B** (c1 25,584,045; 58.7 s), guest
  **950/1274 MiB** (reserve 774), browser gz 3.01 MB, J5 454 / 7,266 ms,
  dist **25,584,045 B** (SHA `7ba59aea…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 930 tests).

## v2.680 — trailing rev after adapters

- **`let t: String = s.chars().filter(..).map(..).rev().collect()`** and
  relatives (`.map().rev()`, `.filter().rev()`, bytes, `Vec<u8>` and
  `Vec<char>` targets) work now: `collect_chain_parts` peels an outer
  `rev` before the adapter chain and combines it via XOR with an inner
  rev (double rev cancels out; map/filter are element-wise, so the order
  is equivalent). Regression
  `adapter_chain_trailing_rev_rustc_parity` = **1023** (11 cases incl.
  double rev, filter+map+rev, String/bytes/char targets, empty string;
  rustc-compiled and executed).
- **Numbers:** 918 tests, selfhost **9/9** (`whole` **25,552,849 B**, valid),
  fixpoint **c2 == c3 = 25,557,858 B** (c1 25,558,506; 58.4 s), guest
  **949/1273 MiB** (reserve 775), browser gz 3.01 MB, J5 454 / 7,136 ms,
  dist **25,558,506 B** (SHA `50b0a695…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 929 tests).

## v2.679 — {:e} precision < 1e22

- **`format!("{:.2e}", 1.0e19)`** and `{:.pE}` (p 0–15) work now
  (previously a trap from 9.2e18 on): `__exp_prec` gained an f64 digit
  path — exact digit extraction (< 1e22), a 16-digit rounding window
  (p+1 digits, half-to-even), carry overflow yields `1e(exp+1)`
  (`9.5e21 {:.0e}` → `1e22`), negative values and f32 included.
  Regression `float_exp_precision_big_magnitude_rustc_parity` = **2047**
  (11 cases incl. p 0/2/15, E form, negative, f32, carry) plus an oracle
  sample of **1242/1242** checks (f64/f32, p 0/1/2/3/6/15).
  Boundary: `>= 1e22` traps.
- **Numbers:** 917 tests, selfhost **9/9** (`whole` **25,551,589 B**, valid),
  fixpoint **c2 == c3 = 25,556,598 B** (c1 25,557,246; 59.3 s), guest
  **949/1273 MiB** (reserve 775), browser gz 3.01 MB, J5 454 / 7,206 ms,
  dist **25,557,246 B** (SHA `e2b4ad5e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 928 tests).

## v2.678 — Vec<char> chains

- **`let v: Vec<char> = s.chars().collect()`** (identity) already worked;
  now `chars().rev()`, `map`, `filter`, `filter().map()`/`map().filter()`
  and `bytes().map(|b| b as char)` are supported too: the new helper
  `vec_char_collect_chain` builds a `Vec<i32>` run (prealloc 4*len,
  VecPush, adapter 1/2 as if/value wrappers, optional rev, cap = len).
  Regression `vec_char_collect_chains_rustc_parity` = **479** (9 cases
  incl. rev, to_ascii_uppercase, filter+map, map+filter, empty string,
  empty map, bytes source; rustc-compiled and executed).
- **Numbers:** 916 tests, selfhost **9/9** (`whole` **25,548,362 B**, valid),
  fixpoint **c2 == c3 = 25,553,371 B** (c1 25,554,019; 57.9 s), guest
  **949/1273 MiB** (reserve 775), browser gz 3.00 MB, J5 454 / 7,192 ms,
  dist **25,554,019 B** (SHA `69c09672…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 927 tests).

## v2.677 — filter/map adapter chains

- **`s.chars().filter(..).map(..).collect()`** and
  **`s.bytes().map(..).filter(..).collect()`** (also `filter().filter()`,
  `map().map()`, optional `rev()` first, String and `Vec<u8>` targets)
  work now: `collect_chain_parts` peels 1–2 adapters over chars/bytes and
  `bytes_collect_chain_build` builds one loop (value slot, adapter 1/2 as
  if/value wrappers, output length = match count for filters, cap = len+1).
  Regression `chars_bytes_adapter_chains_rustc_parity` = **32767** (16
  cases incl. rev, to_ascii_uppercase, digit filter, call receiver;
  rustc-compiled and executed). Selfhost fixes: call results are not
  assigned directly to Expr/TExpr variables (`src_e`, `a1_val`, `out_c1`
  … use typed let temporaries).
- **Numbers:** 915 tests, selfhost **9/9** (`whole` **25,474,498 B**, valid),
  fixpoint **c2 == c3 = 25,479,507 B** (c1 25,480,155; 57.6 s), guest
  **946/1270 MiB** (reserve 778), browser gz 2.99 MB, J5 454 / 7,221 ms,
  dist **25,480,155 B** (SHA `4f822faa…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 926 tests).

## v2.676 — float display/debug magnitudes < 1e22

- **`format!("{}", 1.0e19)`** and **`format!("{:?}", 9.3e18)`** work now
  (previously a trap from 9.2e18 on): the large path in
  `__dbg_float_parts` computes entirely in f64 — exact digit extraction
  (< 1e22), ULP/half-to-even from the f64 resp. f32 bits, shortest search
  over a 15-digit rounding window (covers f64 and f32 half-ULP up to 2^49),
  candidate rounding with carry; Debug strips mantissa trailing zeros
  (`1e19`, `1.5e19`). Regression
  `float_display_big_magnitude_rustc_parity` = **8191** (Display/Debug f64,
  negative, 9.5e21, 1e20, f32) plus an oracle sample of **1182/1182**
  checks over 591 random f64/f32 values (rustc-compiled and executed).
- **Boundary:** `>= 1e22` traps (exactness limit); the two trap tests were
  moved to `1e22`. Side finding: a 23-digit float literal
  (`1000...0.0`) overflowed the parser's u64 mantissa — the guard is
  written as `1.0e22`.
- **Numbers:** 914 tests, selfhost **9/9** (`whole` **25,381,258 B**, valid),
  fixpoint **c2 == c3 = 25,386,267 B** (c1 25,386,915; 58.1 s), guest
  **943/1265 MiB** (reserve 783), browser gz 2.99 MB, J5 454 / 7,209 ms,
  dist **25,386,915 B** (SHA `3c1e7928…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 925 tests).

## v2.675 — Vec<u8> from bytes chains

- **`let v: Vec<u8> = s.bytes().map(|b| ...).collect()`**,
  **`.filter(|b| ...)`** and **`.rev()`** work now: the new helper
  `vec_u8_from_bytes` builds byte vectors (map value slot + StoreByte,
  filter with a match counter (output length = matches), reverse copy
  from the end; cap = len+1). Regression
  `bytes_vec_map_filter_rev_rustc_parity` = **63** (n=0/3; map+1,
  filter !=/>=, rev, empty string, call receiver; rustc-compiled and
  executed).
- **Numbers:** 913 tests, selfhost **9/9** (`whole` **25,370,118 B**, valid),
  fixpoint **c2 == c3 = 25,375,127 B** (c1 25,375,775; 59.3 s), guest
  **942/1265 MiB** (reserve 783), browser gz 2.98 MB, J5 454 / 7,239 ms,
  dist **25,375,775 B** (SHA `b70861e1…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 924 tests).

## v2.674 — Path subset

- **`is_absolute` stub fixed:** both dispatchers now really check
  `len > 0 && byte[0] == '/'` (Unix), `is_relative` is the negation, so
  `Path::new("/tmp/x").is_absolute()` matches rustc (previously always
  false). Additionally: `join` on String variables (disambiguated
  against `Vec<String>::join`), `with_extension` (replace/remove/append,
  alloc + byte loop with last `/` and `.` scan; dotfiles remain a
  boundary), `display` (identity) incl. `.display().to_string()`,
  `to_str().unwrap_or(..)` (identity), and the path parts
  `file_name/extension/file_stem/parent().unwrap_or(..)` as a documented
  subset extension (rustc needs OsStr handling there). Regression
  `path_absolute_join_extension_rustc_parity` = **1023** (n=0/3; abs/rel,
  join, three with_extension forms, display, to_str) plus subset
  regression `path_parts_subset` = **63** (file_name, extension, parent,
  file_stem, missing extension, root parent).
- **Numbers:** 912 tests, selfhost **9/9** (`whole` **25,307,327 B**, valid),
  fixpoint **c2 == c3 = 25,312,336 B** (c1 25,312,984; 60.9 s), guest
  **940/1262 MiB** (reserve 786), browser gz 2.96 MB, J5 454 / 7,612 ms,
  dist **25,312,984 B** (SHA `d1363081…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 923 tests).

## v2.673 — bytes map collect

- **`let t: String = s.bytes().map(|b| ...).collect()`** and
  `s.bytes().rev().map(..).collect()` now build strings:
  `chars_source_of` also accepts `bytes` sources, the map path binds the
  u8 parameter as a value slot and writes `b as char`/range maps with
  StoreByte. Regression `str_bytes_map_collect_rustc_parity` = **31**
  (n=0/3; conditional map, rev, uppercase via range, empty string, call
  receiver `(b+1)`; rustc-compiled and executed).
- **Numbers:** 910 tests, selfhost **9/9** (`whole` **25,185,147 B**, valid),
  fixpoint **c2 == c3 = 25,190,158 B** (c1 25,190,804; 61.7 s), guest
  **935/1257 MiB** (reserve 791), browser gz 2.96 MB, J5 454 / 7,348 ms,
  dist **25,190,804 B** (SHA `e33ee87e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 921 tests).

## v2.672 — bytes views and bytes iteration

- **`for b in s.bytes()`** and **`s.bytes().rev()`** iterate byte-wise
  (routed to the chars loops with LoadByte, ASCII values);
  **`let v: Vec<u8> = s.bytes().collect()`**, **`s.as_bytes().to_vec()`**
  and **`let b: &[u8] = s.as_bytes()`** yield byte views as Vec<u8> runs
  (ptr/len, cap=len; strings are immutable, so aliasing is safe);
  `v[i]`/`b[i]` return u8 values (as i32). Regression
  `str_bytes_views_rustc_parity` = **127** (n=0/3; collect view, to_vec,
  `&[u8]` index, for incl. rev, sum, empty string; rustc-compiled and
  executed).
- **Numbers:** 909 tests, selfhost **9/9** (`whole` **25,185,095 B**, valid),
  fixpoint **c2 == c3 = 25,190,106 B** (c1 25,190,752; 63.2 s), guest
  **935/1257 MiB** (reserve 791), browser gz 2.96 MB, J5 454 / 7,959 ms,
  dist **25,190,752 B** (SHA `24782b37…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 920 tests).

## v2.671 — chars map collect

- **`let t: String = s.chars().map(|c| ...).collect()`** and
  `s.chars().rev().map(..).collect()` now build mapped strings: the collect
  detector recognizes map chains over chars (like filter), the new helper
  `str_collect_map_build` binds the closure parameter as a value slot
  (char/i32), infers the map expression once and writes each result with
  StoreByte; the length stays unchanged. Additionally
  `char::to_ascii_uppercase`/`to_ascii_lowercase` (range-if a-z/A-Z,
  single-var and literal receivers). Regression
  `str_collect_map_chars_rustc_parity` = **127** (n=0/3; conditional map,
  rev+identity, to_ascii upper/lower, empty string, single char;
  rustc-compiled and executed).
- **Numbers:** 908 tests, selfhost **9/9** (`whole` **25,165,776 B**, valid),
  fixpoint **c2 == c3 = 25,170,787 B** (c1 25,171,433; 58.7 s), guest
  **935/1256 MiB** (reserve 792), browser gz 2.95 MB, J5 454 / 7,489 ms,
  dist **25,171,433 B** (SHA `cf56ac82…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 919 tests).

## v2.670 — chars filter collect

- **`let t: String = s.chars().filter(|c| *c != 'b').collect()`** and
  `s.chars().rev().filter(..).collect()` now build filtered strings: the
  collect detector recognizes filter chains over chars (optionally with
  `rev()` first; chars receivers also as call expressions via
  `chars_source_of`), and the new helper `str_collect_filter_build` binds
  the closure parameter as a value slot (byte), evaluates the predicate
  per char and writes matches with StoreByte (length = match count).
  Bugfix along the way: pre-assignments must not land in `pred_pre`
  (loop ordering), so `pre_setup` is captured separately.
- **Evidence:** `str_collect_filter_chars_rustc_parity` = **511** (n=0/3;
  filter !=/==, rev+filter, vowels, none/all matches, digit range, empty
  string, single char; rustc-compiled and executed).
- **Numbers:** 907 tests, selfhost **9/9** (`whole` **25,112,979 B**, valid),
  fixpoint **c2 == c3 = 25,117,994 B** (c1 25,118,636; 77.0 s), guest
  **933/1254 MiB** (reserve 794), browser gz 2.95 MB, J5 454 / 7,294 ms,
  dist **25,118,636 B** (SHA `51677ec6…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 918 tests).

## v2.669 — string collect from chars

- **`let t: String = s.chars().collect()`**, **`s.chars().rev().collect()`**,
  **`Vec<char>::iter().collect()`** and `into_iter().collect()` now build
  strings: `check_let_str_fill` detects the collect chains (chars identity
  via `str_slots`; rev/Vec sources via the new helper `str_collect_build`
  with alloc + StoreByte loop, reversed indexing from the end); byte/ASCII
  semantics like the rest of the string subset (non-ASCII is not UTF-8
  decoded). Regression `str_collect_from_chars_rustc_parity` = **1023**
  (n=0/3; identity, rev, Vec<char> iter/into_iter, empty strings, single
  char; rustc-compiled and executed).
- **Numbers:** 906 tests, selfhost **9/9** (`whole` **25,055,760 B**, valid),
  fixpoint **c2 == c3 = 25,060,775 B** (c1 25,061,417; 75.8 s), guest
  **931/1251 MiB** (reserve 797), browser gz 2.94 MB, J5 454 / 9,351 ms,
  dist **25,061,417 B** (SHA `5dc1a541…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 917 tests).

## v2.668 — splitn collect

- **`s.splitn(n, sep).collect()`** now yields `Vec<&str>` (internally
  Vec<String>): `split_collect_stmt` gained a `limit` slot (0 = unlimited);
  with a limit the loop exits empty for `n <= 0`, takes the rest without
  scanning once `vl == n-1` (take-rest branch) and breaks after `vl >= n`.
  Covered: `n=0` (empty), `n=1` (whole string), n between segments,
  `n > segments`, empty segments, trailing separator, missing separator and
  `&sep` receivers. Regression `strings_splitn_collect_rustc_parity` =
  **2047** (n=0/3; rustc-compiled and executed, `Vec<&str>`).
- **Numbers:** 905 tests, selfhost **9/9** (`whole` **25,015,942 B**, valid),
  fixpoint **c2 == c3 = 25,020,959 B** (c1 25,021,599; 75.8 s), guest
  **930/1250 MiB** (reserve 798), browser gz 2.94 MB, J5 454 / 8,614 ms,
  dist **25,021,599 B** (SHA `c49c3407…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 916 tests).

## v2.667 — Vec capacity/extend_from_slice/fill

- **`v.capacity()`** reads the cap slot (`with_capacity` exact,
  preserved across `clear`), **`v.extend_from_slice(&w)`** shares the
  existing extend/append grow path (var and struct-field Vecs,
  scalar/String) and **`v.fill(x)`** sets every element (scalar/bool/
  i64/f64/String on var and field Vecs). Regression
  `vec_capacity_extend_fill_rustc_parity` = **2047** (n=0/3;
  with_capacity equality, capacity>=len, extend on var and field,
  fill i32/f64/String on var and field, clear keeps capacity;
  rustc-compiled and executed).
- **Numbers:** 904 tests, selfhost **9/9** (`whole` **24,993,105 B**, valid),
  fixpoint **c2 == c3 = 24,998,122 B** (c1 24,998,762; 78.3 s), guest
  **929/1249 MiB** (reserve 799), browser gz 2.93 MB, J5 454 / 9,601 ms,
  dist **24,998,762 B** (SHA `9b8e7bda…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 915 tests).

## v2.666 — Duration foundations

- **`Duration::ZERO` and `Duration::is_zero()`** work now:
  `Duration::ZERO` parses to `Call{Duration::ZERO}` (instead of EnumLit)
  and the typechecker lowers it to `IntLit(I64, 0)`; `is_zero` is
  registered as a Duration method (`ns == 0`, Ty::Bool). The wave also
  pins the existing deterministic Duration surface with a rustc oracle:
  `from_secs/millis/micros/nanos(_f64)`, `as_secs/millis/micros/nanos/
  as_secs_f64`, `subsec_millis/micros`, `+ - * /`, comparisons,
  `min/max`, `checked_add`, `saturating_add` — regression
  `duration_zero_is_zero_rustc_parity` = **24575** (n=0/3).
- **Documented boundary:** Duration is erased to `i64` (ns); negative
  results (`checked_sub`, `saturating_sub`, `-`) follow i64 semantics
  instead of rustc's unsigned saturation; `Instant`/`SystemTime`
  (host clock) stay open.
- **Numbers:** 903 tests, selfhost **9/9** (`whole` **24,934,247 B**, valid),
  fixpoint **c2 == c3 = 24,939,272 B** (c1 24,939,904; 75.4 s), guest
  **927/1246 MiB** (reserve 802), browser gz 2.93 MB, J5 454 / 8,586 ms,
  dist **24,939,904 B** (SHA `5b481d8e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 914 tests).

## v2.665 — float magnitudes >= 9.2e18

- **`format!("{:.2}", 1.0e19)`** and friends work now: the old trap at
  >= 9.2e18 is gone and the digit path (`tb`) computes entirely in f64
  (`bn`/`bdv` as F64, `bdg = trunc(bn/bdv)`, `bn -= bdg*bdv`, stop when
  `bdv < 1.0`). For |x| >= 2^53 the fraction is exactly 0, so `{:.p}`
  appends `p` zeros. Exact below < 1e22 (f64 powers of ten and
  `d*5^k < 2^53`); `>= 1e22` traps as a documented boundary. `{:.0}`,
  `{:.2}`, `{:.6}` and `{:.16}` incl. negative values, 2^53, 9.3e18,
  1.2345678901234567e19, 1e20, 1e21, 9.5e21 and f32 promotion.
- **Evidence:** `float_format_big_magnitude_rustc_parity` = **959**
  (n=0/3; rustc-compiled and executed).
- **Fix:** the C backend emitted float literals >= 1e19 as too-large C
  integer literals (clang error in the differential test) — now
  exponent form `{v:e}` from 1e19 on, `c_und_wasm_gleiche_ausgaben` green
  again.
- **Numbers:** 902 tests, selfhost **9/9** (`whole` **24,932,497 B**, valid),
  fixpoint **c2 == c3 = 24,937,522 B** (c1 24,938,154; 66.7 s), guest
  **927/1246 MiB** (reserve 802), browser gz 2.93 MB, J5 454 / 9,375 ms,
  dist **24,938,154 B** (SHA `904253e7…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 913 tests).

## v2.664 — struct statics with Vec fields

- **`const`/`static NAME: Bag = Bag { .. }`** with `Vec` fields works now:
  the const parser accepts `Vec::new()` and `vec![..]` in struct field
  values (and string literals); `const_struct_vec_field` returns the element
  type and element IDs (VecNew → empty, VecLit → items, element type from
  literal or `field_vec`). Use sites: field **index** (`B.items[1]`, also
  dynamic, with trap on OOB), **len/is_empty**, **for/`iter()`** incl.
  `rev()` and adapters (synthetic temp Vec before the loop), **methods with
  Vec fields** (`B.total()`) and **String-Vec index as a let local**
  (`let t: String = N.names[1];`). Rustc-valid at statics is only
  `Vec::new()` (stable const heap allocation is missing): regression
  `struct_statics_vec_new_rustc_parity` = **127** (n=0/3; static/const with
  Vec::new, len/is_empty/methods, empty for loop); the `vec![..]` form is a
  documented **subset extension** (`struct_statics_vec_extension` = **2047**:
  index, len/is_empty, iter+rev, methods, String-Vec).
- **Numbers:** 901 tests, selfhost **9/9** (`whole` **24,932,679 B**, valid),
  fixpoint **c2 == c3 = 24,937,704 B** (c1 24,938,336; 65.9 s), guest
  **927/1246 MiB** (reserve 802), browser gz 2.92 MB, J5 454 / 8,187 ms,
  dist **24,938,336 B** (SHA `ca48a677…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 912 tests).

## v2.663 — methods on struct statics

- **`P.sum()`, `Q.scaled(2)` and `P.moved()`** (self by value) work on
  `const`/`static` structs now: a new MethodCall branch in
  `infer_methodcall` materializes the const struct as a temp struct
  (StructLit → `composite_values` → `InitGroup`), binds a synthetic struct
  local, calls the method and unbinds it; additionally `ArgKind::Custom`
  materializes static/const structs as struct arguments (`mag(Q)`,
  `mag(P)`) including type checking. Struct statics with Vec fields stay
  open.
- **Evidence:** `struct_static_methods_rustc_parity` = **7430584** (n=0/3;
  `&self` method, method with parameter, self-by-value, const+static
  receivers, static/const as argument, method chains;
  rustc-compiled and executed).
- **Numbers:** 899 tests, selfhost **9/9** (`whole` **24,789,858 B**, valid),
  fixpoint **c2 == c3 = 24,794,883 B** (c1 24,795,515; 65.4 s), guest
  **923/1242 MiB** (reserve 806), browser gz 2.92 MB, J5 454 / 7,154 ms,
  dist **24,795,515 B** (SHA `e9335b19…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 910 tests).

## v2.662 — struct statics

- **`const`/`static NAME: Pt = Pt { .. };`** work now: the parser accepts
  struct literals in the const primary (any field order, forward
  declarations included), a `ConstStruct` registry keeps field names/expr
  IDs and `resolve_consts` skips StructLit decls. Use sites: **field
  access** `P.x`/`B.c` folds to the constant field expression (i32/i64/bool,
  missing field → German message) and the **struct copy**
  `let q: Pt = P;` runs through a synthetic StructLit in the
  `composite_values` path (static with `derive(Clone, Copy)` and const
  sources). Struct statics with methods/Vec fields stay open.
- **Evidence:** `struct_statics_rustc_parity` = **255** (n=0/3; two struct
  types, static/const, reordered fields, i64/bool, copies of static and
  const; rustc-compiled and executed).
- **Numbers:** 898 tests, selfhost **9/9** (`whole` **24,767,375 B**, valid),
  fixpoint **c2 == c3 = 24,772,400 B** (c1 24,773,032; 58.6 s), guest
  **922/1239 MiB** (reserve 809), browser gz 2.91 MB, J5 454 / 7,965 ms,
  dist **24,773,032 B** (SHA `3738c647…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 909 tests).

## v2.661 — iterator adapters over array statics

- **`for x in TABLE.iter().rev()`**, **`.filter(|v| ...)`**, **`.enumerate()`**
  and **`.map(|v| ...)`** work now: `const_arr_iter_src` recurses through
  arbitrary chain receivers, `const_arr_iter_subst` replaces the array base
  recursively inside the iterator chain (var → temp Vec, `MethodCall{iter}`
  → `synth.iter()`) and the temp Vec materialized before the loop carries
  the adapters; without a match the previous direct form is used.
- **Evidence:** `static_array_iter_adapters_rustc_parity` = **1058534855**
  (n=0/3; `rev()` 10583, `filter(|v| **v > 4)` 23, `enumerate()` 48,
  `map(|v| v * 2)` 52, i64 `rev()`; rustc-compiled and executed).
- **Numbers:** 897 tests, selfhost **9/9** (`whole` **24,587,943 B**, valid),
  fixpoint **c2 == c3 = 24,592,968 B** (c1 24,593,600; 60.0 s), guest
  **921/1237 MiB** (reserve 811), browser gz 2.91 MB, J5 454 / 7,439 ms,
  dist **24,593,600 B** (SHA `b74838c7…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 908 tests).

## v2.660 — for/iter over array statics

- **`for x in TABLE`**, **`for x in TABLE.iter()`** and `into_iter()`
  iterate over `const`/`static` arrays now: the new helper
  `const_arr_iter_src` detects the source (also chain receivers),
  `check_for_iter` creates a fresh Vec local (`\u{1}ca...`) in front of the
  loop via `check_let_vec` (InitGroup + pushes, pending flushed
  immediately), runs the loop over that local and unbinds it afterwards;
  by-value (`x`) and reference (`*x`) forms work, as do i32/i64 and
  conditions in the body. `rev`/adapters over array statics stay open.
- **Evidence:** `static_array_for_iter_rustc_parity` = **345626070**
  (n=0/3; direct and iter form, `i64` const, filter condition in the body,
  sums; rustc-compiled and executed).
- **Numbers:** 896 tests, selfhost **9/9** (`whole` **24,574,658 B**, valid),
  fixpoint **c2 == c3 = 24,579,683 B** (c1 24,580,315; 63.9 s), guest
  **921/1235 MiB** (reserve 813), browser gz 2.91 MB, J5 454 / 7,773 ms,
  dist **24,580,315 B** (SHA `c917c365…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 907 tests).

## v2.659 — const/static arrays

- **`const`/`static NAME: [T; N] = [..];`** works now: the parser accepts
  array consts (scalar element type, length check), a `ConstArr` registry in
  `FnCx` keeps the items and `resolve_consts` skips array consts. Use sites:
  **indexing** (constant or dynamic) materializes the array value as a fresh
  temp Vec and loads with bounds check (OOB traps like rustc), **len/
  is_empty** fold to constants, and the **let copy**
  `let copy: [i32; 4] = TABLE;` runs through the VecLit path (value
  semantics); `for`/`iter()` over array statics and struct/String arrays
  stay open with a German message.
- **Evidence:** `static_array_consts_rustc_parity` = **12707 / 12710**
  (n=0/3; constant/dynamic index, len/is_empty, `i64` const, empty array,
  let copy; rustc-compiled and executed) plus
  `static_array_out_of_bounds_traps` (**TRAP**).
- **Numbers:** 895 tests, selfhost **9/9** (`whole` **24,553,865 B**, valid),
  fixpoint **c2 == c3 = 24,558,890 B** (c1 24,559,522; 63.8 s), guest
  **920/1235 MiB** (reserve 813), browser gz 2.91 MB, J5 454 / 7,227 ms,
  dist **24,559,522 B** (SHA `c36220ec…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 906 tests).

## v2.658 — {:.16} float precision

- **`format!("{:.16}", x)`** works now: `parse_float_pad_spec` accepts p=16
  for non-exponential specs (`{:.17}` and `{:.16e}` are still rejected with
  a German message), and for `prec > 9` the dispatcher routes |x| >= 1
  through the mid path (integer + fraction), so `1.5`, `2.25` and
  `1234567890123456.0` format exactly with 16 decimals; plain fractions
  < 0.9 run directly (the scaling guard `x*10^p < 2^53` remains a
  documented boundary for fractions >= 0.9).
- **Evidence:** `float_format_precision16_rustc_parity` = **1023** (n=0/3;
  10 checks: 1/3, 2/3, 0.1, 0.5, 0.9, 1.5, 2.25, mid magnitude, negative,
  f32 promotion; rustc-compiled and executed).
- **Numbers:** 893 tests, selfhost **9/9** (`whole` **24,360,866 B**, valid),
  fixpoint **c2 == c3 = 24,365,891 B** (c1 24,366,523; 57.4 s), guest
  **919/1232 MiB** (reserve 816), browser gz 2.91 MB, J5 454 / 7,245 ms,
  dist **24,366,523 B** (SHA `6eacf1a4…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 904 tests).

## v2.657 — literal receivers for parse

- **`"42".parse::<i32>()`** now works: the parser postfix loop accepts
  `.parse::<T>` after a literal (`dot_meth` condition extended for
  `parse`+`::`), and the new typecheck helper `parse_terminal_build`
  (extracted from the former `unwrap_or` inline path) handles `unwrap_or`,
  `unwrap`, `expect`, `is_ok` and `is_err` for literal and variable
  receivers (i32/f64; `unwrap`/`expect` on Err → `Unreachable` like rustc's
  panic); `?` runs through the map_err/direct-form rewrites from v2.656.
  Match-call on a literal parse stays a parser boundary.
- **Evidence:** `str_parse_literal_receiver_rustc_parity` = **-121053694**
  (n=0/3; unwrap_or Ok/Err, unwrap, expect, is_ok/is_err, f64, `?` with
  map_err on a literal; rustc-compiled and executed) plus the subset
  regression `str_parse_literal_receiver_subset` (**128**, direct `parse()?`
  form on a literal).
- **Numbers:** 892 tests, selfhost **9/9** (`whole` **24,360,797 B**, valid),
  fixpoint **c2 == c3 = 24,365,822 B** (c1 24,366,454; 64.9 s), guest
  **919/1232 MiB** (reserve 816), browser gz 2.91 MB, J5 454 / 7,501 ms,
  dist **24,366,454 B** (SHA `f81b40a0…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 903 tests).

## v2.656 — `?` on parse

- **`fn f(s: String) -> Result<i32, i32> { let v = s.parse::<i32>()?; Ok(v) }`**
  now works: the new helper `parse_question_call` detects `parse::<T>`
  (method-call and chain receivers) and rewrites the expression to
  `Call{__parse_res_*, [recv]}`; the rewrite is hooked into
  `infer_question`, `try_let_question`, `try_let_map_err` and
  `result_question_map_err`, so typed and untyped locals and the
  rustc-idiomatic form `s.parse::<T>().map_err(|_| 1)?` work; i32/f64
  (u32/u8/usize as i32 alias), Err payload i32 matches the subset Result fn.
  Literal receivers (`"42".parse::<i32>()`) remain a parser boundary.
- **Evidence:** `str_parse_question_rustc_parity` = **-165071942** (n=0/3,
  identical source with `.map_err(|_| 1)?`: typed/untyped/f64, Ok and Err
  cases, match form; rustc-compiled and executed) plus the subset regression
  `str_parse_question_subset` (**13990496**, direct `parse()?` form with
  Err→1).
- **Numbers:** 890 tests, selfhost **9/9** (`whole` **24,346,596 B**, valid),
  fixpoint **c2 == c3 = 24,351,621 B** (c1 24,352,253; 59.3 s), guest
  **919/1231 MiB** (reserve 817), browser gz 2.90 MB, J5 454 / 7,799 ms,
  dist **24,352,253 B** (SHA `ed9b3c9b…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 901 tests).

## v2.655 — str::parse as Result locals

- **`let r = s.parse::<i32>();`** (variable, field and chain receivers) now
  binds a real Result local: the new prepare helpers
  `__parse_res_i32`/`__parse_res_f64` (Result<scalar,i32>, early return)
  produce ok/err slots, `try_let_parse_result`/`parse_res_helper_name` map
  `parse::<T>` and reuse the existing `@res` machinery; this enables
  `is_ok()`/`is_err()`/`unwrap()`/`unwrap_or(..)`/`expect(..)` and statement
  `match r { Ok(v) => ..., Err(_) => ... }`, also annotated
  (`let r: Result<i32, i32> = s.parse::<i32>();`, subset mapping Err→i32).
  The earlier match-tail helper was switched to early return (result-fn
  tail rule). Open: `?` on parse chains and literal receivers
  (`"42".parse::<i32>()`, parser boundary).
- **Evidence:** `str_parse_result_rustc_parity` = **763834818** (n=0/3;
  Ok/Err cases (-42, 7, "x", empty), is_ok/is_err, unwrap/unwrap_or/expect,
  statement match, f64 "1.5"/"-2.25"; rustc-compiled and executed).
- **Numbers:** 888 tests, selfhost **9/9** (`whole` **24,332,430 B**, valid),
  fixpoint **c2 == c3 = 24,337,455 B** (c1 24,338,087; 74.7 s), guest
  **918/1231 MiB** (reserve 817), browser gz 2.90 MB, J5 454 / 9,291 ms,
  dist **24,338,087 B** (SHA `f4f1512f…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 899 tests).

## v2.654 — J2 boundaries documented

- **`compat/j2-std-report.json`** now carries a structured `boundaries`
  section for `proc-macros` and `build.rs` with reasons instead of counting
  them as open work: `unsupported` is empty,
  `counts.boundary_entries = 2`; the console line reads
  **"0 open, 2 documented boundaries"**. Rationale: both require
  rustc/cargo-side expansion, while the selfhost path is deliberately
  cargo-free and the T4 gate rejects them by design (only
  `--allow-unsupported` forces an attempt without a support promise).
- **Dashboard/FAQ/development/goal:** dashboard shows "0 unsupported,
  2 boundaries" plus the feature list; `docs/faq.md` (T4 answer),
  `docs/development.md` and the goal.md J2 row document the boundary.
- **Complier unchanged:** 887 tests, selfhost 9/9, fixpoint
  **c2 == c3 = 24,317,122 B** (76.8 s), dist **24,317,754 B**
  (SHA `8564e3da…`, unchanged), gate `--extended` **GATE OK**
  (J2 159 APIs, 0 open, 2 boundaries).

## v2.653 — flat_map with field/call closures

- **`v.iter().flat_map(|_x| bag.xs.clone())`** and
  **`v.iter().flat_map(|_x| mk())`** (closure calls a function returning Vec)
  now work for `sum`/`count`/`collect`: a `FieldMethodCall{clone}` maps to
  `FieldGet` and resolves via `vec_ref` (field Vec base); a Vec call is
  classified via `call_info_of` + `fn_ret_vec_elem_at` and materialized per
  source element with `CallStore` into a 3-slot temp (value and String
  Vecs), on which sum/count/collect run; collect executes an inner index
  loop over the result Vec (VecPush/VecPushStr). Unresolvable expressions
  stay rejected with a German message.
- **Evidence:** `iter_flat_map_field_call_closure_rustc_parity` =
  **-84098067** (n=0/3; field `Vec<i32>`/`Vec<String>` clones and `mk()`
  calls across sum/count/collect, including identical i32 overflow
  behaviour).
- **Numbers:** 887 tests, selfhost **9/9** (`whole` **24,312,097 B**, valid),
  fixpoint **c2 == c3 = 24,317,122 B** (c1 24,317,754; 76.1 s), guest
  **917/1230 MiB** (reserve 818), browser gz 2.90 MB, J5 454 / 9,000 ms,
  dist **24,317,754 B** (SHA `8564e3da…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 898 tests).

## v2.652 — flat_map with Vec-variable closures

- **`v.iter().flat_map(|_x| w.clone()).sum()/count()`** now works with
  non-literal closures when the body is a Vec reference: `vec_ref` resolves
  `.clone()` to the variable; `sum` runs an inner index loop over the result
  Vec per source element, `count` adds the length slot; `Vec<String>` is
  supported for `count`. Named elements and complex call closures stay
  rejected with a German message.
- **Evidence:** `iter_flat_map_vec_closure_rustc_parity` = **9060081**
  (n=0/3; `w.clone()` closure (10,20) over 3 source elements: sum 90 /
  count 6, empty source 0/0, `Vec<String>` count 6, single-element Vec
  sum 21; rustc-compiled and executed).
- **Numbers:** 886 tests, selfhost **9/9** (`whole` **24,286,757 B**, valid),
  fixpoint **c2 == c3 = 24,291,782 B** (c1 24,292,414; 76.7 s), guest
  **916/1229 MiB** (reserve 819), browser gz 2.90 MB, J5 454 / 9,762 ms,
  dist **24,292,414 B** (SHA `a577b23c…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 897 tests).

## v2.651 — flat_map(...).collect()

- **`let w: Vec<T> = v.iter().flat_map(|x| vec![...]).collect()`** now works
  for `Vec<scalar/String>` sources: the new helper `lower_flat_map_collect`
  (analogous to `lower_map_collect`) binds the closure parameter as a single
  slot or `CompositeId::Str` multi, infers the `vec![...]` items once and
  pushes them into the destination Vec per iteration via `VecPush`/
  `VecPushStr`; the destination element type must match (including
  `Vec<String>`); an empty source yields an empty destination. Side finding:
  the existing `#[allow(unused_assignments)]` before `lower_map_collect` was
  displaced by the helper insertion (warning) — restored.
- **Evidence:** `iter_flat_map_collect_rustc_parity` = **615825700** (n=0/3;
  i32 and String collects with content/order checks, field receiver, empty
  source; rustc-compiled and executed).
- **Numbers:** 885 tests, selfhost **9/9** (`whole` **24,279,621 B**, valid),
  fixpoint **c2 == c3 = 24,284,646 B** (c1 24,285,278; 85.4 s), guest
  **916/1228 MiB** (reserve 820), browser gz 2.89 MB, J5 454 / 10,834 ms,
  dist **24,285,278 B** (SHA `6862e1f6…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 896 tests).

## v2.650 — flat_map-lite (sum/count with vec! closure)

- **`v.iter().flat_map(|x| vec![...]).sum()`** and **`.count()`** now work
  for `Vec<scalar/String>` sources: the new helper
  `infer_iter_flat_map_term` binds the closure parameter as a single slot or
  `CompositeId::Str` multi, infers the `vec![...]` items once and evaluates
  them per iteration (count forces the evaluation via a temp assignment,
  preserving side effects); `sum` accumulates numerically, `count` counts
  i32, an empty source yields 0. Non-literal closures and `collect` stay
  rejected with a German message. Side finding: `Vec<(TExpr, TExpr)>` is a
  subset violation (selfhost wall) — switched to parallel Vecs.
- **Evidence:** `iter_flat_map_sum_count_rustc_parity` = **66065720** (n=0/3;
  flat_map sum/count over i32, String source with `s.len()`/`s.clone()`
  items, field receiver, empty Vecs; rustc-compiled and executed).
- **Numbers:** 884 tests, selfhost **9/9** (`whole` **24,228,238 B**, valid),
  fixpoint **c2 == c3 = 24,233,263 B** (c1 24,233,895; 74.1 s), guest
  **914/1226 MiB** (reserve 822), browser gz 2.88 MB, J5 454 / 9,612 ms,
  dist **24,233,895 B** (SHA `083cb6af…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 895 tests).

## v2.649 — fold over Vec<String>

- **`v.iter().fold(init, |acc, s| ...)`** now works for `Vec<String>`: the
  new helper `infer_iter_fold_str` loads the element as a `(ptr, len)` pair
  (`LoadAt` stride 12), binds the closure parameter as a `CompositeId::Str`
  multi and accumulates a scalar (i32/bool/...); init and body pendings stay
  separate, an empty Vec yields `init`. `map(..).fold(..)` on String is
  rejected with a clear German message (map on String stays a boundary).
- **Evidence:** `iter_fold_string_rustc_parity` = **7124317** (n=0/3; length
  sum, start value 100, `if` expression in the body via `s.as_str()`
  comparison, bool accumulator with `&&`, empty Vec, field receiver,
  i32-fold regression; rustc-compiled and executed).
- **Numbers:** 883 tests, selfhost **9/9** (`whole` **24,174,784 B**, valid),
  fixpoint **c2 == c3 = 24,179,809 B** (c1 24,180,441; 75.9 s), guest
  **913/1224 MiB** (reserve 824), browser gz 2.88 MB, J5 454 / 9,623 ms,
  dist **24,180,441 B** (SHA `06121075…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 894 tests).

## v2.648 — min_by()/max_by() for Vec<String> + rustc tie semantics

- **`if let Some(m) = v.iter().min_by()/max_by()`** now also works for
  `Vec<String>`: comparator params bind as `CompositeId::Str` multis at the
  best/cur pairs, and the new chain `cmp` (MethodCall receivers like
  `x.len().cmp(&y.len())`) evaluates live on the slots (the first approach
  materialized the receiver once at setup — caught by the oracle and fixed).
- **Tie semantics aligned with rustc (also for max/max_by_key):**
  `max`/`max_by`/`max_by_key` return the **last** maximal element on ties
  (`Ge` for the numeric compare, `cmp != 1` for the comparator), `min`/
  `min_by` the first minimal (rustc doc parity; oracle `tie2`: rustc 210 vs.
  previously 200).
- **Evidence:** `iter_minmax_by_string_rustc_parity` = **1944259970**
  (n=0/3; length comparator, tie cases, filter, field receiver, empty Vec,
  i32 regression).
- **Numbers:** 882 tests, selfhost **9/9** (`whole` **24,142,819 B**, valid),
  fixpoint **c2 == c3 = 24,147,844 B** (c1 24,148,476; 61.3 s), guest
  **912/1223 MiB** (reserve 825), browser gz 2.88 MB, J5 454 / 9,384 ms,
  dist **24,148,476 B** (SHA `4aba8b47…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 893 tests).

## v2.647 — min()/max() for Vec<String>

- **`if let Some(m) = v.iter().min()/max()`** now also works for
  `Vec<String>`: `iflet_minmax_vec` keeps best/current as two-slot pairs
  (ptr/len), loads strings via `LoadAt` stride 12 off 0/4 and compares
  lexicographically through the `str_cmp` builtin (`< 0` for min, `> 0` for
  max); the binding `m` is a `CompositeId::Str` multi (comparison/`len`/
  `as_str` in the then block). `filter(..).min()/max()` is supported for
  String elements (closure param as Str multi at the cur slots);
  `map`/`min_by_key`/`min_by` on String stay rejected with a clear German
  message.
- **Evidence:** `iter_minmax_string_rustc_parity` = **1006150702** (n=0/3;
  lexicographic min/max, filter `len > 4`, empty Vec → else, field receiver,
  i32 regression unchanged; rustc-compiled and executed).
- **Numbers:** 881 tests, selfhost **9/9** (`whole` **24,129,098 B**, valid),
  fixpoint **c2 == c3 = 24,134,123 B** (c1 24,134,755; 66.7 s), guest
  **911/1222 MiB** (reserve 826), browser gz 2.88 MB, J5 454 / 7,696 ms,
  dist **24,134,755 B** (SHA `42377068…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 892 tests).

## v2.646 — split_at tuple variables

- **`let t = v.split_at(i); let (a, b) = t;`** now works: new
  `CompositeId::VecPair(Ty)` occupies 6 contiguous slots (two Vec halves);
  `try_let_split_at_pair`/`lower_split_at_pair` reuse the shared
  `split_at_build` core (index guard+panic, alloc+MemCopy) and bind `t` as the
  pair; destructuring with a `Var` init aliases `a` to the base and `b` to
  base+3 (`CompositeId::Vec(et)`), so indexing/`len`/iteration work;
  destructuring `t` multiple times, field receivers and `_` names are allowed
  (value semantics like rustc slices). New CompositeId arms in
  ordering/equality/assignment/field access/call args/methods return German
  messages. Side finding: the guest compiler rejects enum assignments from
  `clone()` calls — the helper was restructured with early returns/typed lets
  and selfhost is green again.
- **Evidence:** `vec_split_at_pair_rustc_parity` = **4236905** (n=0/3;
  multiple destructuring, `Vec<String>` with content checks, field receiver,
  i64, original unchanged) and `vec_split_at_pair_out_of_bounds_traps`
  (**TRAP** like rustc's panic).
- **Numbers:** 880 tests, selfhost **9/9** (`whole` **24,118,293 B**, valid),
  fixpoint **c2 == c3 = 24,123,322 B** (c1 24,123,950; 60.4 s), guest
  **911/1222 MiB** (reserve 826), browser gz 2.88 MB, J5 454 / 7,693 ms,
  dist **24,123,950 B** (SHA `9a4998ab…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 891 tests).

## v2.645 — match-split_at guards

- **`match v.split_at(i) { (a, b) if guard => ..., _ => ... }`** now works:
  the guard is inferred after the tuple binds (must be bool, German message)
  and evaluated **after** the unconditional split — the OOB panic stays
  independent of the guard; a failing guard runs the `_` fallback. A guard
  without a `_` arm is rejected with a German message (rustc
  exhaustiveness), as are guards on the `_` arm; value and Unit arms are
  type-checked like the split_first/last guards (Unit If as a statement).
  In `infer_matchcall_split_at` the guard path replaces the previous
  unconditional path for guarded arms; unguarded behaviour is unchanged.
- **Evidence:** `match_split_at_guard_rustc_parity` = **572563058** (n=0/3;
  guard true/false, value form, `x.len()`/`y.len()` guards, `split_at(0)`
  fallback, String comparison in the guard, field receiver, i64).
- **Numbers:** 878 tests, selfhost **9/9** (`whole` **24,073,047 B**, valid),
  fixpoint **c2 == c3 = 24,078,076 B** (c1 24,078,704; 59.5 s), guest
  **910/1220 MiB** (reserve 828), browser gz 2.87 MB, J5 454 / 7,637 ms,
  dist **24,078,704 B** (SHA `256a3674…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 889 tests).

## v2.644 — match split_at as a value expression

- **`match v.split_at(i) { (a, b) => ... }`** now works as a statement and
  as a value (let-init/tail), also on struct-field receivers and with `_`
  binds. Parser: `parse_match_call_pat` accepts the tuple pattern `(a, b)`
  (encoded as a tuple-literal pattern, no new AST variant). Typecheck: new
  helper `infer_matchcall_split_at` in the `infer_matchcall` dispatch; the
  core lowering was extracted from `split_at_lettuple` into `split_at_build`
  (index guard trapping like rustc's panic, two new Vecs via alloc+MemCopy,
  `elem_bytes` stride) and is shared by both forms. Guards/`_` arms/multiple
  arms are rejected with a German message.
- **Evidence:** `match_split_at_rustc_parity` = **1303526612** (n=0/3;
  positions 2/3/0/5 incl. the boundary, `Vec<String>` with content checks,
  field receiver, i64, value and block arms).
- **Numbers:** 877 tests, selfhost **9/9** (`whole` **24,052,926 B**, valid),
  fixpoint **c2 == c3 = 24,057,955 B** (c1 24,058,583; 62.4 s), guest
  **909/1220 MiB** (reserve 828), browser gz 2.87 MB, J5 454 / 7,812 ms,
  dist **24,058,583 B** (SHA `7c5d08fe…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 888 tests).

## v2.643 — split-match guards

- **`match v.split_first() { Some((a, b)) if guard => ..., None/_ => ... }`**
  (and `split_last()`) now supports guards: the guard is inferred after the
  tuple binds (must be bool, German message) and evaluated only in the
  non-empty branch; a failing guard falls through to the `None`/`_` arm.
  Construction: outer If (`len > 0`) with binds plus inner guard If in the
  then block; for Unit matches the inner If is emitted as a statement (`Void`)
  because `then_has=false` would not evaluate the value; the fallback block is
  cloned for both paths. Guards on `None`/wildcard arms are rejected with a
  German message.
- **Evidence:** `match_split_guard_rustc_parity` = **608063179** (n=0/3; guard
  true/false, split_first+split_last, empty Vec → wildcard, String comparison
  in the guard, `rest.len() > 1 && *x < 100`, i64, field receiver, value arm).
- **Numbers:** 876 tests, selfhost **9/9** (`whole` **24,000,887 B**, valid),
  fixpoint **c2 == c3 = 24,005,916 B** (c1 24,006,544; 62.5 s), guest
  **908/1218 MiB** (reserve 830), browser gz 2.87 MB, J5 454 / 8,344 ms,
  dist **24,006,544 B** (SHA `e64d97a0…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 887 tests).

## v2.642 — match split_first/split_last

- **`match v.split_first() { Some((a, b)) => ..., None/_ => ... }`** and the
  `split_last()` variant now work: new typecheck helper
  `infer_matchcall_split_edge` (in the `infer_matchcall` dispatch before the
  Option paths) builds a `TExpr::If` from the same pieces as
  `iflet_split_edge` — length guard, bindings (scalar/String, field receivers,
  `_` binds in the tuple and as wildcard arm), rest Vec via alloc+MemCopy.
  Value and statement arms are supported, Unit-valued block tails are
  normalized to "no value", mismatched arm types/non-terminal arms are
  rejected with a German message; `match` guards stay open. **Side finding
  (pre-existing limit):** `if let E::V(x) = &v[0]` is misrouted as an
  expression by the parser — workaround: bind the element to a `let` first
  (applied in the new code).
- **Evidence:** `match_split_edge_rustc_parity` = **-314136251** (n=0/3; value
  and block arms, split_first+split_last, empty Vec → None, String Vec with
  content checks, field receiver, `_` binds).
- **Numbers:** 875 tests, selfhost **9/9** (`whole` **23,993,634 B**, valid),
  fixpoint **c2 == c3 = 23,998,663 B** (c1 23,999,291; 62.1 s), guest
  **907/1217 MiB** (reserve 831), browser gz 2.86 MB, J5 454 / 7,247 ms,
  dist **23,999,291 B** (SHA `7729c811…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 886 tests).

## v2.641 — Vec::split_last

- **`if let Some((last, rest)) = v.split_last();`** (also struct-field
  receivers `b.xs.split_last()`) for `Vec<scalar/String>`: the last value is
  loaded at index `len-1` (String: ptr/len via `LoadAt` stride 12), the rest
  is a **new Vec** of the first `len-1` elements (`alloc((len-1) * stride)` +
  `MemCopy` from `ptr`); an empty Vec takes the `else` branch (no trap), `_`
  names are not bound, the original Vec stays unchanged. The v2.640 helper was
  generalized to `iflet_split_edge(s, ret, out, from_end)`: load index 0 vs.
  `len-1`, copy from `ptr+stride` vs. `ptr`; `split_first` uses the same path
  and stays regression-green. Open: `match v.split_first()` /
  `match v.split_last()` (tuple patterns on a method scrutinee).
- **Evidence:** `vec_split_last_rustc_parity` = **660860** (n=0/3;
  i32/i64/String, field receiver, empty Vec → else, single element → empty
  rest, `_` variants, iteration).
- **Numbers:** 874 tests, selfhost **9/9** (`whole` **23,930,077 B**, valid),
  fixpoint **c2 == c3 = 23,935,106 B** (c1 23,935,734; 61.0 s), guest
  **905/1214 MiB** (reserve 834), browser gz 2.86 MB, J5 454 / 7,673 ms,
  dist **23,935,734 B** (SHA `8c168bb8…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 885 tests).

## v2.640 — Vec::split_first

- **`if let Some((first, rest)) = v.split_first();`** (also struct-field
  receivers `b.xs.split_first()`) for `Vec<scalar/String>`: the first value is
  loaded (String: ptr/len via `LoadAt` stride 12), the rest is a **new Vec**
  via `alloc((len-1) * stride)` + `MemCopy` from index 1 (ptr/len/cap = copy,
  `elem_bytes` stride); an empty Vec takes the `else` branch (no trap —
  `None` semantics like rustc), `_` names are not bound, the original Vec
  stays unchanged (value semantics). New helper `iflet_split_first` hooked
  into the if-let dispatch before the Result paths; named elements are
  rejected with a German message. Open: `match v.split_first()` (tuple
  pattern on a method scrutinee) and `split_last`.
- **Evidence:** `vec_split_first_rustc_parity` = **1496497230** (n=0/3;
  i32/i64/String, field receiver, empty Vec → else, single element → empty
  rest, `_` variants, iteration over the rest).
- **Numbers:** 873 tests, selfhost **9/9** (`whole` **23,923,896 B**, valid),
  fixpoint **c2 == c3 = 23,928,925 B** (c1 23,929,553; 60.6 s), guest
  **905/1214 MiB** (reserve 834), browser gz 2.85 MB, J5 454 / 7,773 ms,
  dist **23,929,553 B** (SHA `d421157f…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 884 tests).

## v2.639 — Vec::split_at

- **`let (a, b) = v.split_at(i);`** (also struct-field receivers
  `w.f.split_at(i)`) yields two **new Vec values** (value semantics like the
  other slices): the index is evaluated once into an i32 temp, a guard
  `0 <= i <= len` traps otherwise (rustc panic parity); both halves are
  copied via `alloc(i * stride)` / `alloc((len-i) * stride)` and two
  `MemCopy`s (stride via `elem_bytes`, String elements 12 bytes); bindings
  are `CompositeId::Vec(elem)` with ptr/len/cap = copied buffer/length/length;
  `_` names are not bound. New helper `split_at_lettuple` hooked into the
  let-tuple dispatch before `join!`; named elements are rejected with a German
  message. Open: `split_at` as a value expression outside let-tuple and
  `split_first`.
- **Evidence:** `vec_split_at_rustc_parity` =
  **1122682487 / 1122684287 / 1122686987** (positions 2/0/dynamic, String
  split "aa"|"bb","cc" with content checks; rustc-compiled and executed) and
  `vec_split_at_out_of_bounds_traps` (**TRAP** like rustc's panic, exit 134).
- **Numbers:** 872 tests, selfhost **9/9** (`whole` **23,882,248 B**, valid),
  fixpoint **c2 == c3 = 23,887,277 B** (c1 23,887,905; 60.1 s), guest
  **903/1212 MiB** (reserve 836), browser gz 2.85 MB, J5 454 / 7,782 ms,
  dist **23,887,905 B** (SHA `85a4ce5b…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 883 tests).

## v2.638 — filter().map().step_by() for sum/count/collect

- **Semantics:** filter, map, then step over the matches. The
  `infer_iter_filter_map_sum` / `lower_filter_map_collect` helpers gained a
  match counter (`mi % k == 0` decides inclusion, `mi += 1` in the filter
  branch) and `infer_iter_filter_map_sum` also gained **rev** support (start
  len−1, decrement, `>= 0` — with step, rev changes the selection:
  `rev().filter().map().step_by(2)` sums 50+30=80 instead of 20+40=60).
  `count` already worked through `count_step_by` (map peel + filter inner).
  The collect dispatch recognizes the combination (`hasf && hasm`) and passes
  the step slot; existing paths pass 0. **This closes the step_by adapter
  matrix** (for/count/sum/collect, filter/map in both orders, rev, enumerate).
- **Evidence:** `filter_map_step_by_rustc_parity` =
  **853604860 / 852804860 / 852904860 / 852404860** (rustc-compiled and
  executed; sum/count/collect, k=1/2/3/9, rev selecting `[50,30]`,
  `Vec<String>` map-clone, i64).
- **Numbers:** 870 tests, selfhost **9/9** (`whole` **23,839,892 B**, valid),
  fixpoint **c2 == c3 = 23,844,921 B** (c1 23,845,549; 67.1 s), guest
  **901/1210 MiB** (reserve 838), browser gz 2.84 MB, J5 454 / 7,545 ms,
  dist **23,845,549 B** (SHA `eae1aaf6…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 881 tests).

## v2.637 — filter().map().count() and rev().filter().map()

- **`filter(f).map(g).count()`:** counts the matches without running the map
  closure (rustc does not call it in `count()`); the count dispatch recognizes
  `map` over `filter` and reuses the filter count on the filter source.
- **`rev().filter().map()`:** now works for `sum`/`count` (order-independent)
  and **`collect`** (reversed order): `filter_map_chain_parts` gained a rev
  out-param (peels `rev` under the filter), `lower_filter_map_collect` a rev
  parameter (start len−1, decrement, condition `>= 0`; forward behaviour
  unchanged, the String filter-map path passes `false`).
- **Evidence:** regression `filter_map_count_and_rev_rustc_parity` =
  **391805050** (rustc-compiled and executed; forward sum 140, count 4, rev
  sum 140, rev collect with first element **50** = reversed order,
  `Vec<String>` map-clone, i64 sum 100). Still open: `filter`+`map`+`step_by`.
- **Numbers:** 869 tests, selfhost **9/9** (`whole` **23,825,324 B**, valid),
  fixpoint **c2 == c3 = 23,830,353 B** (c1 23,830,981; 55.7 s), guest
  **901/1209 MiB** (reserve 839), browser gz 2.84 MB, J5 454 / 7,055 ms,
  dist **23,830,981 B** (SHA `4a0984da…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 880 tests).

## v2.636 — step_by().filter() for sum/count/collect

- **Semantics:** the opposite direction of v2.635 — step first, then filter on
  the stepped elements. The three filter helpers gained an **`elem_step`**
  parameter (0 = literal 1) that sets the loop index increment to `k`:
  `infer_iter_filter_sum` (sums matches of stepped elements),
  `infer_iter_filter_count` (count of matches, **no** ceil unlike v2.635) and
  `lower_filter_collect` (collects matches in step order). Dispatches:
  `infer_iter_step_sum` recognizes `filter(...)` over `step_by(...)`
  (including an inner `rev`), the count filter branch recognizes the step
  inner, and `lower_iter_collect_step` has a third shape
  `filter(...).step_by(...).copied()/cloned().collect()`. Existing callers
  pass `elem_step = 0`; v2.635 keeps using the match counter (`mi % k`).
- **Evidence:** `step_by_filter_sum_count_collect_rustc_parity` =
  **218942453 / 218882453 / 218842453 / 218802453** (rustc-compiled and
  executed; sum/count/collect, `rev().step_by(2).filter()` selecting `[5,3]`,
  k=1/2/3/9, empty, `Vec<String>` via `.cloned()`, i64). Still open:
  `filter`+`map`+`sum`.
- **Numbers:** 868 tests, selfhost **9/9** (`whole` **23,816,083 B**, valid),
  fixpoint **c2 == c3 = 23,821,112 B** (c1 23,821,740; 66.8 s), guest
  **900/1208 MiB** (reserve 840), browser gz 2.84 MB, J5 454 / 7,192 ms,
  dist **23,821,740 B** (SHA `5364a74e…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 879 tests).

## v2.635 — filter().step_by() for sum/count/collect

- **Semantics:** filtering first and stepping over the **matches** (rustc):
  a match counter `mi` is incremented per passing element and the element is
  taken only when `mi % k == 0`. `infer_iter_filter_sum` gained step and
  **rev** parameters (with step_by, rev changes the selection:
  `rev().filter().step_by(2)` sums 5+3=8, not 2+4=6 — rustc-verified),
  `lower_filter_collect` gained a step slot, and `count_step_by` recognizes a
  filter inner (incl. rev) and returns **`ceil(matches / k)`** through
  `infer_iter_filter_count`. `lower_iter_collect_step` covers
  `filter(...).step_by(k).copied()/cloned().collect()` (scalar/String/Named
  through the existing filter-collect machinery). The opposite direction
  `step_by(k).filter(f)` remains open.
- **Evidence:** `filter_step_by_sum_count_rustc_parity` =
  **6814260 / 6806260 / 6807260 / 6802260** (sum plain/rev/k=1/2/3/9/empty,
  count 2/1/0, i64) and `filter_step_by_collect_rustc_parity` = **4453204**
  (collect plain/rev order `[5,3]`, k>matches, empty, `Vec<String>` via
  `.cloned()`); both rustc-compiled and executed.
- **Numbers:** 867 tests, selfhost **9/9** (`whole` **23,787,847 B**, valid),
  fixpoint **c2 == c3 = 23,792,876 B** (c1 23,793,504; 70.0 s), guest
  **899/1207 MiB** (reserve 841), browser gz 2.83 MB, J5 454 / 8,812 ms,
  dist **23,793,504 B** (SHA `603da8ca…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 878 tests).

## v2.634 — step_by().sum() and step_by().collect()

- **`step_by(k).sum()`:** `infer_iter_sum` gained a step slot (0 = literal
  1) so the loop increments by the step variable; the new helper
  `infer_iter_step_sum` recognizes both chain orders
  (`step_by(...).map(f).sum()` and `map(f).step_by(...).sum()`), peels an
  optional `rev` (start len−1, decrement k) and evaluates k once into a
  temp (trap on k<=0). Works for i32/i64/f64, k edges (1, >len), empty vecs.
- **`step_by(k).collect()`:** `lower_map_collect` gained `has_map`/`step_slot`
  (without a map the element is pushed directly via `VecPush`/`VecPushStr`;
  with a map as before); the new helper `lower_iter_collect_step` covers
  plain `iter().copied()/cloned().collect()`, `step_by(k).copied().collect()`,
  `step_by(k).map(f).collect()` and `map(f).step_by(k).collect()` for
  `Vec<i32>`/`Vec<String>`, including empty vecs, k>len and the k=0 trap;
  `copied()`/`cloned()` are peeled as identity.
- **Evidence:** `step_by_sum_adapter_rustc_parity` =
  **1669978567 / 1669978507 / 1669978467 / 1669978477** and
  `step_by_collect_adapter_rustc_parity` =
  **1472933266 / 1472933206 / 1472933166 / 1472933126** (both rustc-verified),
  `step_by_zero_collect_traps` (**TRAP** like rustc's panic).
- **Numbers:** 865 tests, selfhost **9/9** (`whole` **23,755,646 B**, valid),
  fixpoint **c2 == c3 = 23,760,675 B** (c1 23,761,303; 55.5 s), guest
  **897/1205 MiB** (reserve 843), browser gz 2.82 MB, J5 454 / 8,737 ms,
  dist **23,761,303 B** (SHA `e62fea87…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 876 tests).

## v2.633 — step_by adapter and chars().rev()

- **`step_by`:** `for x in v.iter().step_by(k)` evaluates `k` once into an i32
  temp, traps on `k <= 0` (rustc panics with `assertion failed: step != 0`),
  and increments by the step variable; `continue` in nested branches scales by
  `k` through the new `step_slot` parameter of
  `rewrite_for_tstmt`/`rewrite_for_texpr`. Supported: `k=1`, `k>len`, empty
  vecs, `rev().step_by(k)` (start len−1, decrement k),
  `step_by(k).enumerate()` and `v.iter().step_by(k).count()` =
  **`(len + k - 1) / k`** (helper `count_step_by`, peels map/rev). Clear
  rejections: `take/skip` + `step_by`, and `enumerate` before `step_by`
  (rustc labels would be original positions).
- **`chars().rev()`:** `for c in s.chars().rev()` iterates backwards from
  `len−1` (byte semantics like the rest of the chars subset; variable, struct
  field and call receivers; supports `continue`/`break`).
- **Evidence:** `step_by_iterator_adapters_rustc_parity` =
  **3166050 / 3160050 / 3156050 / 3152050** (rustc-verified: for with
  k=1/2/3/9, rev, enumerate, count 2/7/1, continue), `step_by_zero_traps`
  (**TRAP** like rustc's assertion), `chars_rev_loop_rustc_parity` =
  **24111173** (empty string, field receiver, continue); additionally
  `Vec<String>` step_by **104** manually rustc-exact.
- **Numbers:** 862 tests, selfhost **9/9** (`whole` **23,684,328 B**, valid),
  fixpoint **c2 == c3 = 23,689,357 B** (c1 23,689,985; 50.6 s), guest
  **895/1202 MiB** (reserve 846), browser gz 2.82 MB, J5 454 / 7,277 ms,
  dist **23,689,985 B** (SHA `83efdc07…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 873 tests).

## v2.632 — Vec::binary_search and String::chars().nth

- **`Vec::binary_search(&k)`:** i32/i64/String through the existing
  prepare-injected monomorphic helpers (`__wasmrust_bsearch_*`); returns the
  rustc indices (`Ok(i)` hit, `Err(i)` insertion point) and works in `match`,
  `if let Ok/Err`, `== Ok/Err` and `is_err`.
- **`String::chars().nth(n)`:** the parser folds `x.chars().nth(k)` (String
  variable or struct field receiver `w.s.chars()`) onto
  `__wrs_chars_nth(x, k)`; `prepare` injects
  `fn __wrs_chars_nth(s: &str, n: i32) -> Option<i32>` (byte semantics like
  the rest of the chars() subset; `n < 0` or `n >= len` = `None`) only when
  the source contains `.nth(` (`src_has_nth`/`nth_helpers`, analogous to
  bsearch). Works with `unwrap_or('x')`/`unwrap`, `if let Some(c)`,
  `is_some`/`is_none`, `match` on the result and `Option<char>`/`Option<i32>`
  annotations.
- **Evidence:** regression `chars_nth_and_binary_search_combo_rustc_parity` =
  **1121948 / 1121968 / 1121008 / 1121008** (rustc-compiled and executed;
  `as usize` casts, `(0 - 1) as usize`, empty/OOB/negative index, field
  receiver, match/if-let/is_none/is_some/unwrap_or); manually rustc-exact:
  `&str` parameter case **2312 / 2332 / 212**, combo **12002010 / 12202010 /
  2010**.
- **Numbers:** 859 tests, selfhost **9/9** (`whole` **23,610,892 B**, valid),
  fixpoint **c2 == c3 = 23,615,921 B** (c1 23,616,549; 73.2 s), guest
  **892/1199 MiB** (reserve 849), browser gz 2.82 MB, J5 454 / 7,336 ms,
  dist **23,616,549 B** (SHA `c469c90a…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 870 tests).

## v2.631 — Option::map_or / String::matches(pat).count

- **`Option::map_or(default, f)`:** the default is evaluated **eagerly** (as in
  rustc; materialized into a temp before the if) and `f` runs only for `Some`.
  **`map_or_else(default_fn, f)`:** both closures are lazy in their branch;
  closure pendings (e.g. call arguments) are isolated per branch via pending
  truncation, so side effects only run in the matching branch. Scalar option
  payloads/result types as with the other option terminals.
- **`String::matches(pat).count()`:** counts non-overlapping matches
  (`split_count - 1` for non-empty patterns; the empty pattern yields
  char count + 1, empty haystack 1); dispatched in both the method-call and
  chain count paths.
- **Evidence:** regression
  `option_map_or_and_string_matches_count_rustc_parity` =
  **10640411 / 100740412 / 100740413** (rustc-verified; checks the eager
  `bump()` default with G=1 even for `Some`, lazy branches and four
  matches/empty-pattern cases).
- **Numbers:** 858 tests, selfhost **9/9** (`whole` **23,607,004 B**, valid),
  fixpoint **c2 == c3 = 23,612,033 B** (c1 23,612,661; 72.1 s), guest
  **892/1198 MiB** (reserve 850), browser gz 2.81 MB, J5 454 / 9,813 ms,
  dist **23,612,661 B** (SHA `4bbdaea0…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 869 tests).

## v2.630 — Trait-object vtables for heterogeneous layouts

- **Pointer/thunk ABI:** trait objects whose impls have different slot counts
  (prefix-compatible layouts, including i64/f64 and String prefixes) dispatch
  through vtable entries that point to synthetic thunks
  `__dyn_t_<Impl>_<method>(data_ptr, args...) -> ret`. The dispatch copies the
  marker payload (widest layout) into a heap buffer and calls the thunk via
  `call_indirect`; the thunk loads the concrete impl's self slots from the
  buffer (`LoadAt` with slot byte offsets), invokes the concrete method and
  returns its result. Thunks are synthesized after all functions (including
  generic instances) and appended to `Program.funcs`.
- **Emitter name resolution:** vtable data (`InitVt`) now carries function
  names (`Impl::method` or thunk names, separated by `\u{1}`); `LitPool`/
  `StreamOut` resolve them to final wasm indices while building the data
  section (all metas are registered before encoding, so no post-pass is
  needed). Equal-layout impls keep the direct call_indirect path; the if
  dispatch remains only for `&mut` methods, non-scalar arguments and
  multi-slot returns.
- **Evidence:** `dyn_vtable_thunk_heterogeneous_prefix_rustc_parity` =
  **1503 / 409 / 709** (i64/f64 and String prefixes, rustc-verified);
  two-method vtable (slot 1) manually rustc-exact **515 / -96 / 207**;
  heterogeneous fallback now uses the thunk path **5 / -18 / 12**;
  equal-layout **6500525 / -4300401 / 2600208**. J2 report: **159 APIs,
  2 open** (proc-macros, build.rs; trait-object vtables implemented for all
  dyn coercions accepted by the frontend; incompatible layouts at the same
  slot position remain a C3 coercion boundary).
- **Numbers:** 857 tests, selfhost **9/9** (`whole` **23,533,592 B**, valid),
  fixpoint **c2 == c3 = 23,538,621 B** (c1 23,539,249; 71.2 s), guest
  **889/1196 MiB** (reserve 852), browser gz 2.80 MB, J5 454 / 9,426 ms,
  dist **23,539,249 B** (SHA `eeed7b36…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 868 tests).

## v2.629 — Trait-object vtables (call_indirect)

- **Vtable dispatch:** dynamic trait objects dispatch through a vtable in the
  data section. `dyn_dispatch` recognizes impls with equal slot layouts
  (same slot count/types, scalar arguments, a single return, non-mut) and
  builds a `[impl][trait_method]` vtable containing the wasm function indices
  of the concrete methods (`wasm_fn_value`). The new IR statement `InitVt`
  stores the array as a hex blob in the data section and initializes a base
  slot (irmit `VtEnt`/`LitPool`/`StreamOut`, deduplicated by hex string,
  4-byte aligned); dispatch loads `fnidx = base[tag * #methods + slot]` and
  calls via the existing `call_indirect` machinery (`BUILTIN_FNPTR_IDX`,
  signature matching against fn metas). Heterogeneous layouts, `&mut`
  methods and multi-slot returns keep the previous if-dispatch fallback (no
  regression). The C backend reports `InitVt` as unsupported.
- **Evidence:** regression `dyn_vtable_call_indirect_rustc_parity` =
  **6500525 / -4300401 / 2600208** (rustc-verified; Box<dyn> + &dyn,
  speak/weighted) and `dyn_vtable_fallback_heterogeneous_layout` =
  **5 / -18 / 12**; f64/i64/bool vtable ABI manually rustc-verified
  (1500/1300). J2 report: **159 APIs, 3 open** (label now "vtables for
  heterogeneous layouts", proc-macros, build.rs).
- **Numbers:** 856 tests, selfhost **9/9** (`whole` **23,346,221 B**, valid),
  fixpoint **c2 == c3 = 23,351,250 B** (c1 23,351,878; 78.5 s), guest
  **888/1193 MiB** (reserve 855), browser gz 2.80 MB, J5 454 / 11,388 ms,
  dist **23,351,878 B** (SHA `6f3c1051…`), gate `--extended` **GATE OK**
  (audit 240/240, dashboard 867 tests).

## v2.628 — Rc/Arc refcount and Drop

- **Refcount semantics:** `Rc<T>`/`Arc<T>` (scalar payload) now carry a real
  heap counter. `Rc::new` allocates a counter cell (value 1), `Rc::clone(&x)`
  increments it and shares it, and `Rc::strong_count(&x)` reads it. Scope
  drops decrement the counter through the existing drop machinery
  (`DropInfo.rc_cnt` / `drop_stmts_of_info`), covering nested blocks, early
  returns, `break`/`continue`, `loop` bodies and match arms, on top of the
  v2.627 return-before-drop ordering. Counters are stored base-keyed in the
  `drop_flags` table (`RC_FLAG_KEY | base`) instead of new FnCx fields, so the
  compiler's own frames stay at the v2.627 level (module −283 KB); shadowing
  is last-wins.
- **Evidence:** `rc_cell.rs` **9/9** (post-clone counts, nested scopes, early
  returns, loop break/continue, Arc match/if tails, shadowing, boundaries),
  all values rustc-verified; J2 report **159 APIs, 3 open** (Rc/Arc refcount
  removed from the unsupported list).
- **Numbers:** 854 tests, selfhost **9/9** (`whole` **23,309,123 B**, valid),
  fixpoint **c2 == c3 = 23,314,152 B** (c1 23,314,780; 101.9 s under foreign
  load), guest **886/1191 MiB** (reserve 857), browser gz 2.79 MB, J5
  454 / 10,357 ms, dist **23,314,780 B** (SHA `9e5504c6…`), gate `--extended`
  **GATE OK** (audit 240/240, dashboard 865 tests).

## v2.627 — Return-before-drop ordering (rustc parity)

- **Semantics:** The tail value of an `if` branch is materialized into a
  temporary *before* the branch's scope drops run, and exit-drop injection
  materializes `return`/`MultiReturn` values (recursing into
  `Assign`/`Let`/`StoreAtTy` expressions) so drops are emitted only after
  the value is evaluated. `return <expr>` therefore reads locals before
  they are dropped, exactly like rustc; this also covers returns nested in
  block-tail expressions, match arms and loop bodies. Unit-valued tails are
  emitted as `Void` statements (diverging `Unreachable` values stay values).
- **Evidence:** regression `drop_ordering_return_value_before_scope_drops`
  = **11233404** (rustc-verified; additional manual rustc comparisons:
  nested early return **10211225**, match/loop **10221207**).
- **Numbers:** 850 tests, selfhost **9/9** (`whole` **23,282,213 B**,
  valid), fixpoint **c2 == c3 = 23,287,242 B / 73.6 s** (c1 23,287,870),
  guest **884/1189 MiB** (reserve 859), dist **23,287,870 B**
  (SHA `4e5f5066…`), gate `--extended` **GATE OK** (0 warnings, audit
  240/240, browser gz 2.78 MB).

## v2.626 — In-place growth on Vec<String> elements

- **Element push:** `v[i].push_str(..)` and `v[i].push(..)` are supported. The
  typecheck chain path loads the 12-byte element record (ptr/len/cap from
  offsets 0/4/8) into a scratch triple, bounds-checks the index (trap like
  rustc), grows through the element cap slot with the existing cap-based
  append, and writes ptr/len/cap back. Regression
  `vec_string_elem_in_place_push` = **15/15/13**, including 100,000 in-place
  pushes in well under 0.1 s (amortized growth).
- **Numbers:** 849 tests, J1 860, cf 158, fixpoint **23,211,223 B / 64.8 s**
  (c2==c3), selfhost `whole` **23,206,194 B**, guest **882/1186 MiB**
  (reserve 862), dist **23,211,851 B** (SHA `9e3dc2de…`); browser gz
  2.78 MB, stack minimum 0.70 MB.

## v2.625 — Consistent Vec<String> element cap slots

- **Elements:** every `Vec<String>` element (12-byte `ptr,len,cap` record) now
  has an explicitly maintained cap slot: `VecPushStr` and all element stores
  (assignment, slice store, `StoreIndex2`, collect helpers, insert,
  `get_mut` write-back) write 0 at byte offset 8; `swap`, `sort`, `dedup`
  and `retain` move three words, so the cap travels with the value
  (in-place element growth is still unsupported). Regression
  `vec_string_element_caps_consistent` = **255/255** covers store, swap,
  insert, sort, dedup, retain, split/lines collect, `Vec<Vec<String>>`
  store and `get_mut`.
- **Numbers:** 848 tests, J1 859, cf 158, fixpoint **23,182,442 B / 62.46 s**
  (c2==c3), selfhost `whole` **23,177,413 B**, guest **882/1185 MiB**
  (reserve 863), dist **23,183,070 B** (SHA `031eb0bd…`); browser gz
  2.78 MB, stack minimum 0.70 MB.

## v2.624 — Global cap table removed; every String local grows on its cap slot

- **Cap table gone:** the 512–768 pointer-keyed capacity table and its
  `StrLocalUse`/`StrFieldUse` scans were deleted. Every String local grows
  through its own third slot (`base+2`); string assignments write the cap
  (0 for literals/identity copies, or a fresh callee cap from a call), and
  2-slot payload binds fall back to an always-reallocating append. Removed:
  `str_cap_for_base`, `str_caps_reset_range`, `str_append_slots_global`,
  `str_cap_set_addr`, `str_local_candidates`, `str_field_push_candidates`.
- **Numbers:** 847 tests, J1 858, cf 158, fixpoint **23,162,895 B / 66.72 s**
  (c2==c3), selfhost `whole` **23,157,866 B**, guest **881/1184 MiB**
  (reserve 864), dist **23,163,523 B** (SHA `bb158a25…`); browser gz
  2.77 MB, stack minimum 0.70 MB.

## v2.623 — Option/Result String payloads use ptr,len,cap; browser stack recovery

- **Option/Result payloads:** `Option<String>` is four slots
  (`tag,ptr,len,cap`), `Result<String,_>` three (`ptr,len,cap`); callers,
  writers, binds, equality and the `?` paths use the same widths.
- **Browser stack:** the extra caller slots pushed the app-inventory guest
  stack from 0.72 MB to 0.73 MB and failed headless Chrome. The numeric
  method-dispatch block of `infer_methodcall` (2,124 lines) moved into
  `infer_methodcall_single`, restoring the minimum to 0.70 MB; browser `big`
  is green again. Selfhost subset fixes: flat-meta helper without nested-Vec
  parameters and a 3-slot layout override for `__opt_String`.
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **23,899,096 B / 60.91 s**
  (c2==c3), selfhost `whole` **23,894,091 B**, guest **911/1220 MiB**
  (reserve 828), dist **23,899,724 B** (SHA `eafd5cd8…`).

## v2.622 — String parameters and returns use ptr,len,cap

- **ABI:** every String parameter (by value, `&str`, `&mut String`) occupies
  three slots; callers pass `ptr,len,cap` (cap 0 for sources without a
  capacity) and `&mut String` returns the three slots. String returns carry
  three values as well; call sites materialize all three even when only two
  are used. `Option<String>`/`Result<String,_>` payloads stay 2 slots.
- **Fallback:** the static no-WASM app gallery and demo banners are unchanged.
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **23,802,266 B / 63.35 s**
  (c2==c3), selfhost `whole` **23,797,261 B**, guest **902/1212 MiB**
  (reserve 836), dist **23,802,894 B** (SHA `98bcd26c…`).

## v2.621 — String locals get a 3-slot record; static app fallback

- **String locals:** every `let` String local now reserves three contiguous
  slots (`ptr`,`len`,`cap`). Growable locals (single declaration, no
  reassignment) keep their capacity at slot 3 and grow in place; the other
  2091 locals reserve a zeroed third slot but keep using the global cap table.
  Parameters, returns, and `Option<String>` still use 2 slots at ABI
  boundaries.
- **No-WASM/no-WebGL fallback:** `examples/fallback/index.html` lists all 50
  apps without WebAssembly, WebGL, or external scripts; the builder/runner
  pages show a permanent banner linking to it. WebGL is not used anywhere.
  Test: `scripts/fallback_page_test.mjs` (in `check_all`).
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **23,622,626 B / 82.02 s**
  (c2==c3), selfhost `whole` **23,617,641 B**, guest **901/1209 MiB**
  (reserve 839), dist **23,623,254 B** (SHA `70a1c608…`).

## v2.620 — Vec<String> elements use ptr,len,cap

- **Vec<String> elements:** each element is now a 12-byte record
  (`ptr`,`len`,`cap`) instead of 8 bytes; all index, push, drain, range,
  equality, iteration, deref-slice, and VFS `read_dir` paths use the new
  stride (C backend included). Capacity bytes stay zero until an element is
  grown in place.
- **Still 2 slots:** String locals, parameters, returns, and `Option<String>`
  use 2 slots plus the v2.617 global cap table; migrating those is the next
  slice.
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **23,613,496 B / 62.37 s**
  (c2==c3), selfhost `whole` **23,608,523 B**, guest **900/1209 MiB**
  (reserve 839), dist **23,614,124 B** (SHA `10ced79c…`).

## v2.619 — All String struct fields use the rustc 3-slot layout

- **Layout:** every String **struct field** — including generic instances and
  `@vtup` tuple fields — now occupies three contiguous slots (`ptr`,`len`,`cap`),
  the same value layout as `Vec`/`String` in rustc. Struct literals,
  assignments, copies, and Vec elements carry/reset the capacity.
- **Selfhost frame budget:** the compiler receiver was reduced from 320 to
  300 slots by bundling parallel metadata vectors (`ArrParam`, `CurConst`,
  interleaved `fn_ret` tables). This keeps the browser big test under the
  stack limit that the all-fields variant previously exceeded.
- **Still 2 slots:** locals, parameters, returns, `Vec<String>`, and
  `Option<String>` use 2 slots plus the v2.617 global cap table; removing
  that table is the next stage.
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **23,613,496 B / 63.22 s**
  (c2==c3), selfhost `whole` **23,608,523 B**, guest **874/1183 MiB**
  (reserve 865), dist **23,614,124 B** (SHA `5ffb5d19…`).

## v2.618 — Struct-ABI cap slot for hot String fields

- **Rustc-style field layout:** String **struct fields** that are grown via
  `self.field.push_str(..)` in a `&mut self` method now occupy three
  contiguous slots (`ptr`, `len`, `cap`) — the capacity lives in the field
  exactly like `Vec`/`String` in the original compiler. A pre-pass marks the
  fields (real `push_str` uses only), so FnCx and other large/internal
  structs keep their 2-slot strings and the compiler receiver stays below
  the boxing threshold.
- **Remaining stage:** locals/parameters/returns and unmarked fields still
  use 2-slot strings plus the v2.617 global cap table; the next migration
  step is the full `ptr,len,cap` value layout for all String values.
- **Fix along the way:** passing a 3-slot String field as a `&str` argument
  now passes exactly two slots (the cap stays in the field); the C backend
  cross-call test (`native_c_cross_call_string`, 7/5) and the wasm stack
  are consistent again.
- **Numbers:** 846 tests, J1 857, cf 158, fixpoint **24,011,053 B / 60.14 s**
  (c2==c3), selfhost `whole` **24,006,116 B**, guest **872/1183 MiB**
  (reserve 865), dist **24,011,681 B** (SHA `c848d4f3…`).

## v2.617 — Cross-call string growth, gate --extended, prep messages

- **Cross-call string growth:** a global capacity table (fixed memory
  512–768, safe under the monotonic bump allocator) amortizes
  `push_str`/`push(char)` across function calls — String fields,
  `&mut` parameters and per-character pushes. 50k helper calls dropped from
  16.9 s / 1.19 GiB to 1 ms / 64 MiB; new regression
  `string_cross_call_amortized` (200k, 63/59 rustc-verified). The security
  case `string-growth-mut-fallback` now passes (480/474/0/6). Struct-ABI cap
  slots were deliberately not used (a String-field cap would push `FnCx`
  from 320 over `PARAM_BOX_SLOTS`).
- **`gate.sh --extended`:** full gate plus `regressions_oracle_audit.mjs`
  (rustc counter-check of regression expectations, 240/240 identical).
- **Prep messages:** all seven `meldung-pruefen` cases resolved without
  loosening behavior — dyn object safety (E0038/E0277/E0225) and
  net/process/thread wording; Prep is **294 (269/5/20)**.
- **Numbers:** 846 tests, J1 857 (804 + 53), cf 158, fixpoint
  **23,998,245 B / 52.8 s** (c2==c3), selfhost `whole` **23,993,308 B**,
  guest **871/1182 MiB** (reserve 866), dist **23,998,873 B**
  (SHA `7aeb2310…`).

## v2.613 — Unit-Ok, kernel P0 fixes, and helper rounds 10–13

### Core (Unit-Ok)

- **P7 differential (3):** `wrapping_shl`/`wrapping_shr` for i32/i64
  (shift mask 31/63, arithmetic `shr`); prep P7 39/9.
- **D4 env/io/time:** `env::var` as a Result source (Result locals,
  `if let Err`, match arms, qualified `VarError` patterns),
  `env::args/args_os/var_os/current_dir` capability answers,
  `io::Error::from`/`from_raw_os_error` with `kind`/`raw_os_error`,
  `Instant::now` trap parity and Duration boundary semantics
  (saturating sentinel, checked Add/Mul); D4 prep 52/5/5.
- **D4 paths:** `Path`/`PathBuf`/`OsStr`/`OsString` constructors on
  the string path model, `join/push/pop/set_extension`,
  `to_str/file_name/parent/extension` with `and_then` chains,
  `has_root/is_absolute`, `components()` count/iteration,
  `strip_prefix` with separator skipping and `if let Ok(..)`, plus
  `fs::canonicalize` as Err Result and `std::fs::*` normalization;
  D4 prep 38/16/5.
- **C3 trait objects (completed):** generic `impl Trait` returns via
  instance-aware chain dispatch (struct-literal generic arguments
  materialized) — C3 now 53/0/5. **D4 time:** Duration/SystemTime
  checked arithmetic (`checked_*` Option comparison/let, duration
  methods on expression receivers, duration_since unwrap,
  u32/u64/usize MAX/MIN); D4 27/27/5.
- **C3 trait objects (33):** `impl Trait<Item = ..>`/GAT assoc
  bindings (parser generics), `impl Iterator<Item = i32>` as
  `Vec<i32>` desugaring (range/filter/map, `for` over calls) and
  `dyn Sub` -> `dyn Super` upcasting with tag translation; C3 prep
 52/1/5.
- **C3 trait objects (24):** associated consts (trait defaults,
  per-impl overrides, `Self::N`, `S::N`) with the accepted
  `where T::Item: Clone` assoc-bound form, and `dyn Trait<Item = ..>`
  bindings with E0191 rejection for unbound associated types; C3 prep
 43/10/5.
- **C3 trait objects (21):** `Vec<Box<dyn Trait>>` (heterogeneous
  vtable layouts widened to the widest payload with zero padding, vec
  element method dispatch) and `Box<dyn Trait>` returns (dyn return
  marker, signature pre-pass, if-selection); C3 prep 39/15/4.
- **C3 trait objects (16):** `Box<dyn Trait>` cluster: box-dyn
  let-annotations, `Box::new(impl)` including both if-branches,
  supertrait method dispatch, `&mut self` dyn methods with payload
  copy-back, and dyn drop glue dispatching the concrete `T::drop`
  (incl. supertrait chains); C3 prep 34/20/4.
- **C3 trait objects (4):** `-> impl Trait` struct returns
  (concrete-type desugaring, incl. two-method structs) and method
  chains on struct-returning calls; `&dyn Trait` borrow no longer
  counts as a move of the source; C3 prep 22/32/4.
- **C10 drop (17):** tuple locals of drop types (`let t = (D, D);`,
  `t.0` field access, scope drops, panic-abort ordering) via synthetic
  `@tup` structs; E0184 rejection for `Copy` + `Drop` on the same type.
  C10 prep is now complete (57/0/3).
- **C10 panic (2):** `catch_unwind` (inline execution; panic still
  traps like wasm abort, `is_ok`-subset) and `panic::set_hook`/
  `take_hook` no-op roundtrip; C10 prep 55/3/2.
- **C10 drop (15):** multi-statement closure bodies as block
  expressions with scope-exit drops, and `move` closures; C10 prep
  53/5/2.
- **C10 drop (13):** parameter drops are now injected after
  materializing the return value, so callee tails read state before
  argument/parameter drops (rustc order); C10 prep 51/7/2.
- **C10 drop (12):** struct values as match arms via a composite
  match-let lowering; fixed struct enum-payload width (offsets for
  following payloads) and per-payload drop flags so `_` payloads stay
  in the scrutinee and drop after moved values; C10 prep 50/8/2.
- **C10 drop (11):** nested partial moves (`let x = a.b.c`) with a
  depth-aware leaf drop flag, so only the moved leaf is skipped while
  sibling fields keep their rustc drop order; E0509 checked after leaf
  classification; C10 prep 49/9/2.
- **C10 drop (9):** `Vec<D>` struct-field reassignment drops the old
  elements before overwrite, and enum `Vec<D>` payloads get element
  drop glue in variant order; C10 prep 47/11/2.
- **C10 drop (7):** block-scope drops for naked blocks
  (`{ let d = …; }` now emits scope-exit drops at the block end, not the
  function end), fixing drop order for structs, Vec, Option/Box
  payloads and panic paths; C10 prep 45/13/2.
- **C9 unsafe (25):** wasm imports via
  `#[link(wasm_import_module = "env")] extern "C" { … }`
  (import section, shifted function index space, `call_indirect` on
  imports, host-import callbacks); C9 prep complete at 59/0/7.
- **C9 unsafe (24):** reject references to fields of
  `#[repr(packed)]` structs (E0793, mirrors rustc) while plain packed
  field reads stay allowed; C9 prep 55/3/7.
- **C9 unsafe (23):** fn-pointer arrays
  (`[extern "C" fn(..); N]` as `Vec<i32>` with `fnptv`/`fnpv`
  signature markers, indirect call through `fns[idx]`); C9 prep
  55/4/6.
- **C9 unsafe (22):** fn-pointer return types
  (`-> extern "C" fn(..)`) with fnptr tail returns and signature
  propagation into unannotated `let f = choose(n)`; C9 prep 54/5/6.
- **C9 unsafe (21):** function pointers (`extern "C" fn(..)`,
  function names as values, `call_indirect` with a table/element
  section, fn-pointer parameters); C9 prep 52/7/6.
- **C9 unsafe (20):** struct pointer casts (`as *const P`) and
  struct `read[_unaligned|_volatile]` returning a struct value;
  C9 prep 49/10/6.
- **C9 unsafe (19):** `#[repr(C)]` unions (max-size/align layout,
  single-field literals, field read/write); C9 prep 48/11/6.
- **C9 unsafe (18):** `u32::from_le_bytes`, i32/i64 `to_le_bytes`
  and `swap_bytes` (var and chain receivers); C9 prep 47/12/6.
- **C9 unsafe (17):** `mem::transmute::<A, B>` bitcasts for
  same-size scalars (i32↔f32, i64↔f64) and u32 bit-pattern
  literals (`0xFFFF_FFFF`); C9 prep 46/13/6.
- **C9 unsafe (16):** `#[repr(C)]` enum layout for
  `size_of/align_of::<E>` (c_int tag + payload union, `align(N)`,
  nested repr(C) payloads); C9 prep 45/14/6.
- **C9 unsafe (15):** repr(C) layout intrinsics
  `size_of/align_of::<Struct>` (incl. `repr(align(N))`, nested
  structs, `[T; N]`) and typed pointer propagation for unannotated
  `let q = p.add(..)`; C9 prep 44/15/6.
- **C9 unsafe (14):** `Box<Box<Struct>>` raw roundtrips with exactly
  one drop at scope end (`boxs2` collapse onto the by-value struct
  path); C9 prep 36/23/6.
- **C9 unsafe (13):** `Box<Struct>` with drop-at-scope-end
  (`Box::new`/`into_raw` move, `from_raw` owning load, auto-drop of
  `D::drop`); C9 prep 35/24/6.
- **C9 unsafe (12):** `ptr::null[_mut]` (incl. turbofish), `is_null`,
  `ptr::swap` for scalar/struct pointees, `offset_from`, and
  `wrapping_add`/`wrapping_offset` pointer aliases; C9 prep 34/25/6.
- **C9 unsafe (11):** chained pointer stores `*p.add(n) = v` /
  `*p.offset(n) = v` with strided `LoadAt`/`StoreAtTy`; C9 prep
  27/32/6.
- **C9 unsafe (10):** implicit `&mut` → `*mut` coercion with origin
  write-back and raw-pointer `read[_unaligned|_volatile]` /
  `write[_unaligned|_volatile]`; C9 prep 25/34/6.
- **C9 unsafe (9):** struct-pointer parameters (`*const Pair`) with
  `(*p).field` loads, `&p` heap materialization, and
  `mem::size_of_val`; C9 prep 20/39/6.
- **C9 unsafe (8):** `extern "C"` exports may return raw pointers
  (`*mut T`/`*const T`); C9 prep 19/40/6.
- **C9 unsafe (7):** struct arrays `[P; N]` with `ptr::copy` and
  struct-strided pointers (`ptrn` markers, pointee-size-aware copy);
  C9 prep 18/41/6.
- **C9 unsafe (6):** `Box<[T; N]>` raw roundtrips with element
  access (`boxarr` markers, heap array construction); C9 prep 16/43/6.
- **C9 unsafe (5):** nested boxes `Box<Box<T>>` with raw roundtrips
  and `**q` double deref (`box2` markers); C9 prep 15/44/6.
- **C9 unsafe (4):** address-of locals as heap cells, `&mut` write-back
  via origin markers, pointer casts `as *const/*mut T`/`as usize`;
  C9 prep 14/45/6.
- **C9 unsafe (3):** `Box<i64>` raw roundtrips incl. deref in
  conditions and `*p += 1`, typed pointer markers, and pointee-type
  mismatch rejection (`Box::from_raw`, `*const` assignment); C9 prep
  11/48/6.
- **C9 unsafe (2):** `Box` raw roundtrips for i32
  (`Box::into_raw`/`from_raw`, deref read/write) and an unsafe gate
  for raw-pointer derefs outside `unsafe`; C9 prep 9/50/6.
- **C9 unsafe:** raw-pointer subset for 4-byte pointees
  (`*const/*mut T`, array `as_ptr`/`as_mut_ptr`, `ptr.add`,
  `ptr::copy[_nonoverlapping]` via `memory.copy`) and array-literal
  equality; C9 prep 7/53/5.
- **P7 differential (12):** `match fs::read_to_string(..)` with
  `Ok(_)`/`Err(e)`, `e.kind()` vs `ErrorKind::*`, non-empty
  `e.to_string()`; prep P7 **48/0 (all green)**.
- **P7 differential (11):** tag-based `&dyn Trait` runtime dispatch for
  `let s: &dyn T = if c { &a } else { &b };` (impl layouts must match);
  prep P7 47/1.
- **P7 differential (10):** UTF-8 string literals preserved byte-exact
  (`len`, `chars().count()`, `chars().next() == Some(..)`), Latin-1
  upper/lowercase (ÄÖÜ/äöü); prep P7 46/2.
- **P7 differential (9):** wrapping integer lexing for hex literals up
  to `u64::MAX`; `f32`/`f64` `to_bits`/`from_bits` incl. `-0.0` and
  roundtrip; prep P7 45/3.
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
  `Vec::with_capacity` size overflow traps. Security **480/473/0/7**
  (strict green).

### Helper rounds 10–13

- **Oracle R13:** **269 cases — 145 green / 83 red / 19 rejected /
  22 extension**; differential **36/36**, fuzz **335/360** (seed 10), bench
  **18/18**, security 9/9.
- **Prep R9:** **294 expected (269/5/20)**; C10/C9/D4/D6/C3/P7 expanded;
  `string_push_str_100k` red → green.
- **Apps R9:** **50/50** (49 corpus apps + red regression), five new
  domain apps, benchmark 50; new P2 finding `entry_binding_mutless`.
- **Security R4:** **480 cases / 473 PASS / 0 FINDING / 7 INFO**; F13/F14
  fixed in the kernel.
- **T3 R4:** **105 cases / 102 green / 3 open** (default-members, glob,
  `build=false`); 15 corpus apps; closed in Welle 74 (105/105).
- **T3 Welle 74:** workspace `default-members` evaluation, `members =
  ["crates/*"]` glob expansion (order-preserving, shared backend/CLI
  helper) and `package.build = false` probe semantics; vendor corpus
  now **105/105 green, 0 open**.

### Numbers

- 842 tests, rust100+apps **454/454** (405 + 49), corpus **469/469**
  (297/98/59/15), CLI **56/56**, cf **158**; fixpoint **23,542,751 B /
  68.94 s** (c2==c3), selfhost `whole` **23,537,814 B**;
  guest **804/1156 MiB**, reserve **~894 MiB**; dist **23,543,379 B**
  (SHA `9c9653ca…`).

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
  **21/21**, verify **32 checks**, i4 **20/20** (Cross 9/27, CI 2/2), **10 report artifacts /
  70 release files**, `signed:false`.

### Numbers (final state R11/R9)

- 660 tests, rust100+apps **449/449** (405 + 44), corpus **462/462**
  (297/98/54/13), CLI **56/56**, cf **158**; fixpoint **17,698,457 B /
  36.45 s** (c2==c3), selfhost `whole` **17,695,107 B**;
  guest **646/897 MiB**, reserve **~1151 MiB**; dist **19,255,559 B**.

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
  last measurement (19,255,728 B / 16,850,364 B).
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
- **P0 bounds (4 open):** `StoreIndex` scalar/named/byte, `LoadAt`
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
  19,255,728 B); selfhost `whole` 16,850,364 B; guest peak approx. **620/834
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
