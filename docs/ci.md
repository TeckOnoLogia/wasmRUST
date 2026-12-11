# CI and Release — Matrix, Reproducibility, SBOM, Signing

As of: 2026-12-10 (**v2.704**, release round 2, split_whitespace next/last + lines next/last option + split next/last option + rev/enumerate+skip/take count + bytes nth option + next/last is_some/is_none + to_degrees/to_radians + find/rfind option compare + bytes next/last option + chars last option + rev/enumerate count + map/filter-map count + split filter count + replacen char patterns + rsplit collect + find/rfind values + to_ascii_case aliases + chars enumerate/char_indices + env result methods + lines/split skip/take collect + Vec iter collect chains + String::from_iter + String::replacen + skip/take chain adapters + trailing rev after adapters + {:e} precision < 1e22 + Vec<char> chains + filter/map adapter chains + float display/debug magnitudes < 1e22 + Vec<u8> from bytes chains + the Path subset + bytes map collect + bytes views + bytes iteration + chars map collect + chars filter collect + string collect from chars + splitn collect + Vec capacity/extend_from_slice/fill + Duration foundations + float magnitudes >= 9.2e18 + struct statics with Vec fields + methods on struct statics + struct statics + iterator adapters over array statics + for/iter over array statics + const/static arrays + `{:.16}` float precision + literal receivers for parse + `?` on parse + str::parse as Result locals + documented J2 boundaries (proc-macros/build.rs) + flat_map with field/call closures + flat_map with Vec-variable closures + flat_map collect + flat_map-lite sum/count + fold over Vec<String> + min_by/max_by for Vec<String> with rustc tie semantics + min/max for Vec<String> + split_at tuple variables + match-split_at guards + match split_at value form + split-match guards + match split_first/split_last + Vec::split_last + Vec::split_first + Vec::split_at + filter().map().step_by() + filter().map().count() + rev().filter().map() + step_by().filter()/filter().step_by() sum/count/collect + step_by().sum()/collect() + step_by adapter + chars().rev(), Vec::binary_search + String::chars().nth, Option::map_or + String::matches, trait-object vtables for heterogeneous layouts, Rc/Arc refcount with Drop, return-before-drop ordering, all-field String layout +
FnCx frame reduction + audit wave + prep messages + cross-call string growth).
This document describes the release infrastructure. The compiler core and the native scripts
(`scripts/release.sh`, `scripts/release_verify.mjs`, `scripts/native_sign.mjs`)
remain unchanged; the release scripts only call them.

## Workflows

| File | Trigger | Content |
|---|---|---|
| `.github/workflows/ci.yml` | push/PR/`workflow_dispatch` | Matrix macOS ARM64, Linux x86_64, Windows x86_64; build, tests, C backend, native repro/matrix, workflow validation; separate `release-selftest` job |
| `.github/workflows/release.yml` | tags `v*`, `workflow_dispatch` | version check, release build per platform, `release/` artifacts (internal build output) incl. toolchain/cross assets, `j6`/`i4` reports, optional GitHub release upload (owner only, `publish=true`) |

In addition, the Linux job checks local workflow parity
(`scripts/ci/ci_local.mjs --profile parity`) and the `release-selftest` job runs the
signing preflight. After `verify.mjs`, the release job writes the
`j6`/`i4` consistency reports. Linux jobs install
`musl-dev`/`musl-tools` and a clang wrapper for
`--target=*musl` (`scripts/ci/setup_linux.sh`) before the tests, so that the cross objects
build on the runner.

Pinned toolchains (as `env` in both workflows):

- `RUST_TOOLCHAIN: "1.100.0"` (rustc/cargo, target `wasm32-unknown-unknown`),
- `NODE_VERSION: "22.23.1"`,
- `PYTHON_VERSION: "3.12.7"` (only for `scripts/release.sh`),
- `SOURCE_DATE_EPOCH: "1796083200"` (2026-12-01T00:00:00Z).

Actions are pinned to fixed tags (`actions/checkout@v4`,
`actions/setup-node@v4`, `actions/setup-python@v5`,
`actions/upload-artifact@v4`, `actions/download-artifact@v4`,
`dtolnay/rust-toolchain@1.100.0`). There are **no** `secrets.*` references
and no `pull_request_target` trigger. `permissions` is top-level
`contents: read`; `contents: write` only in the `publish` job.

## Local commands

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

# 1) Check workflows (YAML + pins + no secrets)
node scripts/ci/workflow_check.mjs

