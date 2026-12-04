# Native path — C backend, cross targets, packaging

wasmRUST can emit the native subset through the C99 emitter (`backend-c`) as
C source and build it into native artifacts with a system C toolchain
(clang/cc). The production path for the compiler itself remains WASM;
native artifacts are the secondary goal (speed, desktop bundles,
notarization).

## Pipeline

```
ZIP/Rust project
  → compiler::prepare/typecheck
  → backend_c::emit_c
  → <name>.c
  → clang/cc (host) or clang -target (cross)
  → object / static library / shared library / binary / .app
```

## Targets

| Target | Format | Object | Static | Shared (zig) | Cross-link (zig) |
|---|---|---|---|---|---|
| `x86_64-unknown-linux-gnu` | ELF x86_64 | yes | `.a` | `.so` | yes |
| `aarch64-unknown-linux-gnu` | ELF ARM64 | yes | `.a` | `.so` | yes |
| `x86_64-unknown-linux-musl` | ELF x86_64 | yes | `.a` | `.so` | yes |
| `aarch64-unknown-linux-musl` | ELF ARM64 | yes | `.a` | `.so` | yes |
| `x86_64-pc-windows-msvc` | COFF x86_64 | yes | `.lib` | skip (SDK) | skip (SDK) |
| `aarch64-pc-windows-msvc` | COFF ARM64 | yes | `.lib` | skip (SDK) | skip (SDK) |
| `x86_64-pc-windows-gnu` | COFF x86_64 | yes | `.lib` | `.dll` | yes |
| `aarch64-apple-darwin` | Mach-O ARM64 | yes | `.a` | `.dylib` | yes |
| `x86_64-apple-darwin` | Mach-O x86_64 | yes | `.a` | `.dylib` | yes |

`node scripts/platform_matrix.mjs` checks all targets (magic + machine +
static archive + package manifest) and writes `compat/j4-platform.json`.
As of v2.613: **9/9** objects/archives/manifests; with managed Zig 0.13.0
**7/9 shared+link**. The two MSVC targets remain a documented skip without a
Windows SDK/CRT (`shared: skip (msvc/Windows-SDK)`). Without Zig,
objects/archives/manifests are still produced and shared/link are documented as
`skip (zig missing)`.

## Host build

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Creates on macOS/Linux:

- `out/<name>.c` — C source
- `out/lib<name>.dylib` / `.so` — shared library
- `out/lib<name>.a` / `.lib` — static library
- `out/<name>.o` — object file
- `out/<name>` — binary (with `--binary`)
- `out/<name>.app` — macOS bundle (with `--app`, macOS only)
- `out/<name>.native.json` — package manifest (artifacts, sizes, SHA-256, skips)

The artifact name comes from the validated `[glue] name` (only
`[A-Za-z0-9_-]`, max. 128 characters). `..`, absolute paths, newlines/quotes
are rejected before writing (F12); `build-native` writes
exclusively under `out`.

```sh
wasmrustwasm build-native app.zip -o out --binary run
clang -std=c11 -O2 -o app out/<name>.c out/<name>_main.c
```

## Package manifest

Every `build-native` run writes `<name>.native.json` (also with
`--target`):

```json
{
  "kind": "native-package",
  "name": "demo",
  "target": "aarch64-apple-darwin",
  "artifacts": [
    { "kind": "object", "path": "demo.o", "bytes": 512, "sha256": "…" },
    { "kind": "shared", "path": "libdemo.dylib", "bytes": 16784, "sha256": "…" }
  ],
  "skips": [],
  "totals": { "artifacts": 9, "bytes": 92680 },
  "deterministic": { "archive_zero_date": true, "coff_zero_timestamp": true }
}
```

- `kind` is `c`, `object`, `static`, `shared`, `binary`, `stub`,
  `app-executable`, `app-info-plist`, `app-pkginfo`.
- If a toolchain is missing, the reason is under `skips` (e.g. `shared`/`link`
  without `zig`); the command then exits with an error code.
- The manifest itself is byte-stable (no timestamps, sorted paths).

## Reproducibility

