# Release-Handoff — Owner-Aufgaben, Secrets, Signierung

Stand: 04.12.2026 (**v2.613**, Release-Runde 2, Helper-Runden 13/14).
Dieses Dokument ist die Checkliste für den Owner/Freitagslauf. Es enthält
**keine Secrets**, nur Namen und Abläufe.

## Freitags-Upload (Owner)

Ziel: **möglichst jeden Freitag** ein öffentlicher Snapshot (Best Effort).
Vorher [`../NEXT-WEEK.md`](../NEXT-WEEK.md) aktualisieren.

1. `./scripts/gate.sh --full` (bei reinen Doku-Änderungen reicht `--quick`).
2. `./scripts/dist.sh` — `dist/` aus dem aktuellen Selfhost-Wasm bauen.
3. `./scripts/public_sync.sh --check` — Staging neu bauen + Browser-Smoke.
4. `../wasmRUST-public/README.md` und den Staging-Diff prüfen.
5. `./scripts/public_sync.sh --push` — committet, taggt
   `snapshot-JJJJ-MM-TT` und pusht.
6. GitHub-Release als **Pre-Release** markieren; `dist/`-ZIP +
   `SHA256SUMS` anhängen.

Kein automatischer Push; der Lauf bleibt beim Owner.

## Ist-Status

- CI-Workflows und Release-Skripte sind ohne Secrets lauffähig
  (`scripts/ci/selftest.mjs` grün); lokaler Host- und Linux-Container-Lauf
  dokumentiert (`compat/rel-ci.json`).
- Signierung ist **Scaffold**: `SIGNING.json`/`ATTESTATION.json` sagen
  `signed:false` mit Begründung. `SIGNING-PREFLIGHT.json` prüft Owner-Env nur
  auf Namen/Format.
- `compat/j4-platform.json`: 9/9 Objekte/Archive/Manifeste; mit Managed
  Zig **7/9 Shared+Link** (2 MSVC-Skip ohne Windows-SDK).
- Qualitätsstand R13/R14: **693 Tests**, Oracle **276** (212/0/32/32),
  Prep **290** (112/160/17), Apps **50/50**, Korpus **469/469**, cf **124**,
  Security **480/471/0/9**, Bounds **23/23** Orakelfälle grün;
  Differential **36/36**, Fuzz **335/360**, Bench **20/20**.
- Fixpoint **19.125.539 B / 42,14 s** (`c2==c3`), Selfhost `whole`
  **19.122.094 B**, Dist **19.127.633 B** (SHA `4aa5c480…`).
- `compat/n6-native-repro.json`: 5/5 Ziele, 21 Artefakte; Cross-/Toolchain-
  Tests **11/11**.
- Toolchain-Addon: `zig@0.13.0` (Manifest/Prüfsummen, keine Binärdateien);
  `release/TOOLCHAIN-ADDON.json` + `release/ASSETS.json`; Native 10/10,
  Cross 9/9, 36 Cross-Artefakte.
- `compat/j6-release.json` und `compat/i4-release.json` sind auf **2.613**
  konsistent (`compat/rel-consistency.json`); Release **70 Dateien /
  10 Report-Artefakte**, SBOM **55 Komponenten / 0 unbekannte Lizenzen**,
  Verify **29 Checks**, i4 **16/16**, Selftest **21/21**.
- Kein Git-Remote in der Arbeitskopie; Push/Release nur durch den Owner.

## GitHub-Einstellungen (einmalig)

1. **Branch Protection** für `main`: Reviews, Statuschecks `ci` +
   `release-selftest`, keine Force-Pushes.
2. **Tag Protection** für `v*`: nur Owner/Release-Team.
3. **Environment `release`**: Required Reviewers (Owner), Deployment-Branches
   nur `v*`; Secrets nur dort hinterlegen.
4. **Actions-Permissions** im Repo: „Read repository contents“ als Default;
   `contents: write` nur im `publish`-Job (bereits so modelliert).
5. **Fork-PRs**: keine Secrets, kein `pull_request_target` (Workflows sind
   entsprechend gebaut).
6. **Release-Upload** ist opt-in: `workflow_dispatch` mit `publish=true`.
   Tag-Pushes bauen nur Artefakte, sie veröffentlichen nicht automatisch.

## Secrets/Variablen (Owner-intern)

