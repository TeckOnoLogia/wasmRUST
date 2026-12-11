# Release Notes and Migration

**As of:** v2.704 (2026-12-11, incl. split_whitespace next/last,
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

Status of the release infrastructure: **v2.704** (2026-12-10, release round 2,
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