# 2) Compare two full release runs (REL-2)
node scripts/ci/repro.mjs

# 2b) optionally with compiler.wasm from the selfhost test
node scripts/ci/compiler_wasm.mjs
node scripts/ci/repro.mjs --with-compiler

# 3) Build a release (release.sh + native-assets + SBOM + signing dry run)
node scripts/ci/release.mjs --out release
node scripts/ci/release.mjs --out release --with-compiler

# 4) Verify the release (calls release_verify.mjs)
node scripts/ci/verify.mjs --release release

# 5) Everything together (CI job release-selftest)
node scripts/ci/selftest.mjs
node scripts/ci/selftest.mjs --with-compiler

# 6) Actually run workflows locally (REL-9)
node scripts/ci/ci_local.mjs --profile parity      # parity/workflow check only
node scripts/ci/ci_local.mjs --profile quick       # host: build + compiler tests
node scripts/ci/ci_local.mjs --profile release --linux --skip-selftest
                                                   # host + Linux container

# 7) Cross-platform/toolchain repro (REL-10)
node scripts/ci/repro_platform.mjs --from release --label host \
  --out compat/rel-platform-host.json
node scripts/ci/repro_platform.mjs \
  --compare compat/rel-platform-host.json,compat/rel-platform-linux.json

# 8) Signing preflight without secrets (REL-11)
node scripts/ci/sign_preflight.mjs
node scripts/ci/sign_preflight.mjs --simulate   # format/flow test only

