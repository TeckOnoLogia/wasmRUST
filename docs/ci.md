# CI und Release — Matrix, Reproduzierbarkeit, SBOM, Signierung

Stand: 04.12.2026 (**v2.613**, Release-Runde 2, Helper-Runden 13/14).
Dieses Dokument beschreibt die Release-Infrastruktur. Der Compiler-Kern und die Native-Skripte
(`scripts/release.sh`, `scripts/release_verify.mjs`, `scripts/native_sign.mjs`)
bleiben unverändert; die Release-Skripte rufen sie nur auf.

## Workflows

| Datei | Trigger | Inhalt |
|---|---|---|
| `.github/workflows/ci.yml` | Push/PR/`workflow_dispatch` | Matrix macOS ARM64, Linux x86_64, Windows x86_64; Build, Tests, C-Backend, Native-Repro/-Matrix, Workflow-Validierung; separater `release-selftest`-Job |
| `.github/workflows/release.yml` | Tags `v*`, `workflow_dispatch` | Versionsprüfung, Release-Bau je Plattform, `release/`-Artefakte inkl. Toolchain-/Cross-Assets, `j6`/`i4`-Reports, optionaler GitHub-Release-Upload (nur Owner, `publish=true`) |

Zusätzlich prüft der Linux-Job die lokale Workflow-Parität
(`scripts/ci/ci_local.mjs --profile parity`) und der `release-selftest`-Job den
Signier-Preflight. Der Release-Job schreibt nach `verify.mjs` die
`j6`/`i4`-Konsistenzreports. Linux-Jobs installieren vor den Tests
`musl-dev`/`musl-tools` und einen clang-Wrapper für
`--target=*musl` (`scripts/ci/setup_linux.sh`), damit die Cross-Objekte
auf dem Runner bauen.

Gepinnte Toolchains (in beiden Workflows als `env`):

- `RUST_TOOLCHAIN: "1.100.0"` (rustc/cargo, Ziel `wasm32-unknown-unknown`),
- `NODE_VERSION: "22.23.1"`,
- `PYTHON_VERSION: "3.12.7"` (nur für `scripts/release.sh`),
- `SOURCE_DATE_EPOCH: "1796083200"` (2026-12-01T00:00:00Z).

Actions sind auf feste Tags gepinnt (`actions/checkout@v4`,
`actions/setup-node@v4`, `actions/setup-python@v5`,
`actions/upload-artifact@v4`, `actions/download-artifact@v4`,
`dtolnay/rust-toolchain@1.100.0`). Es gibt **keine** `secrets.*`-Referenzen
und keinen `pull_request_target`-Trigger. `permissions` ist top-level
`contents: read`; `contents: write` nur im `publish`-Job.

## Lokale Befehle

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

# 1) Workflows prüfen (YAML + Pins + keine Secrets)
node scripts/ci/workflow_check.mjs

# 2) Zwei vollständige Release-Läufe vergleichen (REL-2)
node scripts/ci/repro.mjs

# 2b) optional mit compiler.wasm aus dem Selfhost-Test
node scripts/ci/compiler_wasm.mjs
node scripts/ci/repro.mjs --with-compiler

# 3) Ein Release bauen (release.sh + native-assets + SBOM + Signier-Dry-Run)
node scripts/ci/release.mjs --out release
node scripts/ci/release.mjs --out release --with-compiler

# 4) Release verifizieren (ruft release_verify.mjs auf)
node scripts/ci/verify.mjs --release release

# 5) Alles zusammen (CI-Job release-selftest)
node scripts/ci/selftest.mjs
node scripts/ci/selftest.mjs --with-compiler

# 6) Workflows lokal real ausfuehren (REL-9)
node scripts/ci/ci_local.mjs --profile parity      # nur Paritaet/Workflow-Check
node scripts/ci/ci_local.mjs --profile quick       # Host: Build + Compiler-Tests
node scripts/ci/ci_local.mjs --profile release --linux --skip-selftest
                                                   # Host + Linux-Container

# 7) Cross-Platform-/Toolchain-Repro (REL-10)
node scripts/ci/repro_platform.mjs --from release --label host \
  --out compat/rel-platform-host.json
node scripts/ci/repro_platform.mjs \
  --compare compat/rel-platform-host.json,compat/rel-platform-linux.json

# 8) Signier-Preflight ohne Secrets (REL-11)
node scripts/ci/sign_preflight.mjs
node scripts/ci/sign_preflight.mjs --simulate   # nur Format-/Ablauftest

