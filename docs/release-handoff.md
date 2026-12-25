# Release Handoff — Owner Tasks, Secrets, Signing

As of: 2026-12-18 (**v3.014**, release round 2, named results of Option<Struct>/Option<Enum>::map_or/map_or_else (struct/enum defaults, closures, chains and inline fields), speed checkpoint (FnCx 315→198 slots, module 24.87 MB, release fixpoint 70.6 s, guest peak 1,287 MiB, reserve 761 MiB), float exponent precision 16–256 with exact rounding + float precision 17–256 with exact rounding and signed exponent literal helper detection + string-match guards with side effects/pending expressions + unannotated struct `if` expressions + method privacy (private methods rejected across modules) + struct-`if` with diverging branches + parser memory checkpoint (guest peak 1,594 → 1,428 MiB) + `addr_of!`/`addr_of_mut!` on Vec element fields + Vec/field-Vec indices + field places + nested `offset_of!`, `transmute` turbofish source literals + custom struct/enum + String elements in unannotated tuple `if` expressions + tuple target assignments on `Vec<Struct/Enum>` elements + deeper tuple target paths (multi-field chains after index and double indices) + direct String field reads on `Vec<Struct>` elements (`h2.ps[0].b`) + tuple target assignments on nested field chains and field-vec indices + `split_at` Vec annotations `(&[T], &[T])` + custom struct/enum elements in unannotated tuple `if` expressions + custom struct/enum elements in tuple locals and destructuring + tuple target assignments on struct fields and Vec indices (`(p.x, p.y) = ...`, `(v[0], v[1]) = ...`) + literal `Some(..)`/`None` scrutinees in `match`/`if let` with a block-init pending fix + unannotated tuple `if` expressions with mixed default/suffix literals + guards and `panic!`/`unreachable!` arm values in string-valued matches + unannotated tuple locals from `?` (`let t = mkq(n)?; let (a, b) = t;`, `t.0`/`t.1`, String/mixed tuples) + tuple-pattern type annotations with `?`/`split_once`/`split_at` init (`let (a, b): (i32, i32) = mkq(n)?;`) + `match` on `Option<Enum>` variables with inner enum patterns and bindings (`Some(E::A(v))`, `Some(F::Y(y))`) + tuple target assignments `(a, b) = ...` (swap, `&mut` calls, String tuples, `_` placeholders) + string-valued `match`/`if let` on enums, `Option<Enum>` and `Option<String>` with payload bindings + tuple `if` expressions in lets, destructuring and field access + unannotated empty `Vec::new()`/`vec![]` element-type inference from later `push` + string concatenation with `+`/`+=` on variables, fields and Vec elements + string operations and comparisons on field results of chains (`mks(n).0.len()`, `==`, `starts_with`) + tuple-pattern type annotations `let (a, b): (i32, i32) = ...` + tuple-local destructuring `let (a, b) = t` + tuple field .0/.1 on chain expressions and unannotated tuple lets from calls + unannotated vec! lets and Vec clone() aliases + String assignment s = <map_or/unwrap_or/String methods> and clone() chains + String-returning Option<Struct>/Option<String> map_or/map_or_else + call-rooted Option<Struct>/Option<Enum> map_or/map_or_else chains + Option<Struct>/Option<Enum> map_or/map_or_else + field access on chain expressions + raw pointer methods on chain receivers + Instant::checked_duration_since match guards and Option<Duration> lets + matches! guards on SystemTime::duration_since/elapsed + match guards on SystemTime::duration_since/elapsed + custom Option<Struct>/<Enum> adapter chains and clone() receivers + raw pointer addr()/expose_provenance() and ptr::eq/ptr::addr_eq + for loops over filter+rev+enumerate/step_by + inline/unannotated Option<Struct>::and_then with conditional bodies + for loops over filter+rev+take/skip bounds + Option<E>::map with match over payload enum literals and enum value matches + inline if-let on var-rooted Option map/filter->map chains + Option<String>::zip with clone/some-literal arguments + Option<Struct>/<Enum> block-body closures, chain unwrap lets and is_some_and/is_none_or predicates + Option<Struct>/<Enum> map/and_then struct/enum literals and clone() terminal chains + option-returning call adapters map/filter/unwrap/comparison + Option<T>::clone and Option<Struct>/<Enum>::zip + Option<Struct> parameters in free functions, methods and mut params with call arguments + Option<Struct>/Option<Enum> logical adapters or/or_else/and/xor + split_once/rsplit_once map/filter chains + for pipeline map/filter over Vec<Named> struct/enum elements + Option<Struct>/Option<Enum> rest with unwrap_or_else, Option<Enum>::unwrap_or/unwrap_or_default and and_then if/match/block bodies + Option<Struct> adapter rest with inline filter().map() chains, and_then String/None and Option<Enum>::unwrap/expect + Option<Struct>/Option<Enum> adapters with unwrap/expect/unwrap_or/unwrap_or_default, map, filter and and_then + for pipeline filter with take/skip/enumerate/step_by + for iterator pipeline with multiple skip/take and map with skip/take/enumerate + if let/match on chars()/bytes() option chains and split_once(...).cloned()/copied() + Option<char>/Option<u8> from chars().next()/bytes().next() with adapter chain + for iterator pipeline with enumerate/rev/skip/take in correct order + String::trim_end_matches with String patterns + for loops over rev().take()/skip() + skip()/take() inside rev() in collect and sum/count + skip()/take() at arbitrary positions in Vec iterator chains + Vec iterator adapter chains with more than 2 adapters + rev() between Vec iterator adapters in collect and sum/count + Vec<String> enumerate().map(..).collect() with String target + Vec<String> enumerate().sum/count with String elements + Vec iterator enumerate().map/filter().sum/count + Vec iterator enumerate().rev() collect + Vec iterator enumerate().map/filter().collect() + Option copied/cloned on Vec/field/map lookups + Option-valued if bodies in option adapters + string-option and_then with Option<scalar> results + String-option map with scalar results + Option<String>/Option<&str> locals as source for string-option adapters + Option<&str> lookup adapters filter/or/and/xor/or_else/and_then + Option local adapters in expression position and closure parameter shadowing + Option scalar adapters filter/or/and/xor/or_else/and_then on Vec lookups + scalar Option map/map_or/map_or_else on Vec lookups and unannotated Option lets + String::push non-char diagnostic and SystemTime::elapsed Result forms + scalar field Vec lookups/pop and push_back/push_front + Result-match for SystemTime::duration_since Ok/Err + field Vec<String> push_back/push_front via emit_str_vec_push + field Vec<String> lookups first/last/get/pop with map/predicates/discard + Option<String> lookup map and is_some_and/is_none_or predicates + VecDeque/LinkedList<String> push_back/push_front and front/back Option<String> + Vec<String>::pop for all Option<String> forms + SystemTime duration_since Err path with e.duration() and expect chain + Option discard for peek/front/back/first/last on BinaryHeap/VecDeque/LinkedList/Vec + Vec pop discard statements and `let _ =` for Vec/VecDeque/LinkedList/BinaryHeap + wildcard let `let _ =` for mutating String/Vec methods and String pop + pop closure adapters is_some_and/is_none_or/unwrap_or_default/unwrap_or_else on String vars/fields + field pop chain methods without frame growth + trim_start_matches string patterns, String::clear and String::pop statements/field options + String field methods round 2 (split_once/rsplit_once field if-let, mutating field methods, rustc truncate no-op) + String field methods and field option chains + Option<String> local comparisons and string chain methods + Path expression chains, PathBuf::new/as_path and path helper injection + Duration::MAX, div_duration_f64/f32 and SystemTime::UNIX_EPOCH + String split_once/rsplit_once option chains, tuple locals and unwrap_or let-tuples + Option<String> values for map insert/remove and == None on Option<String> sources + Map insert/remove option chains, locals and get_mut predicates + String::find/rfind option chains and locals + Option<String> container chains (Vec<String>/Map-String) + HashMap/BTreeMap get option chains + Vec first/last/get option chains + Option<&str> locals for get/strip_prefix/strip_suffix + Vec/VecDeque/LinkedList/BinaryHeap Option method chains + Option<&str> methods for get/strip_prefix/strip_suffix + String into_bytes + Vec<u8> copy fix + chars/bytes next_back + rev terminals + Duration mul/div f64/f32 + Instant checked_duration_since direct chains + Result local is_ok_and/is_err_and + Option<String>::is_some_and/is_none_or + split next_back + rsplit_terminator char + Instant duration_since direct chains + split next/last closures + Duration abs_diff + split next/last unwrap + Instant saturating_duration_since + Duration saturating_sub fix + Option<String>::map + Instant checked_duration_since + Option scalar unwrap_or_default + is_opt frame reduction + from_utf8 is_err_and + from_utf8 is_ok_and + from_utf8 unwrap_or_else + ASCII classification + duration_since defaults + ASCII case compare + Instant duration_since and sleep mock + from_utf8 match + Path/Vec join expressions + Option string tuple literals + Option<String> methods + split_once option locals + env args rest forms + char to_digit + env current_dir + Path extension + char is_digit/is_control + Path file_name/file_stem/parent + split_once let-tuples + Path::read_dir alias + get_or_insert expressions + Instant elapsed subset + SystemTime elapsed/chains + Option mutators replace/insert/get_or_insert + Option zip with tuple payload + Option filter/is_some_and on locals + Option xor on locals + Option or/and on locals + Result ok/err as Option locals + Option map/and_then/or_else on locals + String::split_at + Path::strip_prefix component semantics + Path::starts_with component semantics + Path::ends_with component semantics + fs::write bytes + Path::with_file_name + to_path_buf + Path convenience methods and metadata results + fs::read bytes + fs::read_to_string result methods + fs::read_to_string result forms + for matches + for splitn + for rsplit_terminator + float exp precision <1e-4 + small floats <1e-4 + lexer exact negative exponents + String to_owned + env unwrap_or_default + {:.p} any magnitude + lexer exact exponents + {:.p} >= 1e22 + float display < 1e23 + Vec join compare + for rsplit + matches next/last/nth + Vec iter position compare + chars/bytes rev position + rsplit_terminator next/last/nth + rsplit next/last/nth + lines/split nth + split nth + splitn/rsplitn next/last + bytes rposition + chars/bytes position + split_terminator next/last + split_whitespace next/last + lines next/last option + split next/last option + rev/enumerate+skip/take count + bytes nth option + next/last is_some/is_none + to_degrees/to_radians + find/rfind option compare + bytes next/last option + chars last option + rev/enumerate count + map/filter-map count + split filter count + replacen char patterns + rsplit collect + find/rfind values + to_ascii_case aliases + chars enumerate/char_indices + env result methods + lines/split skip/take collect + Vec iter collect chains + String::from_iter + String::replacen + skip/take chain adapters + trailing rev after adapters + {:e} precision < 1e22 + Vec<char> chains + filter/map adapter chains + float display/debug magnitudes < 1e22 + Vec<u8> from bytes chains + the Path subset + bytes map collect + bytes views + bytes iteration + chars map collect + chars filter collect + string collect from chars + splitn collect + Vec capacity/extend_from_slice/fill + Duration foundations + float magnitudes >= 9.2e18 + struct statics with Vec fields + methods on struct statics + struct statics + iterator adapters over array statics + for/iter over array statics + const/static arrays + `{:.16}` float precision + literal receivers for parse + `?` on parse + str::parse as Result locals + documented J2 boundaries (proc-macros/build.rs) + flat_map with field/call closures + flat_map with Vec-variable closures + flat_map collect + flat_map-lite sum/count + fold over Vec<String> + min_by/max_by for Vec<String> with rustc tie semantics + min/max for Vec<String> + split_at tuple variables + match-split_at guards + match split_at value form + split-match guards + match split_first/split_last + Vec::split_last + Vec::split_first + Vec::split_at + filter().map().step_by() + filter().map().count() + rev().filter().map() + step_by().filter()/filter().step_by() sum/count/collect + step_by().sum()/collect() + step_by adapter + chars().rev(), Vec::binary_search + String::chars().nth, Option::map_or + String::matches, trait-object vtables for heterogeneous layouts (pointer/thunk ABI), Rc/Arc refcount with Drop, return-before-drop ordering, all-field String layout +
FnCx frame reduction + audit wave + prep messages + cross-call string growth).
This document is the checklist for the owner/Friday run. It contains
**no secrets**, only names and procedures.