```sh
node scripts/native_repro.mjs
# -> compat/n6-native-repro.json (two runs per target, SHA-256 comparison)
```

Determinism measures:

- `ZERO_AR_DATE=1` for `ar` (static archives without mtime/uid/gid),
- `SOURCE_DATE_EPOCH=0` as default for C toolchains,
- COFF `TimeDateStamp` of the objects is set to 0,
- macOS shared libraries receive `-install_name @rpath/…` (no absolute
  build path in LC_ID_DYLIB).

This makes C source, object, static archive, shared library, binary,
`.app` content, and manifest byte-identical for the same target/filename
(the host linker generates the UUID from the content).

## Cross objects and archives

```sh
wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl
# out/<name>_aarch64-unknown-linux-musl.o
# out/<name>_aarch64-unknown-linux-musl.a
```

- `-ffreestanding -DRT_FREESTANDING` keeps the C source free of libc headers
  (only `stdint.h`/`stdbool.h` + runtime symbols).
- Static archives are created with `ar` (fallback `llvm-ar`), each with
  `ZERO_AR_DATE=1` for reproducible member headers.
- For Windows the archive is called `.lib`; the format is an `ar` archive and is
  intended for MSVC/LLVM toolchains, not for the MSVC `lib.exe` special case.

Cross-link and cross-shared:

```sh
# requires zig
wasmrustwasm build-native app.zip -o out --target x86_64-pc-windows-gnu \
  --binary run --link
# out/<name>.exe

wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl --shared
# out/<name>_aarch64-unknown-linux-musl.so
```

Without `zig`, `--link`/`--shared` aborts with a clear message (error code,
`skips` in the manifest); object, archive, and manifest are still created.
Without `--shared`, cross targets produce only object + static archive.
Windows `.dll`s export the `#[no_mangle]` functions (MSVC: `/EXPORT:`,
GNU: `--export-all-symbols`).

## Toolchains (addon)

Cross-shared/link needs a toolchain. Instead of expecting `zig` from the
`PATH`, there is a managed add-on:

```sh
wasmrustwasm toolchain list --json
wasmrustwasm toolchain doctor --json
wasmrustwasm toolchain install zig@0.13.0
wasmrustwasm toolchain verify /path/zig-0.13.0.tar.xz --json
```

`toolchain install` downloads the pinned archive from `toolchains/zig.json` into
the cache (`~/.cache/wasmrustwasm/toolchains`), verifies **SHA256 and bytes**,
and only then unpacks it safely. `--offline` uses only the cache/`--from-file`;
`--from-file <archiv>` is intended for air-gapped/test setups.
`toolchain doctor --json` reports `ok` for a valid manifest/host;
`installed` is a separate check. `doctor --strict` additionally requires
an installation.
**Status 2026-12-02:** Zig 0.13.0 is installed as a managed add-on
(SHA256 `46fae219…`, 44,892,040 B); `toolchain install --offline` and
`toolchain verify` are tested. The platform matrix with `--toolchain
zig` builds **7/9** targets as shared+link (ELF `.so`/exe, COFF `.dll`/`.exe`,
Mach-O `.dylib`/exe); the two MSVC targets remain a documented skip without a
Windows SDK.
`scripts/fetch_toolchain.mjs` is the same flow as a standalone
Node downloader (CI/manual, not a standard test dependency).

### Provider

| Provider | Selection | Role |
|---|---|---|
| `host-clang` | `host` | host `clang`/`cc` for host artifacts; cross-shared/link skip |
| `zig` | `zig` | managed/`PATH` Zig; cross-compile, `zig cc`, cross-shared/link |
| `mingw` | `mingw` | `x86_64-w64-mingw32-gcc` (Windows GNU/COFF) |
| `musl-gcc` | `musl-gcc` | `musl-gcc`/`musl-clang` (Linux musl) |
| `custom` | `path:<dir>`, `plugin:<name>` | explicit tools or plugin manifest |

```sh
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --link --toolchain zig
wasmrustwasm build-native app.zip -o out --target x86_64-pc-windows-gnu \
  --link --toolchain auto
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --toolchain plugin:mein-cc --toolchain-dir ./toolchains
```

