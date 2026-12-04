# scripts/ — Inventur

Kurze Übersicht aller Skripte. **Einbindung** sagt, ob das Skript in
`check_all.sh`/`gate.sh` läuft oder nur manuell/Dokumentation ist. Diese Datei
ist bei neuen Skripten mitzupflegen.

| Skript | Zweck | Einbindung |
|---|---|---|
| `arena_stage_probe.mjs` | Stufen-Messung `stage_parse`/`stage_check`/`stage_emit` (Guest-MiB) | `check_all.sh` |
| `browser_smoke.mjs` | Browser-Gate: Headless-Chrome, Budgets, Builder, Default-/Subpath-Layout, optional `--offline`/`--stress` | `check_all.sh` |
| `browser_smoke_cross.mjs` | Optionaler Firefox/WebKit-Smoke über Playwright | `p0_check.sh` |
| `budget_check.mjs` | J5-Budgets: Korpuszeit, Modulgröße, Determinismus → `compat/j5-budgets.json` | `check_all.sh` |
| `build_server.mjs` | HTTP-Build-Server (`/health`, `POST /build`, `/build-source`, `/build-native`, Cache/Quota) | Tests + manuell |
| `build_server_disk_cache_test.mjs` | Test des persistenten Disk-Caches | `check_all.sh` |
| `build_server_quota_test.mjs` | Test der Token-/IP-Tagesquota (429) | `check_all.sh` |
| `build_server_test.mjs` | Basistest Build-Server (Miss/Hit, Health, Capabilities) | `check_all.sh` |
| `build_worker.mjs` | Worker-Thread für `build_server.mjs` | intern (Worker-Konstruktor) |
| `builder_zip.mjs` | H5-Builder-Projekt als Store-ZIP exportieren/importieren + Roundtrip-Selbsttest | `check_all.sh` |
| `cargo_probe.mjs` | Cargo-Probe (Lockfile/Features/Toolchain) für `/probe` | intern + manuell |
| `cargo_probe_test.mjs` | Test `cargo_probe.mjs` | `check_all.sh` |
| `check_all.sh` | Vollständige Testmatrix (Build, Crates, E2E, C-Backend, Selfhost, Server, Agent) | `gate.sh --full` |
| `compare_rust100.sh` | rust100-Beispiele gegen rustc 1.100 vergleichen | manuell / `corpus.sh` |
| `compat_baseline.mjs` | Phase-0-Baseline prüfen und `compat/report.json` schreiben | manuell |
| `compat_baseline_test.mjs` | Test `compat_baseline.mjs` | `check_all.sh` |
| `corpus.sh` | Korpus-/Orakel-Läufe bündeln | manuell |
| `deps_matrix.mjs` | F2/F7: `dep:`-Features, target-spezifische Dependencies, Vendor-Fallback | `check_all.sh` |
| `dist.sh` | `dist/` erzeugen (Wasm + JS-Treiber + Hashes/BUILD-INFO) | Release/manuell |
| `fuzz_smoke.mjs` | I3: deterministische Fuzz-Mutationen über den CLI-Compiler | `check_all.sh` |
| `gate.sh` | Gate-Stufen `--quick`/`--full` | Einstiegspunkt |
| `j1_checklist.mjs` | J1: C1–C12-Checkliste auf Testsuiten abbilden → `compat/j1-checklist.json` | `check_all.sh` |
| `j2_std_report.mjs` | J2: Std-API-Report (belegt/fehlend) → `compat/j2-std-report.json` | `check_all.sh` |
| `memory_report.sh` | Speicher-/Modulgrößen-Report | manuell |
| `native_c_agent.mjs` | E1/E5/B4: `emit-c` + clang → Shared Library, statische Lib, Binary, Cross-Objekt/-Archiv, macOS-`.app`; Selbsttest ohne Argumente; Timeout/ZIP-Limit | `check_all.sh` + manuell |
| `native_repro.mjs` | N6: zwei Läufe (Host + Cross) → SHA-256-Vergleich, `compat/n6-native-repro.json` | `check_all.sh` + manuell |
| `native_sign.mjs` | E6: Codesign-/Notary-Scaffold (dry-run, `compat/e6-signing.json`) | manuell |
| `p0_check.sh` | Browser-P0: Speicher-Test + Standard/Offline/Stress + Cross + `summary` | wöchentlich |
| `builder_storage_test.mjs` | H5/H6: Versionen/Telemetrie ohne Browser (Grenzen, Pfad-/PII-Filter, keine Netz-APIs) → `compat/builder-storage.json` | `p0_check.sh` |
| `ci/workflow_check.mjs` | REL-1: Workflow-YAML, Pins, Matrix, keine Secrets → `compat/ci-workflows.json` | CI + manuell |
| `ci/repro.mjs` | REL-2: zwei Release-Bäume, SHA256-Vergleich → `compat/rel-repro.json` | CI + manuell |
| `ci/sbom.mjs` | REL-3: CycloneDX-SBOM, Provenienz, Lizenzen → `release/` | CI + manuell |
| `ci/sign.mjs` | REL-4: Codesign/Notary/Windows-Signatur als Dry-Run → `compat/rel-signing.json` | CI + manuell |
| `ci/compiler_wasm.mjs` | REL-5: `compiler.wasm` aus `selfhost_project_zip` | CI + manuell |
| `ci/native_assets.mjs` | REL-5: native Demo-Assets (Host + Cross) → `release/native/` | intern |
| `ci/release.mjs` | REL-5: Release-Orchestrierung | CI + manuell |
| `ci/verify.mjs` | REL-6: Release-/Matrix-/Repro-Verifikation → `compat/rel-verify.json` | CI + manuell |
| `ci/zip_asset.mjs` | REL-5: deterministische Release-ZIPs | Publish-Job |
| `ci/selftest.mjs` | REL-1/2/3/4/6: Gesamtlauf → `compat/rel-selftest.json` | CI + manuell |
| `ci/ci_local.mjs` | REL-9: Host-/Linux-CI real ausführen, Workflow-Parität → `compat/rel-ci.json` | CI + manuell |
| `ci/Dockerfile.ci` | REL-9: Linux-CI-Image (rust 1.100.0, Node 22, clang, python3, ruby, musl multiarch) | lokal/CI |
| `ci/setup_linux.sh` | REL-9: Linux-Runner musl-Header + clang-Wrapper | CI (Linux) |
| `ci/repro_platform.mjs` | REL-10: plattformübergreifender Portable-Hash → `compat/rel-repro-platform.json` | CI + manuell |
| `ci/sign_preflight.mjs` | REL-11: Owner-Env-Namen/Format ohne Secrets → `compat/rel-signing-env.json` | CI + manuell |
| `ci/release_assets.mjs` | REL-12: Toolchain-Addon + Cross-Assets → `release/ASSETS.json` | `release.mjs` |
| `ci/release_reports.mjs` | REL-14: `j6-release.json` + i4-Konsistenz → `compat/rel-consistency.json` | `release.mjs` |
| `platform_matrix.mjs` | J4/E3/E5: ELF/COFF/Mach-O-Objekte, statische Archive, Shared+Link (7/9, MSVC-Skip) und Manifeste für 9 Targets inkl. Toolchain-Provider/Version | `check_all.sh` |
| `public_sync.sh` | Öffentliches Staging (C + docs + dist, Sanitizer/PII/Frische-Guard) | Owner/Freitag |
| `release.sh` | J6: Release-Artefakte, SBOM, Hashes, Attestation, Manifest | Release |
| `release_verify.mjs` | Release-Manifest/Artefakte verifizieren (inkl. `n6-native-repro.json`, falls vorhanden) → `compat/i4-release.json` | `check_all.sh` |
| `rust_build_agent.mjs` | Kanonischer Rust-Agent (cargo → wasm32, cdylib-Patch, HTTP/CLI) | `check_all.sh` (Test) |
| `rust_build_agent_test.mjs` | Test `rust_build_agent.mjs` | `check_all.sh` |
| `rust_runner.mjs` | Browser-taugliche Runner-API (`createRunner`/`compile`/`run`) | Tests/Worker |
| `rust_runner.worker.mjs` | Web-Worker-Protokoll (`init`/`compile`/`run`/`eval`) | dynamisch aus `examples/web_runner/` |
| `rust_runner_cli.mjs` | Runner-CLI (Datei → ausführen) | manuell |
| `rust_runner_node.mjs` | Node-Backend des Runners | intern |
| `rust_runner_test.mjs` | Runner-Tests | manuell/`check_all.sh` |
| `selfhost_bootstrap.mjs` | Bootstrap-Lauf: `compiler.wasm` + Quelltext → Ausgabewasm | manuell |
| `selfhost_build.mjs` | Projekt (Verzeichnis/ZIP) → ZIP via `compiler.wasm` (inkl. Manifest/Glue) | Selfhost-Tests |
| `selfhost_compile.mjs` | Einzeldatei → `compiler.wasm` → Ausgabewasm | Selfhost-Tests |
| `selfhost_compile_worker.mjs` | Worker-Wrapper um `selfhost_compile.mjs` (Stack-Limit, Speicherreport) | intern |
| `selfhost_fixpoint.mjs` | Fixpoint `c2 == c3` (Worker, Messung) | `selfhost_fixpoint`-Test |
| `selfhost_lint.sh` | Lint der Selfhost-Stilregeln (`docs/development.md`) | manuell |
| `selfhost_pathdeps_test.mjs` | Pfad-Deps/Workspace-Parität Rust-Backend ↔ JS-Treiber | `check_all.sh` |
| `selfhost_worker.mjs` | Worker für `selfhost_build.mjs` | intern |
| `selfhost_zip.mjs` | Store-ZIP-Writer/Reader (inkl. ZIP64-Extra) | intern |
| `snapshot.sh` | Snapshot der heißen Compiler-Dateien vor einem Batch | manuell |
| `std_api_matrix.mjs` | Phase-0-Std-API-Matrix → `compat/std-api-matrix.json` | manuell |
| `std_api_matrix_test.mjs` | Test `std_api_matrix.mjs` | `check_all.sh` |
| `tauri_scaffold.mjs` | G1: Tauri-2-Projektgerüst erzeugen | `check_all.sh` |
| `fetch_toolchain.mjs` | Gepinnte Toolchain herunterladen/aus Cache installieren (SHA256, Offline, `--from-file`) | manuell/CI |
| `toolchains.mjs` | Toolchain-/Target-Inventur (Capabilities) | `check_all.sh` |
| `wasm_frames.mjs` | Wasm-Locals/Frames je Funktion analysieren | manuell |
| `wasm_vfs.mjs` | In-Memory-VFS für D4-`fs`-Tests | manuell |