# 9) Release-Assets + j6/i4-Reports (REL-12/14)
node scripts/ci/release_assets.mjs --release release --write
node scripts/ci/release_reports.mjs --release release
```

`ci_local.mjs` spiegelt die `run:`-Kommandos aus `ci.yml`/`release.yml` und
prüft zusätzlich die Workflow-Parität. Der Linux-Lauf nutzt
`scripts/ci/Dockerfile.ci` (rustc/cargo 1.100.0, Node 22, clang, binutils,
python3, ruby) und ein eigenes Quellverzeichnis unter `.ci/linux-src`; der
Host-`target/`-Ordner wird nicht vermischt. Das Image installiert
`musl-dev` plus `musl-dev:amd64` (Multiarch); ein kleiner `clang`-Wrapper
ergänzt für `--target=*musl` den passenden `-isystem`-Pfad. Damit bauen
x86_64- und aarch64-musl-Cross-Objekte auch auf einem ARM64-Host. Die
Linux-Berichte werden als `compat/*-linux.json` neben den Host-Berichten
abgelegt; die Host-Berichte bleiben unverändert.

Erwartete Kurzausgaben (lokaler Stand 02.12.2026):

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

## Release-Inhalt

`node scripts/ci/release.mjs --out release` erzeugt:

| Pfad | Quelle | Zweck |
|---|---|---|
| `compiler.wasm` | `scripts/ci/compiler_wasm.mjs` → `release.sh` | Compiler-Paket (ca. 16,85 MB, Selfhost) |
| `manifest.json`, `SBOM.json`, `SHA256SUMS`, `CHECKSUMS.txt`, `ATTESTATION.json`, `LICENSE` | `release.sh` | Basis-Release (unverändert) |
| `native/…/demo.native.json` | `scripts/ci/native_assets.mjs` | Host- und Cross-Objekte/-Archive als Demo-Paket |
| `native/index.json` | `native_assets.mjs` | Status je Ziel, `run(5)=6` |
| `SBOM.cdx.json` | `scripts/ci/sbom.mjs` | CycloneDX 1.5, 55 Komponenten (inkl. Toolchain-Addon) |
| `PROVENANCE.json` | `sbom.mjs` | Quell-Digest, Toolchain, Cargo.lock, Repro-Status |
| `LICENSES.md` | `sbom.mjs` | Lizenzübersicht (Workspace + Runtime-Closure + Tools) |
| `SIGNING.json` | `scripts/ci/sign.mjs` | Signier-Scaffold inkl. Owner-Env-Status, `signed:false` |
| `SIGNING-PREFLIGHT.json` | `scripts/ci/sign_preflight.mjs` | Env-Namen/Format/Ready, keine Secrets |
| `TOOLCHAIN-ADDON.json` | `scripts/ci/release_assets.mjs` | Zig-Manifest/Pruefsummen, keine Binaerdateien |
| `ASSETS.json` | `scripts/ci/release_assets.mjs` | Native-/Cross-Targets, Artefaktzahlen, `ok` |
| `RELEASE.json` | `release.mjs` | Version, Toolchain-/Asset-Status, Dateiliste, Checks |
| `CI-CHECKSUMS.txt` | `release.mjs` | SHA256 über **alle** Release-Dateien |

Cross-/Toolchain-Tests: **11/11**. `compiler.wasm` wird nur mit
`--with-compiler` (oder vorhandener Datei) aufgenommen; der Selfhost-Test
schreibt `target/wasmrustwasm/compiler.wasm`.
`dist/` wird weiterhin zentral mit `./scripts/dist.sh` gebaut und ist nicht
Teil dieses Verzeichnisses; `verify.mjs` prüft es, falls vorhanden.

## Reproduzierbarkeit

`scripts/ci/repro.mjs`:

1. führt `native_repro.mjs` aus (5 Ziele, 21 Artefakte),
2. baut den kompletten Release-Baum zweimal in temporäre Verzeichnisse
   (optional mit `--with-compiler` inkl. 16,8-MB-`compiler.wasm`),
3. vergleicht **jede** Datei per SHA256 und den Baum-Hash,
4. ruft `verify.mjs` auf und schreibt `compat/rel-repro.json`.

Determinismus:

- `SOURCE_DATE_EPOCH` wird für alle Kindprozesse gesetzt,
- `scripts/release.sh` schreibt nur Tagesdatum (beide Läufe am selben Tag),
- SBOM-Zeitstempel und -Seriennummer kommen aus `SOURCE_DATE_EPOCH` bzw. dem
  Quell-Digest,
- native Artefakte: `ZERO_AR_DATE`, COFF-`TimeDateStamp=0`,
  macOS-`install_name=@rpath`,
- Release-ZIPs (`zip_asset.mjs`) sind Store-only ohne Zeitstempel,
- `compat/rel-repro.json` enthält zusätzlich `platform`, `toolchainAddon` und
  einen **portable-Hash** (compiler.wasm + Cross-Native + Lizenzen + Reports,
  ohne `native/host/**` und Tagesdatum-Dateien).

Cross-Platform (REL-10):

```sh
node scripts/ci/repro_platform.mjs --from release --label host \
  --out compat/rel-platform-host.json
# im Linux-Container:
node scripts/ci/repro_platform.mjs --from release --label linux \
  --out compat/rel-platform-linux.json
node scripts/ci/repro_platform.mjs \
  --compare compat/rel-platform-host.json,compat/rel-platform-linux.json
```

Ergebnis: `compat/rel-repro-platform.json` mit Quell-Digest, compiler.wasm,
Toolchain-Addon und jeder portable-Datei. Der **Core** (compiler.wasm,
Lizenzen, Addon-Manifest, Reports) muss identisch sein; Cross-Native-Objekte
können bei unterschiedlichen Host-Clang-Versionen abweichen und werden
separat als Differenz ausgewiesen. Der Toolchain-Addon-Vergleich bindet
`toolchains/zig.json` per SHA256 und Host-Archiv.

Bekannte Grenze: `release.sh` verwendet `datetime.date.today()`; ein
Mitternachtswechsel zwischen beiden Läufen würde `manifest.json` /
`ATTESTATION.json` unterscheiden. CI-Läufe liegen Sekunden auseinander.

## SBOM und Provenienz

`scripts/ci/sbom.mjs` liest `cargo metadata --offline --locked` und bildet die
Runtime-/Build-Closure (dev-Dependencies sind ausgeschlossen). Lizenzen kommen
aus den Cargo-Metadaten; fehlt eine, schlägt der Lauf fehl (`NOASSERTION` wäre
sichtbar). Der Quell-Digest bindet `Cargo.toml`, `Cargo.lock`, `VERSION`,
`LICENSE`, `crates/**` (Rust/Cargo), die Release-/Native-Skripte,
`scripts/ci/**` und `.github/workflows/**`.

Seit Runde 2 enthält die CycloneDX-SBOM zusätzlich:

- das **Toolchain-Addon** `zig@0.13.0` (MIT, `scope: optional`) mit
  Manifest-SHA256, Host-/Target-Zahl und `binaryIncluded:false`,
- die **Werkzeuge** rustc/cargo/node/clang/python3/zig in `metadata.tools`,
- `wasmrust:toolchain-addon*`-/`wasmrust:asset-targets`-Properties,
- `PROVENANCE.json` mit `toolchainAddon` und `assets` (Native-/Cross-Zahlen),

`LICENSES.md` nennt das Addon separat. `compat/rel-sbom.json` weist
**55 Komponenten** (7 Workspace + 47 Third-Party + 1 Addon), **0 unbekannte
Lizenzen** aus; das sind **55/0** im Sinne der Release-Checkliste (58 Pakete
inklusive der 3 ausgeschlossenen Dev-Dependencies). Lizenztexte für
musl/MinGW werden nicht gebündelt; die Toolchain-Archive selbst bleiben im
Cache (nicht im Repo).

## Security-/Robustheits-Suite

Die Sicherheitsmatrix ist ein eigener Lauf gegen die gebaute CLI (kein
Release-Skript):

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build -p wasmrustwasm
node security/run_security.mjs              # schreibt compat/security-report.json
node security/run_security.mjs --strict     # Exit 1 bei Findings/Harness-Fehlern
node security/run_security.mjs --area cli --filter <id> --keep
```

Stand v2.613: **480 Fälle · 471 PASS · 0 FINDING · 9 INFO**,
`--strict` grün. Bereiche: ZIP/Pfad 25, Limits 9, Manifest/Vendor 28,
Parser 6, Build-Server 7, CLI 42, Bounds 33, New-Paths 30, Fuzz 250,
Apps 50. Die 9 INFO sind Härtungsbeobachtungen, keine Findings.

**F12 (`[glue] name`) ist behoben:** Die zentrale Validierung in
`crates/backend/src/config.rs` akzeptiert nur `[A-Za-z0-9_-]`, max. 128
Zeichen und keine Pfadanteile; der Selfhost-Treiber
(`scripts/selfhost_build.mjs`) prüft dasselbe Muster. Damit sind die fünf
früheren F12-Belege (Path-Traversal, Output-ZIP-Slip, JS/HTML-Injection)
geschlossen. Details: `security/REPORT.md`.

## Signierung (Scaffold)

`scripts/ci/sign.mjs` scannt `release/` nach `.app`, `.dylib`, `.so`, `.dll`,
`.exe` und schreibt `SIGNING.json`:

- macOS: `codesign`/`notarytool` als Dry-Run, Identität/Profil nur per
  Owner-Env (Namen intern),
- Windows: `signtool`-Kommando als Platzhalter, Zertifikat nur per Owner-Env (Namen intern),
- Linux-`.so`: `not-required` (nicht im 1.0-Scope),
- ohne Zertifikate: `signed:false` + Begründung, Exit 0,
- `--execute` verlangt echte Identitäten und ist nicht Teil der CI.

Secrets stehen nie im Repo; der Report enthält nur `<identity>`/
`<thumbprint>`-Platzhalter. Details: `docs/release-handoff.md`.

`scripts/ci/sign_preflight.mjs` prüft vor dem Release **nur Namen/Format** der
Owner-Env (base64/DER-Header, Apple-ID, Team-ID, 40-Hex-Thumbprint) und
schreibt `compat/rel-signing-env.json` (plus `SIGNING-PREFLIGHT.json` im
Release). Es gibt keine Werte aus; `secretsInReport:false`. Ohne Owner-Env ist
`ready.{macos,notary,windows}=false` erwartet, der Lauf bleibt grün
(`signed:false`). `--simulate` testet den Ablauf mit Platzhaltern (keine echten
Zertifikate).

`release.mjs` ruft den Preflight vor `sign.mjs` auf; `RELEASE.json` und
`SIGNING.json` enthalten den Ready-Status, aber keine Secrets. Die exakten
Codesign-/Notary-/Stapler-/signtool-Kommandos stehen im Preflight-Report und in
`docs/release-handoff.md`.

## Grenzen

- **Cross-Shared/-Link** braucht eine Toolchain. Mit dem verwalteten
  Zig-Addon **0.13.0** baut die Matrix **7/9** Ziele als Shared+Link; die
  zwei MSVC-Ziele bleiben ohne Windows-SDK dokumentierte Skips. Ohne
  Managed Zig/`PATH`-Zig bleiben die Schritte `skip (zig fehlt)`; Objekte,
  Archive und Manifeste werden weiterhin gebaut.
- **Windows-Signierung** ist nur auf Windows mit Zertifikat ausführbar; der
  Dry-Run ist plattformunabhängig. Ein lokaler Windows-Runner ist in dieser
  Kopie nicht vorhanden; der Workflow `windows-2022` ist vorbereitet.
- **Codesign/Notary** brauchen Apple-Zertifikat + Apple-ID (Owner); ohne
  Secrets bleibt es beim Dry-Run (`signed:false`).
- **Cross-Native-Bytegleichheit** über Hosts ist nur bei gleicher
  Clang-Version garantiert; der portable-Hash trennt Core und Cross-Native.
- **`dist/`** und der Fixpoint bleiben zentral; die Release-CI prüft
  vorhandene `dist/`-Hashes, baut sie aber nicht.
- Kein GitHub-Remote in dieser Kopie; der Owner pusht am Freitag.

## Troubleshooting

| Symptom | Ursache/Lösung |
|---|---|
| `ruby fehlt` in `workflow_check.mjs` | YAML-Parser wird benötigt; auf Ubuntu/macOS vorhanden, `--allow-missing-ruby` nur für Regex-Fallback |
| `SBOM: cargo metadata fehlgeschlagen` | Abhängigkeiten nicht im Cache; `cargo fetch --locked` (Netz) oder `--offline`-Cache füllen |
| `repro: release.sh fehlgeschlagen` | `python3`/`bash` fehlt; Windows braucht den `python3`-Shim aus `release.yml` |
| `REL-2 ABWEICHUNG` | Zeitstempel/absolute Pfade in einem Artefakt; `compat/rel-repro.json` nennt die Datei |
| `REL-4 execute ohne Zertifikate` | `--execute` ohne Owner-Env; Dry-Run nutzen |
| `REL-9 linux skip (docker)` | Docker-Daemon starten (`colima start`) oder `--no-linux`; Windows bleibt skip |
| `REL-10 ABWEICHUNG` | `compat/rel-repro-platform.json` nennt Datei/Plattform; Cross-Native bei unterschiedlichem Clang erwartbar |
| `REL-12 native index fehlt` | `release.mjs` ohne `--skip-native-assets` laufen lassen; Toolchain-Addon allein erzeugt kein Cross-Paket |
| `REL-14 i4/verify false` | zuerst `verify.mjs` grün bekommen; `release_reports.mjs` liest `i4-release.json` |