- `--toolchain auto` first uses a managed cache installation, then
  `PATH` (`zig`), then `host-clang`.
- `--offline` prevents any download; if the toolchain is missing, a clear
  message with an install hint appears.
- `--toolchain-dir <dir>` is the highest resolution level; it can contain a
  `zig`/`clang`/`cc` or a plugin manifest.
- `native.rs` remains unchanged: the toolchain wrapper puts temporary
  `zig`/`clang`/`cc`/`ar` shims in front of the `PATH` and calls the existing
  native build.
- Rust triples are mapped internally to Zig triples
  (`x86_64-unknown-linux-musl` → `x86_64-linux-musl`,
  `aarch64-apple-darwin` → `aarch64-macos`, …). For `mingw`/`musl-gcc`,
  `-target` is removed for the GCC wrapper (the target comes from the wrapper).
- `x86_64-pc-windows-gnu` is the tested Windows cross path (`.dll`/`.exe`).
  MSVC targets need the Windows SDK/CRT; Zig 0.13 can abort there without the
  SDK with `unsupported linker arg`/missing CRT libs — this is documented as a
  skip, not as success.

### Cache, security, manifest

- Cache: `~/.cache/wasmrustwasm/toolchains` (or `--cache-dir` /
  `WASMRUST_TOOLCHAIN_CACHE`); `WASMRUST_TOOLCHAIN_DIR` and an existing
  project `.wasmrust/toolchains/` are fallbacks.
- Archive verification: `sha256` + `bytes` from `toolchains/<kind>.json`; on
  mismatch, it is **not** unpacked.
- Unpacking: no absolute paths, no `..`, no backslashes, no
  symlinks, limits for entries/size; ZIP and tar.xz archives.
- No binary files in the repo; only manifests/checksums. Downloads only
  explicitly (not in standard tests).
- `build-native` writes provider/version into `<name>.native.json`:
  ```json
  "toolchain": {"provider":"zig","kind":"zig","version":"0.13.0",
                "host":"darwin-aarch64","source":"managed-cache",
                "license":"MIT","managed":true}
  ```
- `scripts/platform_matrix.mjs` extends `compat/j4-platform.json` with
  `toolchains.manifest` (version/license/hosts), `installed`, and `provider`;
  per target, the shared and link artifact are checked (magic/bytes).
- System providers (`host-clang`, `mingw`, `musl-gcc`) are documented in
  `toolchains/system-providers.json` as PATH-only; missing = clear message/skip.
- Windows host shims are generated as `.cmd`; not executable on macOS/Linux.
  The tested PE path is Windows GNU via Zig.

### Tests

```sh
cargo +1.100.0 test -p wasmrustwasm --test toolchain
node scripts/fetch_toolchain.mjs --help
```

The standard tests use fake providers (local shell scripts), offline cache,
`--from-file`, and check checksum errors, path traversal, symlink rejection,
as well as cross-shared/link without network. A real `zig` download is only a
manual/opt-in step.

## Host ABI (D4 prototype)

`hostabi/` is a host-side prototype for the D4 APIs (`fs`, `path`,
`time`, `env`, `io`) including VFS/OPFS/Node adapters, the capability model,
and ABI v1. It is **not** part of the compiler/glue path; `build`, `run`, and
`build-native` continue to use the existing builtins/VFS. The prototype lives
in the mainline repository, is internal, and is **not part of this public
snapshot**.

- Tests: `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` shows FS/clock/env/IO/ABI including the
  file handle (both internal).
- ABI v1: `wasmrust.*` imports or HostEnv block in memory (pointer 1016),
  stable error codes, default-deny capabilities (`clock`, `env`, `args`,
  `cwd`, `fs`, `stdio`).
- Paths are POSIX/UTF-8 and confined to the VFS; env only via allowlist (no
  `process.env` mirroring); clock deterministic (fixed default).
- `fs_roundtrip` runs as an E2E test across the memory, Node, fake OPFS, and
  import ABI paths; path/duration/SystemTime/env are aligned with the D6 cases.