## Friday upload (owner)

Goal: a public snapshot **as many Fridays as possible** (best effort).
Before that, update [`../NEXT-WEEK.md`](../NEXT-WEEK.md).

1. `./scripts/gate.sh --full` (for pure documentation changes, `--quick` is enough).
2. `./scripts/dist.sh` — build `dist/` from the current selfhost Wasm.
3. `./scripts/public_sync.sh --check` — rebuild staging + browser smoke.
4. Check `../wasmRUST-public/README.md` and the staging diff.
5. `./scripts/public_sync.sh --push` — commits, tags
   `snapshot-YYYY-MM-DD`, and pushes.
6. Mark the GitHub release as a **pre-release**; attach the `dist/` ZIP +
   `SHA256SUMS`.

No automatic push; the run remains with the owner.

## Current status

- CI workflows and release scripts run without secrets
  (`scripts/ci/selftest.mjs` green); local host and Linux container run
  documented (`compat/rel-ci.json`).
- Signing is a **scaffold**: `SIGNING.json`/`ATTESTATION.json` say
  `signed:false` with a reason. `SIGNING-PREFLIGHT.json` checks owner env only
  for names/format.
- `compat/j4-platform.json`: 9/9 objects/archives/manifests; with managed
  Zig **7/9 shared+link** (2 MSVC skips without a Windows SDK).