# 9) Release assets + j6/i4 reports (REL-12/14)
node scripts/ci/release_assets.mjs --release release --write
node scripts/ci/release_reports.mjs --release release
```

`ci_local.mjs` mirrors the `run:` commands from `ci.yml`/`release.yml` and
additionally checks workflow parity. The Linux run uses
`scripts/ci/Dockerfile.ci` (rustc/cargo 1.100.0, Node 22, clang, binutils,
python3, ruby) and a separate source directory under `.ci/linux-src`; the
host `target/` directory is not mixed in. The image installs
`musl-dev` plus `musl-dev:amd64` (multiarch); a small `clang` wrapper
adds the matching `-isystem` path for `--target=*musl`. This lets
x86_64 and aarch64 musl cross objects build even on an ARM64 host. The
Linux reports are stored as `compat/*-linux.json` next to the host reports;
the host reports remain unchanged.

Expected short outputs (local state 2026-12-02):

```
REL-1 workflow-check: ok — 2 workflows
REL-2 repro: identisch — 72 Dateien (mit compiler.wasm/Assets), portable-Hash
REL-3 SBOM: 55 komponenten (47 third-party + 1 Toolchain-Addon), 8 Lizenzen
REL-4 signing: 2 artefakte, status skip=2, signed=false, Preflight ohne Secrets
REL-6 verify [local-darwin-arm64]: ok — 29 checks
REL-9 ci-local: PASS — host + Linux-Container (Windows skip)
REL-10 repro-platform: identisch — portable Dateien (Core)
REL-14 reports: ok — j6 10 Artefakte, i4/verify konsistent
REL selftest: PASS — 21/21 checks
```

## Release content

`node scripts/ci/release.mjs --out release` creates:

| Path | Source | Purpose |
|---|---|---|
| `compiler.wasm` | `scripts/ci/compiler_wasm.mjs` → `release.sh` | compiler package (approx. 16.85 MB, selfhost) |
| `manifest.json`, `SBOM.json`, `SHA256SUMS`, `CHECKSUMS.txt`, `ATTESTATION.json`, `LICENSE` | `release.sh` | base release (unchanged) |
| `native/…/demo.native.json` | `scripts/ci/native_assets.mjs` | host and cross objects/archives as a demo package |
| `native/index.json` | `native_assets.mjs` | status per target, `run(5)=6` |
| `SBOM.cdx.json` | `scripts/ci/sbom.mjs` | CycloneDX 1.5, 55 components (incl. toolchain addon) |
| `PROVENANCE.json` | `sbom.mjs` | source digest, toolchain, Cargo.lock, repro status |
| `LICENSES.md` | `sbom.mjs` | license overview (workspace + runtime closure + tools) |
| `SIGNING.json` | `scripts/ci/sign.mjs` | signing scaffold incl. owner env status, `signed:false` |
| `SIGNING-PREFLIGHT.json` | `scripts/ci/sign_preflight.mjs` | env names/format/ready, no secrets |
| `TOOLCHAIN-ADDON.json` | `scripts/ci/release_assets.mjs` | Zig manifest/checksums, no binaries |
| `ASSETS.json` | `scripts/ci/release_assets.mjs` | native/cross targets, artifact counts, `ok` |
| `RELEASE.json` | `release.mjs` | version, toolchain/asset status, file list, checks |
| `CI-CHECKSUMS.txt` | `release.mjs` | SHA256 over **all** release files |

Cross/toolchain tests: **11/11**. `compiler.wasm` is only included with
`--with-compiler` (or an existing file); the selfhost test
writes `target/wasmrustwasm/compiler.wasm`.
`dist/` is still built centrally with `./scripts/dist.sh` and is not
part of this directory; `verify.mjs` checks it if present.

## Reproducibility

`scripts/ci/repro.mjs`:

1. runs `native_repro.mjs` (5 targets, 21 artifacts),
2. builds the complete release tree twice in temporary directories
   (optionally with `--with-compiler` incl. 16.8 MB `compiler.wasm`),
3. compares **every** file by SHA256 and the tree hash,
4. calls `verify.mjs` and writes `compat/rel-repro.json`.

Determinism:

- `SOURCE_DATE_EPOCH` is set for all child processes,
- `scripts/release.sh` writes only the day date (both runs on the same day),
- SBOM timestamps and serial number come from `SOURCE_DATE_EPOCH` or the
  source digest,
- native artifacts: `ZERO_AR_DATE`, COFF `TimeDateStamp=0`,
  macOS `install_name=@rpath`,
- release ZIPs (`zip_asset.mjs`) are store-only without timestamps,
- `compat/rel-repro.json` additionally contains `platform`, `toolchainAddon`, and
  a **portable hash** (compiler.wasm + cross native + licenses + reports,
  without `native/host/**` and day-date files).

Cross-platform (REL-10):

```sh
node scripts/ci/repro_platform.mjs --from release --label host \
  --out compat/rel-platform-host.json
# in the Linux container:
node scripts/ci/repro_platform.mjs --from release --label linux \
  --out compat/rel-platform-linux.json
node scripts/ci/repro_platform.mjs \
  --compare compat/rel-platform-host.json,compat/rel-platform-linux.json
```

Result: `compat/rel-repro-platform.json` with source digest, compiler.wasm,
toolchain addon, and every portable file. The **core** (compiler.wasm,
licenses, addon manifest, reports) must be identical; cross-native objects
may differ with different host clang versions and are reported separately as a
difference. The toolchain addon comparison binds
`toolchains/zig.json` by SHA256 and host archive.

Known limit: `release.sh` uses `datetime.date.today()`; a
midnight change between the two runs would make `manifest.json` /
`ATTESTATION.json` differ. CI runs are seconds apart.

## SBOM and provenance

`scripts/ci/sbom.mjs` reads `cargo metadata --offline --locked` and builds the
runtime/build closure (dev dependencies are excluded). Licenses come
from the Cargo metadata; if one is missing, the run fails (`NOASSERTION` would be
visible). The source digest binds `Cargo.toml`, `Cargo.lock`, `VERSION`,
`LICENSE`, `crates/**` (Rust/Cargo), the release/native scripts,
`scripts/ci/**`, and `.github/workflows/**`.

Since round 2, the CycloneDX SBOM additionally contains:

- the **toolchain addon** `zig@0.13.0` (MIT, `scope: optional`) with
  manifest SHA256, host/target count, and `binaryIncluded:false`,
- the **tools** rustc/cargo/node/clang/python3/zig in `metadata.tools`,
- `wasmrust:toolchain-addon*`/`wasmrust:asset-targets` properties,
- `PROVENANCE.json` with `toolchainAddon` and `assets` (native/cross counts),

`LICENSES.md` names the addon separately. `compat/rel-sbom.json` reports
**55 components** (7 workspace + 47 third-party + 1 addon), **0 unknown
licenses**; that is **55/0** in the sense of the release checklist (58 packages
including the 3 excluded dev dependencies). License texts for
musl/MinGW are not bundled; the toolchain archives themselves remain in the
cache (not in the repo).

## Security/robustness suite

The security matrix (internal `security/` suite, not part of this public
snapshot) is a separate run against the built CLI (not a
release script):

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs              # writes compat/security-report.json
node security/run_security.mjs --strict     # exit 1 on findings/harness errors
node security/run_security.mjs --area cli --filter <id> --keep
```

Status v2.626: **480 cases · 474 PASS · 0 FINDING · 6 INFO**,
`--strict` green. Areas: ZIP/path 25, limits 9, manifest/vendor 28,
parser 6, build server 7, CLI 42, bounds 33, new paths 30, fuzz 250,
apps 50. The 6 INFO are hardening observations, not findings.

**F12 (`[glue] name`) is fixed:** The central validation in
`crates/backend/src/config.rs` accepts only `[A-Za-z0-9_-]`, max. 128
characters, and no path components; the selfhost driver
(`scripts/selfhost_build.mjs`) checks the same pattern. This closes the five
earlier F12 proofs (path traversal, output ZIP slip, JS/HTML injection).
Details: `security/REPORT.md` (internal).

## Signing (scaffold)

`scripts/ci/sign.mjs` scans `release/` for `.app`, `.dylib`, `.so`, `.dll`,
`.exe` and writes `SIGNING.json`:

- macOS: `codesign`/`notarytool` as a dry run, identity/profile only via
  owner env (names internal),
- Windows: `signtool` command as a placeholder, certificate only via owner env (names internal),
- Linux `.so`: `not-required` (not in the 1.0 scope),
- without certificates: `signed:false` + reason, exit 0,
- `--execute` requires real identities and is not part of CI.

Secrets are never in the repo; the report contains only `<identity>`/
`<thumbprint>` placeholders. Details: `docs/release-handoff.md`.

`scripts/ci/sign_preflight.mjs` checks **only names/format** of the
owner env before the release (base64/DER header, Apple ID, team ID, 40-hex thumbprint) and
writes `compat/rel-signing-env.json` (plus `SIGNING-PREFLIGHT.json` in the
release). It outputs no values; `secretsInReport:false`. Without owner env,
`ready.{macos,notary,windows}=false` is expected, and the run stays green
(`signed:false`). `--simulate` tests the flow with placeholders (no real
certificates).

`release.mjs` calls the preflight before `sign.mjs`; `RELEASE.json` and
`SIGNING.json` contain the ready status but no secrets. The exact
codesign/notary/stapler/signtool commands are in the preflight report and in
`docs/release-handoff.md`.

## Limits

- **Cross-shared/link** needs a toolchain. With the managed
  Zig addon **0.13.0**, the matrix builds **7/9** targets as shared+link; the
  two MSVC targets remain documented skips without a Windows SDK. Without
  managed Zig/`PATH` Zig, the steps remain `skip (zig missing)`; objects,
  archives, and manifests are still built.
- **Windows signing** is only executable on Windows with a certificate; the
  dry run is platform-independent. A local Windows runner is not present in this
  copy; the `windows-2022` workflow is prepared.
- **Codesign/notary** need an Apple certificate + Apple ID (owner); without
  secrets it remains a dry run (`signed:false`).
- **Cross-native byte equality** across hosts is only guaranteed with the same
  clang version; the portable hash separates core and cross-native.
- **`dist/`** and the fixpoint remain central; release CI checks
  existing `dist/` hashes but does not build them.
- No GitHub remote in this copy; the owner pushes on Friday.

## Troubleshooting

| Symptom | Cause/fix |
|---|---|
| `ruby fehlt` in `workflow_check.mjs` | YAML parser is required; present on Ubuntu/macOS, `--allow-missing-ruby` only for the regex fallback |
| `SBOM: cargo metadata fehlgeschlagen` | dependencies not in the cache; `cargo fetch --locked` (network) or fill the `--offline` cache |
| `repro: release.sh fehlgeschlagen` | `python3`/`bash` missing; Windows needs the `python3` shim from `release.yml` |
| `REL-2 ABWEICHUNG` | timestamps/absolute paths in an artifact; `compat/rel-repro.json` names the file |
| `REL-4 execute ohne Zertifikate` | `--execute` without owner env; use the dry run |
| `REL-9 linux skip (docker)` | start the Docker daemon (`colima start`) or use `--no-linux`; Windows remains skip |
| `REL-10 ABWEICHUNG` | `compat/rel-repro-platform.json` names file/platform; cross-native with different clang is expected |
| `REL-12 native index fehlt` | run `release.mjs` without `--skip-native-assets`; the toolchain addon alone does not create a cross package |
| `REL-14 i4/verify false` | first get `verify.mjs` green; `release_reports.mjs` reads `i4-release.json` |
