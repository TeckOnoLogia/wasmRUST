# NEXT-WEEK — public weekly plan

**As of:** 2026-12-04 (v2.613)
**Planning week:** 2026-12-07 – 2026-12-11
**Next update:** Friday, 2026-12-11 (before the public snapshot)

This document is the public work plan. It is updated **every Friday before
the upload**. The order is a priority list, not a guarantee: if a gate turns
red or a blocker appears, the week may be reordered.

## 1. Summary

| Metric | As of 2026-12-04 |
|---|---|
| Version | v2.613 |
| Compiler tests | **701** |
| Oracle | **276** = 212 green / 0 red / 32 rejected / 32 extension |
| Prep (C9/C10/C3/D4/P7) | **290** = 122 green / 150 red / 17 rejected |
| Corpus | **469/469** |
| Apps | **50/50** |
| Security | **480/471 PASS, 0 FINDING, 9 INFO** |
| Fixpoint | **19,568,935 B / 53.16 s** (`c2 == c3`) |
| Internal goal metric | **29.4% done-only / 63.0% weighted** |

**Summary:** T0/T1 are production-usable, T2 is a broad subset, and
self-hosting plus the browser builder work. The largest gaps are **C9
unsafe/FFI**, **D4 IO/networking**, **D7 async**, **C10 drop remainder**, and
**C3 trait objects**. Oracle red cases are down to **0**; 32 cases are
intentionally rejected and 32 are extension/edge cases (many `d7-future`).

## 2. Goals for this week (tentative)

| Prio | Area | Goal | Done when … |
|---:|---|---|---|
| 1 | **D7 async** | Turn `d7-future` extensions into viable features | at least 2–3 extension cases green; async closure/struct return/executor limits documented; keep 0 red oracle cases |
| 2 | **C9 unsafe/pointers** | Start pointer syntax + `unsafe` block subset | first Prep C9 cases green; clear limits for raw pointers/FFI |
| 3 | **D4 IO/FS** | Bring the hostabi file/handle ABI into the core path | `File`/`OpenOptions`/`fs::read`/`write` E2E; first Prep D4 cases green |
| 4 | **C10/C3** | Drop edge cases + trait-object dispatch | Prep C10/C3 net ≥ +10 green; no regressions |
| 5 | **C7/C12** | Last C7 red case + rejected C12 attributes | oracle C7 100% green or clearly rejected; C12 limits documented |
| 6 | **Kernel remainder** | `String::parse`, `entry` default deref, push performance | candidates from `WEITER.md` (internal) green; bench not worse |
| 7 | **Friday release** | Update snapshot, verify, publish as pre-release | `gate.sh --full` green, fixpoint, dist, `NEXT-WEEK.md` updated |

## 3. Concrete work packages

### 3.1 D7 async (highest oracle yield)
- Go through the remaining cases in `oracle/cases/d7-future/` (internal).
- Focus: `async` closures, async struct returns, `await` limits,
  `join!`/ready-future combinations.
- Goal: document real executor/`spawn` limits cleanly instead of silently
  compiling them incorrectly.

### 3.2 C9 unsafe/pointers
- Check `unsafe` blocks, raw-pointer syntax, and simple pointer reads/writes
  as a subset.
- Use the Prep C9 cases (currently 2/65 green) as a guide; start with cases
  that have clear semantics and no FFI dependency.
- No `build.rs`/proc-macro expansion (remains T4).

### 3.3 D4 IO/FS
- Integrate the internal `hostabi/` prototype (FileTable, `file_*`,
  VFS/OPFS/Node) into the compiler/glue path.
- `std::fs::File`/`OpenOptions` subset, `read`/`write`/`seek`/`flush`,
  error mapping.
- Use Prep D4 (18/59 green) as a checklist; networking/threads remain out of
  scope for now.

### 3.4 C10/C3
- C10: callee arg drops/tail-before-drop remainder, drop glue in nested
  fields/Vecs.
- C3: trait objects/`dyn` dispatch, default methods, associated types.
- Use Prep C10/C3 as a progress measure; no silent miscompiles.

### 3.5 Kernel remainder and docs
- `String::parse`, `entry` default deref, push/String growth remainder.
- Change `goal.md` status cells (internal) only with evidence (compat matrix).
- Update `NEXT-WEEK.md` and `docs/releases.md` every week.

## 4. Gates and definition of done

Every week must satisfy the following before the upload:

```sh
cargo +1.100.0 build --workspace          # 0 warnings
./scripts/gate.sh --full                  # GATE OK
./scripts/corpus.sh --report               # corpus PASS
cargo +1.100.0 test -p compiler --test selfhost -- --ignored
# fixpoint c2 == c3 byte-identical
./scripts/dist.sh
./scripts/public_sync.sh                   # staging, no push
```

The push remains an **owner decision** (manual, as a pre-release).

## 5. Open decisions and blockers

- **Signing/notarization:** certificates/Apple ID are missing; native
  artifacts are unsigned. Owner env and process are described below.
- **Toolchains:** MSVC/Windows SDK and Zig cross-link are partly
  skipped/optional; not a hard blocker for the WASM core.
- **T4:** `build.rs`, proc macros, and native link dependencies remain
  rejected in the 1.0 contract.
- **`goal-fast-track.md`:** does not exist in the repository; if it defines
  additional scope, it must be provided before planning.
- **String growth:** stage 1 (local Strings) is amortized; fields/Vec/
  `&mut`/returns can still be O(n²).

## 6. Handover (for a successor)

If someone else takes over:

1. Read `WEITER.md` §0 (latest pause state), `STAND.md`, and this file
   (internal handover docs, not part of this public snapshot).
2. `docs/README.md` → architecture, testing, subset; `SELFHOST_STYLE.md` for
   the subset (internal).
3. Start with `./scripts/gate.sh --quick`; create a snapshot of the hot files
   before changes.
4. Per increment: small feature + regression/oracle + `gate --quick`;
   `gate --full` + fixpoint only per batch.
5. Every week: update `NEXT-WEEK.md`, then the Friday snapshot.

### 6.1 Organizational secret names (names only, no values)

These names are **not secrets**; they are organizational/env names for the
release owner. Values live exclusively in the owner environment, never in the
repository.

| Name | Purpose |
|---|---|
| `MACOS_CERT_P12_BASE64` | macOS Developer ID certificate (base64) |
| `MACOS_CERT_PASSWORD` | password for the `.p12` |
| `MACOS_IDENTITY` | codesign identity |
| `NOTARY_PROFILE` | keychain profile for `notarytool` |
| `NOTARY_APPLE_ID` | Apple ID for notarization |
| `NOTARY_TEAM_ID` | Apple team ID |
| `NOTARY_PASSWORD` | app-specific notary password |
| `WINDOWS_CERT_PFX_BASE64` | Windows code-signing certificate (base64) |
| `WINDOWS_CERT_PASSWORD` | password for the `.pfx` |
| `WINDOWS_CERT_SHA1` | certificate thumbprint for `signtool` |

**Not in the public repo:** secret values, tokens, private keys. The public
reports do not contain these names; they appear only in this handover
overview.

## 7. Next update

**Friday, 2026-12-11:** record the week's results, set goals for
2026-12-14 – 2026-12-18, verify the snapshot, and publish it as a
pre-release.