- Quality status v3.014: **1252 tests**, oracle **276** (212/0/32/32),
  prep **294** (269/5/20, 0 message-check), apps **50/50**, corpus **469/469**,
  cf **157**, security **480/474/0/6**, bounds **23/23** oracle cases green;
  differential **327/434**, fuzz **360/360**, bench **20/20**.
- Fixpoint **27,829,960 B / 81.9 s** release profile (`c2==c3`; c1 27,830,644),
  selfhost `whole` **27,824,987 B**, dist **27,830,644 B** (SHA `1d5d8482…`).
- `compat/n6-native-repro.json`: 5/5 targets, 21 artifacts; cross/toolchain
  tests **11/11**.
- Toolchain addon: `zig@0.13.0` (manifest/checksums, no binaries);
  `release/TOOLCHAIN-ADDON.json` + `release/ASSETS.json` (internal build output); native 10/10,
  cross 9/9, 36 cross artifacts.
- `compat/j6-release.json` and `compat/i4-release.json` are consistent on **2.613**
  (`compat/rel-consistency.json`); release **70 files /
  10 report artifacts**, SBOM **55 components / 0 unknown licenses**,
  verify **32 checks**, i4 **20/20** (Cross 9/27, CI 2/2), selftest **21/21**.
- No Git remote in the working copy; push/release only by the owner.

