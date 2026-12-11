# Release Handoff — Owner Tasks, Secrets, Signing

As of: 2026-12-10 (**v2.704**, release round 2, split_whitespace next/last + lines next/last option + split next/last option + rev/enumerate+skip/take count + bytes nth option + next/last is_some/is_none + to_degrees/to_radians + find/rfind option compare + bytes next/last option + chars last option + rev/enumerate count + map/filter-map count + split filter count + replacen char patterns + rsplit collect + find/rfind values + to_ascii_case aliases + chars enumerate/char_indices + env result methods + lines/split skip/take collect + Vec iter collect chains + String::from_iter + String::replacen + skip/take chain adapters + trailing rev after adapters + {:e} precision < 1e22 + Vec<char> chains + filter/map adapter chains + float display/debug magnitudes < 1e22 + Vec<u8> from bytes chains + the Path subset + bytes map collect + bytes views + bytes iteration + chars map collect + chars filter collect + string collect from chars + splitn collect + Vec capacity/extend_from_slice/fill + Duration foundations + float magnitudes >= 9.2e18 + struct statics with Vec fields + methods on struct statics + struct statics + iterator adapters over array statics + for/iter over array statics + const/static arrays + `{:.16}` float precision + literal receivers for parse + `?` on parse + str::parse as Result locals + documented J2 boundaries (proc-macros/build.rs) + flat_map with field/call closures + flat_map with Vec-variable closures + flat_map collect + flat_map-lite sum/count + fold over Vec<String> + min_by/max_by for Vec<String> with rustc tie semantics + min/max for Vec<String> + split_at tuple variables + match-split_at guards + match split_at value form + split-match guards + match split_first/split_last + Vec::split_last + Vec::split_first + Vec::split_at + filter().map().step_by() + filter().map().count() + rev().filter().map() + step_by().filter()/filter().step_by() sum/count/collect + step_by().sum()/collect() + step_by adapter + chars().rev(), Vec::binary_search + String::chars().nth, Option::map_or + String::matches, trait-object vtables for heterogeneous layouts (pointer/thunk ABI), Rc/Arc refcount with Drop, return-before-drop ordering, all-field String layout +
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
- Quality status v2.704: **942 tests**, oracle **276** (212/0/32/32),
  prep **294** (269/5/20, 0 message-check), apps **50/50**, corpus **469/469**,
  cf **158**, security **480/474/0/6**, bounds **23/23** oracle cases green;
  differential **327/434**, fuzz **360/360**, bench **20/20**.
- Fixpoint **26,172,995 B / 133.5 s** (`c2==c3`), selfhost `whole`
  **26,167,988 B**, dist **26,173,645 B** (SHA `7bb7234a…`).
  **Pause point.**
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