- **File/handle ABI v1:** complete on the host side (`file_open/read/write/seek/
  tell/flush/close`, `FileTable` from fd 3, flags read/write/append/truncate/
  create/create_new, max. 64 handles, 128 MiB per file, mode deny,
  default deny without `fs`). Handles run via `file_*` imports and are
  not part of the HostEnv block; memory-mode handles are ABI 2.
- **Core integration open:** `std::path`/`std::time`/`std::env` are still
  missing (D6; in this environment 32 red oracle cases, 1 extension). The order of
  integration: 1. map `std::fs`/`std::path` onto the same builtins,
  including `use std::fs`; 2. migrate `fs` signatures to `io::Result<…>`;
  3. `Path`/`PathBuf`/`Duration`/`Instant`/`SystemTime`/`io::Error` as
  core types; 4. `match f() { Ok(..), Err(..) }` or `if let` for
  D4 cases; 5. glue `HostRuntime` from `[capabilities]` and
  `createHostImports`/`writeHostEnv`; 6. core handle type and
  `std::fs::File`/`OpenOptions` onto `file_*`; 7. native
  libc binding with the same error codes.
  Full table: `hostabi/INTEGRATION.md` (internal); details:
  `hostabi/REPORT.md`, `hostabi/API-MATRIX.md`, `hostabi/ABI.md` (all internal).

### File/handle ABI v1 (host side)

| Aspect | Status v1 |
|---|---|
| Imports | `file_open`, `file_read`, `file_write`, `file_seek`, `file_tell`, `file_flush`, `file_close` |
| Table | `FileTable` from fd 3, max. **64 handles** per runtime |
| Flags/mode | read/write/append/truncate/create/create_new; mode deny per handle |
| Limits | **128 MiB** per file when writing; invalid/closed handles are errors |
| Capability | default deny without an `fs` grant; no implicit host filesystem view |
| Persistence | memory, Node, and fake OPFS adapters; flush/close/reopen tested |
| Open (core) | handle type, `std::fs::File`/`OpenOptions`, memory-mode handles (ABI 2) |

The handle ABI runs via the `file_*` imports and not via the
HostEnv block; the integration checklist names the necessary core steps
(`hostabi/INTEGRATION.md`, internal).

## Signing / notarization (scaffold)