## GitHub settings (one-time)

1. **Branch protection** for `main`: reviews, status checks `ci` +
   `release-selftest`, no force pushes.
2. **Tag protection** for `v*`: owner/release team only.
3. **Environment `release`**: required reviewers (owner), deployment branches
   only `v*`; store secrets only there.
4. **Actions permissions** in the repo: "Read repository contents" as default;
   `contents: write` only in the `publish` job (already modeled that way).
5. **Fork PRs**: no secrets, no `pull_request_target` (workflows are
   built accordingly).
6. **Release upload** is opt-in: `workflow_dispatch` with `publish=true`.
   Tag pushes only build artifacts; they do not publish automatically.

## Secrets/variables (owner-internal)

Secret values are not documented in the **public** repository.
The organizational env **names** (no values) are listed for handover in
[`../NEXT-WEEK.md`](../NEXT-WEEK.md); the full owner checklist is
internal. Real signing/notarization remains an owner task on a
separate, protected machine.

The scripts `scripts/ci/sign.mjs`, `sign_preflight.mjs`, and
`native_sign.mjs` read the owner env at runtime; the names are only in the
internal owner repo.

## Release checklist (1.0)

1. **Core/version:** `VERSION` and release notes come from the core workstream;
   no change in this copy.
2. **Full gate:** `./scripts/gate.sh --full` (core) and fixpoint/`dist/` per
   mainline specification; additionally `node security/run_security.mjs --strict`
   (internal suite; status v2.626: 480 cases / 474 PASS / 0 FINDING / 6 INFO) green.