Secret-Werte werden im **öffentlichen** Repository nicht dokumentiert.
Die organisatorischen Env-**Namen** (keine Werte) stehen für die Übergabe in
[`../NEXT-WEEK.md`](../NEXT-WEEK.md); die vollständige Owner-Checkliste liegt
intern. Echte Signierung/Notarisierung bleibt Owner-Aufgabe auf einem
separaten, geschützten Rechner.

Die Skripte `scripts/ci/sign.mjs`, `sign_preflight.mjs` und
`native_sign.mjs` lesen die Owner-Env zur Laufzeit; die Namen stehen nur im
internen Owner-Repo.

## Release-Checkliste (1.0)

1. **Kern/Version:** `VERSION` und Release Notes kommen vom Kern-Workstream;
   keine Änderung in dieser Kopie.
2. **Voll-Gate:** `./scripts/gate.sh --full` (Kern) und Fixpoint/`dist/` nach
   Vorgabe des Hauptstands; zusätzlich `node security/run_security.mjs --strict`
   (Stand v2.613: 480 Fälle / 471 PASS / 0 FINDING / 9 INFO) grün.
3. **Native-Repro:** `node scripts/native_repro.mjs` → `ok:true`, 5/5;
   `node scripts/ci/repro.mjs --with-compiler` → identische Hashes.
4. **Selbsttest:** `node scripts/ci/selftest.mjs --with-compiler` → `PASS`.
5. **Lokale CI (optional):** `node scripts/ci/ci_local.mjs --profile release --linux`
   → Host + Linux-Container; `compat/rel-ci.json` prüfen.
6. **Release bauen:** `node scripts/ci/release.mjs --out release --with-compiler`
   (enthält Toolchain-Addon, Cross-Assets, SBOM, Preflight, Signier-Dry-Run,
   `j6`/`i4`-Reports).
7. **Signieren:** Preflight (`sign_preflight.mjs`) und Dry-Run prüfen; echte
   Signatur nur mit Owner-Env (macOS/Windows), danach
   `SIGNING.json`/`SIGNING-PREFLIGHT.json`/`ATTESTATION.json` prüfen.
8. **Verifizieren:** `node scripts/ci/verify.mjs --release release --platform <label>`
   und `node scripts/ci/release_reports.mjs --release release`.
9. **Repro:** `node scripts/ci/repro.mjs --with-compiler` und
   `node scripts/ci/repro_platform.mjs --compare …` (Core portable-Hash).
10. **Assets:** Release-ZIPs aus dem Workflow (`wasmrustwasm-<version>-<label>.zip`)
    plus `SHA256SUMS.assets` prüfen; `release/ASSETS.json` und
    `release/TOOLCHAIN-ADDON.json` müssen im ZIP sein.
11. **Publish:** `workflow_dispatch` mit `publish=true` (Environment-Freigabe)
    oder `gh release create` manuell; Assets + Checksums hochladen.
12. **Nachkontrolle:** Download eines Assets, `sha256sum -c`,
    `node dist/example.mjs` (falls `dist/` enthalten), `run(5)=6`.

## Was die CI nicht tut

- Keine echten Zertifikate/Apple-ID verwenden (keine Secrets im Repo).
- Kein `dist/` bauen (zentraler Frische-Guard; `dist.sh` braucht
  `target/wasmrustwasm/compiler.wasm`).
- Kein Netz-Download im Standardlauf; Cross-Shared/-Link nutzt das
  verwaltete Zig-Addon aus dem Cache (sonst dokumentierter Skip).
- Kein automatisches Veröffentlichen bei Tag-Push (Owner entscheidet).

## Rotation / Incident

- Zertifikate/Apple-ID jährlich prüfen; abgelaufene Identitäten führen zu
  `signed:false` und dürfen nicht als Release gelten.
- Bei kompromittierten Secrets: Environment-Secret rotieren, alten Release
  als „superseded“ markieren, `ATTESTATION.json`/`SHA256SUMS` neu erzeugen.
- Release-Artefakte sind unveränderlich; Korrekturen nur als neue Version.
- Alle Release-Reports (`compat/rel-*.json`, `compat/i4-release.json`,
  `compat/n6-native-repro.json`) werden mit veröffentlicht.

## Kontakt/Verantwortung

- Compiler-Kern, VERSION, Release Notes: Kern-Workstream.
- Native-Skripte (`release.sh`, `release_verify.mjs`, `native_sign.mjs`):
  Native-Workstream (nur aufrufen).
- CI/Release-Infrastruktur, SBOM, Signier-Scaffold, Handoff: Release-Workstream.
- Push/Veröffentlichung/Freigabe: Owner (Freitag).