```sh
node scripts/native_sign.mjs --path out/<name>.app --dry-run
node scripts/native_sign.mjs --path out/<name>.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

- Without an owner identity, the artifact remains unsigned; the
  report documents `signed:false`.
- Without an owner notary profile, it is not notarized.
- `--dry-run` only shows the commands.
- Report: `compat/e6-signing.json` (target, status, checks, notes).
- `scripts/release.sh` copies `compat/e6-signing.json` into the release.

`release.sh` additionally creates `ATTESTATION.json` with `signed:false` and a
rationale as long as no certificates/Apple ID are available.

## Platform matrix

```sh
cargo +1.100.0 build --workspace
node scripts/platform_matrix.mjs
```

Checks per target:

1. `build-native --target` succeeds,
2. object magic/machine (ELF/COFF/Mach-O),
3. static archive present and `!<arch>` magic,
4. package manifest complete (`object`, `static`, `target`),
5. shared library status (zig present → `.so`/`.dll`/`.dylib`, otherwise skip),
6. cross-link status (zig present/missing).

Report: `compat/j4-platform.json` with `counts.ok/fail/skip` as well as
`counts.sharedOk/sharedSkip/linkOk/linkSkip` and `toolchains`.

## Tests

```sh
cargo +1.100.0 test -p backend-c
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential
cargo +1.100.0 test -p wasmrustwasm --test e2e
cargo +1.100.0 test -p wasmrustwasm --test t3_native
node scripts/native_c_agent.mjs            # self-test run(5)=6
node scripts/native_c_agent.mjs <cli> <zip> <out> --main-run run --arg 5 --expect 6
node scripts/native_c_agent.mjs <cli> <zip> <out> --target x86_64-unknown-linux-musl
# Agent limits (B4): timeout and ZIP size
node scripts/native_c_agent.mjs <cli> <zip> <out> --timeout-ms 30000 --max-zip-bytes 104857600
node scripts/native_sign.mjs --path <app> --dry-run
node scripts/native_repro.mjs
```

Covered artifact tests (`e2e_build_native*`):

- `.c`, `.o`, `.dylib`/`.so`, `.a`/`.lib`, binary, macOS `.app` (start with
  `5` → `6`), manifest hashes,
- static and shared library linkable (`-L<out> -l<name>` → `run(5)=6`),
- two runs byte-identical (host + Linux/Windows/macOS cross),
- cross-shared/link without `zig`: error code + `skips` in the manifest.

## Limits

- Native is the C backend's **subset**, not all of Rust.
- Cross-**shared**/cross-**linking** depends on `zig`; objects, archives, and
  manifests are independent of it. With managed Zig 0.13.0,
  **7/9** targets build shared+link; the two MSVC targets remain documented
  skips without a Windows SDK. On hosts without Zig, all cross-shared/link
  steps are skips, not successes.
- `.dll`/MSVC `.lib` host tests need Windows/MSVC; on macOS,
  COFF objects/archives and (with zig) `.dll` are produced, but not executed.
  `x86_64-pc-windows-gnu` is additionally in the matrix (COFF, mingw link via
  zig).
- Reproducibility applies to the same target-path filename; different
  output names change the host linker's ad-hoc signature/install names.
- Codesign/notary need certificates/Apple ID; the scaffold runs without them.
- No LLVM optimization parity; correctness before performance.

## Troubleshooting

| Symptom | Cause/solution |
|---|---|
| `unknown target` | clang target not supported; check the matrix skip |
| `zig nicht gefunden` | `--link`/`--shared` without zig; object/archive/manifest still usable |
| `cross-shared: 'zig' nicht gefunden (skip)` | expected skip on hosts without zig; `skips` in the manifest |
| `statische bibliothek (cross)` | `llvm-ar`/`ar` missing; install a toolchain |
| `codesign` fails | identity/certificate missing; use `--dry-run` |
| `notarytool` missing | install Xcode command line tools |
| `.app` macOS only | `--app` clearly rejected on other hosts |
| Manifest hashes differ | different filenames/targets; use `native_repro.mjs` |

## Release/CI

- `node scripts/ci/release.mjs --out release` calls `native_repro.mjs` and
  `scripts/release.sh`, adds native demo assets (`native/`), the
  toolchain add-on/cross asset manifest (`TOOLCHAIN-ADDON.json`/`ASSETS.json`),
  SBOM/provenance/licenses, signing preflight/dry run (`SIGNING.json`), and
  the `j6`/`i4` reports. (The `release/` output directory is internal build
  output and not part of this public snapshot.)
- `node scripts/ci/repro.mjs` builds the release tree twice and compares
  all SHA256 plus the portable hash; `node scripts/ci/verify.mjs` checks release +
  matrix + repro + assets. `node scripts/ci/ci_local.mjs --linux` runs the
  workflow steps locally on macOS and in the Linux container.
- CI: `.github/workflows/ci.yml` (macOS/Linux/Windows, pinned toolchains)
  and `release.yml` (tag/manual, publish opt-in). Windows builds the COFF smoke;
  cross-shared/link is available with `zig`, for Windows MSVC the
  `zig` linker may reject `/EXPORT:` and is then documented as a skip.
- Signing: `scripts/ci/sign.mjs` (macOS `codesign`/`notarytool`, Windows
  `signtool`) is a dry run and writes `signed:false`; `sign_preflight.mjs`
  checks the owner env only for names/format. Real certificates only via
  owner env.
- The security suite (`node security/run_security.mjs --strict`, internal) also
  covers `build-native` paths, ZIP/manifest inputs, and the build server;
  as of v2.613: **480 cases / 471 PASS / 0 FINDING / 9 INFO**.
- Details: `docs/ci.md`, owner checklist: `docs/release-handoff.md`.