3. **Native repro:** `node scripts/native_repro.mjs` → `ok:true`, 5/5;
   `node scripts/ci/repro.mjs --with-compiler` → identical hashes.
4. **Self-test:** `node scripts/ci/selftest.mjs --with-compiler` → `PASS`.
5. **Local CI (optional):** `node scripts/ci/ci_local.mjs --profile release --linux`
   → host + Linux container; check `compat/rel-ci.json`.
6. **Build release:** `node scripts/ci/release.mjs --out release --with-compiler`
   (contains toolchain addon, cross assets, SBOM, preflight, signing dry run,
   `j6`/`i4` reports).
7. **Sign:** check the preflight (`sign_preflight.mjs`) and dry run; real
   signature only with owner env (macOS/Windows), then
   check `SIGNING.json`/`SIGNING-PREFLIGHT.json`/`ATTESTATION.json`.
8. **Verify:** `node scripts/ci/verify.mjs --release release --platform <label>`
   and `node scripts/ci/release_reports.mjs --release release`.
9. **Repro:** `node scripts/ci/repro.mjs --with-compiler` and
   `node scripts/ci/repro_platform.mjs --compare …` (core portable hash).
10. **Assets:** check release ZIPs from the workflow (`wasmrustwasm-<version>-<label>.zip`)
    plus `SHA256SUMS.assets`; `release/ASSETS.json` and
    `release/TOOLCHAIN-ADDON.json` must be in the ZIP.
11. **Publish:** `workflow_dispatch` with `publish=true` (environment approval)
    or `gh release create` manually; upload assets + checksums.
12. **Post-check:** download an asset, `sha256sum -c`,
    `node dist/example.mjs` (if `dist/` is included), `run(5)=6`.

## What CI does not do

- Do not use real certificates/Apple ID (no secrets in the repo).
- Do not build `dist/` (central freshness guard; `dist.sh` needs
  `target/wasmrustwasm/compiler.wasm`).
- No network download in the standard run; cross shared/link uses the
  managed Zig addon from the cache (otherwise documented skip).
- No automatic publishing on tag push (owner decides).

## Rotation / incident

- Check certificates/Apple ID annually; expired identities lead to
  `signed:false` and must not count as a release.
- If secrets are compromised: rotate the environment secret, mark the old release
  as "superseded", regenerate `ATTESTATION.json`/`SHA256SUMS`.
- Release artifacts are immutable; fixes only as a new version.
- All release reports (`compat/rel-*.json`, `compat/i4-release.json`,
  `compat/n6-native-repro.json`) are published too.

## Contact/responsibility

- Compiler core, VERSION, release notes: core workstream.
- Native scripts (`release.sh`, `release_verify.mjs`, `native_sign.mjs`):
  native workstream (call only).
- CI/release infrastructure, SBOM, signing scaffold, handoff: release workstream.
- Push/publication/approval: owner (Friday).
