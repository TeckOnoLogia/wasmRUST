# Nativer Pfad — C-Backend, Cross-Targets, Packaging

wasmRUST kann die native Teilmenge über den C99-Emitter (`backend-c`) als
C-Quelle ausgeben und mit einer System-C-Toolchain (clang/cc) zu nativen
Artefakten bauen. Der Produktionspfad für den Compiler selbst bleibt WASM;
native Artefakte sind das sekundäre Ziel (Geschwindigkeit, Desktop-Bundles,
Notarisierung).

## Pipeline

```
ZIP/Rust-Projekt
  → compiler::prepare/typecheck
  → backend_c::emit_c
  → <name>.c
  → clang/cc (host) oder clang -target (cross)
  → Objekt / statische Bibliothek / Shared Library / Binary / .app
```

## Targets

| Target | Format | Objekt | Static | Shared (zig) | Cross-Link (zig) |
|---|---|---|---|---|---|
| `x86_64-unknown-linux-gnu` | ELF x86_64 | ja | `.a` | `.so` | ja |
| `aarch64-unknown-linux-gnu` | ELF ARM64 | ja | `.a` | `.so` | ja |
| `x86_64-unknown-linux-musl` | ELF x86_64 | ja | `.a` | `.so` | ja |
| `aarch64-unknown-linux-musl` | ELF ARM64 | ja | `.a` | `.so` | ja |
| `x86_64-pc-windows-msvc` | COFF x86_64 | ja | `.lib` | skip (SDK) | skip (SDK) |
| `aarch64-pc-windows-msvc` | COFF ARM64 | ja | `.lib` | skip (SDK) | skip (SDK) |
| `x86_64-pc-windows-gnu` | COFF x86_64 | ja | `.lib` | `.dll` | ja |
| `aarch64-apple-darwin` | Mach-O ARM64 | ja | `.a` | `.dylib` | ja |
| `x86_64-apple-darwin` | Mach-O x86_64 | ja | `.a` | `.dylib` | ja |

`node scripts/platform_matrix.mjs` prüft alle Targets (Magic + Maschine +
statisches Archiv + Paketmanifest) und schreibt `compat/j4-platform.json`.
Stand v2.613: **9/9** Objekte/Archive/Manifeste; mit Managed Zig 0.13.0
**7/9 Shared+Link**. Die zwei MSVC-Ziele bleiben ohne Windows-SDK/CRT ein
dokumentierter Skip (`shared: skip (msvc/Windows-SDK)`). Ohne Zig werden
Objekte/Archive/Manifeste trotzdem erzeugt und Shared/Link als
`skip (zig fehlt)` dokumentiert.

## Host-Build

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Erzeugt auf macOS/Linux:

- `out/<name>.c` — C-Quelle
- `out/lib<name>.dylib` / `.so` — Shared Library
- `out/lib<name>.a` / `.lib` — statische Bibliothek
- `out/<name>.o` — Objektdatei
- `out/<name>` — Binary (mit `--binary`)
- `out/<name>.app` — macOS-Bundle (mit `--app`, nur macOS)
- `out/<name>.native.json` — Paketmanifest (Artefakte, Größen, SHA-256, Skips)

Der Artefaktname kommt aus dem validierten `[glue] name` (nur
`[A-Za-z0-9_-]`, max. 128 Zeichen). `..`, absolute Pfade, Newlines/Quotes
werden vor dem Schreiben abgelehnt (F12); `build-native` schreibt
ausschließlich unter `out`.

```sh
wasmrustwasm build-native app.zip -o out --binary run
clang -std=c11 -O2 -o app out/<name>.c out/<name>_main.c
```

## Paketmanifest

Jeder `build-native`-Lauf schreibt `<name>.native.json` (auch bei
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

- `kind` ist `c`, `object`, `static`, `shared`, `binary`, `stub`,
  `app-executable`, `app-info-plist`, `app-pkginfo`.
- Bei fehlender Toolchain steht der Grund unter `skips` (z. B. `shared`/`link`
  ohne `zig`), das Kommando endet dann mit Fehlercode.
- Das Manifest ist selbst byte-stabil (keine Zeitstempel, sortierte Pfade).

## Reproduzierbarkeit

```sh
node scripts/native_repro.mjs
# -> compat/n6-native-repro.json (zwei Läufe je Ziel, SHA-256-Vergleich)
```

Determinismus-Maßnahmen:

- `ZERO_AR_DATE=1` für `ar` (statische Archive ohne mtime/uid/gid),
- `SOURCE_DATE_EPOCH=0` als Default für C-Toolchains,
- COFF-`TimeDateStamp` der Objekte wird auf 0 gesetzt,
- macOS-Shared-Libraries erhalten `-install_name @rpath/…` (kein absoluter
  Build-Pfad im LC_ID_DYLIB).

Damit sind C-Quelle, Objekt, statisches Archiv, Shared Library, Binary,
`.app`-Inhalt und Manifest bei gleichem Ziel/Dateinamen byte-identisch
(Host-Linker erzeugt die UUID aus dem Inhalt).

## Cross-Objekte und -Archive

```sh
wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl
# out/<name>_aarch64-unknown-linux-musl.o
# out/<name>_aarch64-unknown-linux-musl.a
```

- `-ffreestanding -DRT_FREESTANDING` hält die C-Quelle ohne libc-Header
  (nur `stdint.h`/`stdbool.h` + Runtime-Symbole).
- Statische Archive werden mit `ar` erzeugt (Fallback `llvm-ar`), jeweils mit
  `ZERO_AR_DATE=1` für reproduzierbare Member-Header.
- Für Windows heißt das Archiv `.lib`; das Format ist ein `ar`-Archiv und für
  MSVC/LLVM-Toolchains gedacht, nicht für den MSVC-`lib.exe`-Sonderfall.

Cross-Link und Cross-Shared:

```sh
# benötigt zig
wasmrustwasm build-native app.zip -o out --target x86_64-pc-windows-gnu \
  --binary run --link
# out/<name>.exe

wasmrustwasm build-native app.zip -o out --target aarch64-unknown-linux-musl --shared
# out/<name>_aarch64-unknown-linux-musl.so
```

Ohne `zig` bricht `--link`/`--shared` mit einer klaren Meldung ab (Fehlercode,
`skips` im Manifest); Objekt, Archiv und Manifest bleiben erzeugt. Ohne
`--shared` entstehen bei Cross-Zielen nur Objekt + statisches Archiv.
Windows-`.dll`s exportieren die `#[no_mangle]`-Funktionen (MSVC: `/EXPORT:`,
GNU: `--export-all-symbols`).

## Toolchains (Addon)

Cross-Shared/-Link braucht eine Toolchain. Statt `zig` aus dem `PATH` zu
erwarten, gibt es ein verwaltetes Addon:

```sh
wasmrustwasm toolchain list --json
wasmrustwasm toolchain doctor --json
wasmrustwasm toolchain install zig@0.13.0
wasmrustwasm toolchain verify /pfad/zig-0.13.0.tar.xz --json
```

`toolchain install` laedt das gepinnte Archiv aus `toolchains/zig.json` in den
Cache (`~/.cache/wasmrustwasm/toolchains`), prueft **SHA256 und Bytes** und
packt erst dann sicher aus. `--offline` nutzt nur Cache/`--from-file`;
`--from-file <archiv>` ist fuer Air-Gapped-/Test-Setups gedacht.
`toolchain doctor --json` meldet `ok` fuer ein gueltiges Manifest/Host;
`installed` ist ein separater Check. `doctor --strict` verlangt zusaetzlich
eine Installation.
**Status 02.12.2026:** Zig 0.13.0 ist als verwaltetes Addon installiert
(SHA256 `46fae219…`, 44.892.040 B); `toolchain install --offline` und
`toolchain verify` sind geprueft. Die Plattformmatrix baut mit `--toolchain
zig` **7/9** Ziele als Shared+Link (ELF `.so`/Exe, COFF `.dll`/`.exe`,
Mach-O `.dylib`/Exe); die zwei MSVC-Ziele bleiben ohne Windows-SDK
dokumentierter Skip.
`scripts/fetch_toolchain.mjs` ist derselbe Ablauf als eigenstaendiger
Node-Downloader (CI/manuell, keine Standardtest-Abhaengigkeit).

### Provider

| Provider | Auswahl | Rolle |
|---|---|---|
| `host-clang` | `host` | Host-`clang`/`cc` fuer Host-Artefakte; Cross-Shared/-Link skip |
| `zig` | `zig` | verwaltetes/`PATH`-Zig; Cross-Compile, `zig cc`, Cross-Shared/-Link |
| `mingw` | `mingw` | `x86_64-w64-mingw32-gcc` (Windows-GNU/COFF) |
| `musl-gcc` | `musl-gcc` | `musl-gcc`/`musl-clang` (Linux-musl) |
| `custom` | `path:<dir>`, `plugin:<name>` | explizite Tools oder Plugin-Manifest |

```sh
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --link --toolchain zig
wasmrustwasm build-native app.zip -o out --target x86_64-pc-windows-gnu \
  --link --toolchain auto
wasmrustwasm build-native app.zip -o out --target x86_64-unknown-linux-musl \
  --shared --toolchain plugin:mein-cc --toolchain-dir ./toolchains
```

- `--toolchain auto` nutzt zuerst eine verwaltete Cache-Installation, dann
  `PATH` (`zig`), dann `host-clang`.
- `--offline` verhindert jeden Download; fehlt die Toolchain, kommt eine klare
  Meldung mit Install-Hinweis.
- `--toolchain-dir <dir>` ist die hoechste Aufloesungsstufe; dort kann ein
  `zig`/`clang`/`cc` oder ein Plugin-Manifest liegen.
- `native.rs` bleibt unveraendert: der Toolchain-Wrapper setzt temporaere
  `zig`/`clang`/`cc`/`ar`-Shims vor den `PATH` und ruft den bestehenden
  Native-Build auf.
- Rust-Tripel werden intern auf Zig-Tripel abgebildet
  (`x86_64-unknown-linux-musl` → `x86_64-linux-musl`,
  `aarch64-apple-darwin` → `aarch64-macos`, …). Bei `mingw`/`musl-gcc`
  wird `-target` fuer den GCC-Wrapper entfernt (Ziel kommt aus dem Wrapper).
- `x86_64-pc-windows-gnu` ist der getestete Windows-Cross-Pfad (`.dll`/`.exe`).
  MSVC-Ziele brauchen Windows-SDK/CRT; Zig 0.13 kann dort ohne SDK mit
  `unsupported linker arg`/fehlenden CRT-Libs abbrechen — das wird als Skip
  dokumentiert, nicht als Erfolg.

### Cache, Sicherheit, Manifest

- Cache: `~/.cache/wasmrustwasm/toolchains` (oder `--cache-dir` /
  `WASMRUST_TOOLCHAIN_CACHE`); `WASMRUST_TOOLCHAIN_DIR` und ein vorhandenes
  Projekt-`.wasmrust/toolchains/` sind Fallbacks.
- Archivpruefung: `sha256` + `bytes` aus `toolchains/<kind>.json`; bei
  Abweichung wird **nicht** ausgepackt.
- Entpacken: keine absoluten Pfade, kein `..`, keine Backslashes, keine
  Symlinks, Limits fuer Eintraege/Groesse; ZIP- und tar.xz-Archive.
- Keine Binaerdateien im Repo; nur Manifeste/Checksummen. Downloads nur
  explizit (nicht in Standardtests).
- `build-native` schreibt Provider/Version in `<name>.native.json`:
  ```json
  "toolchain": {"provider":"zig","kind":"zig","version":"0.13.0",
                "host":"darwin-aarch64","source":"managed-cache",
                "license":"MIT","managed":true}
  ```
- `scripts/platform_matrix.mjs` erweitert `compat/j4-platform.json` um
  `toolchains.manifest` (Version/Lizenz/Hosts), `installed` und `provider`;
  pro Ziel werden Shared- und Link-Artefakt geprueft (Magic/Bytes).
- System-Provider (`host-clang`, `mingw`, `musl-gcc`) sind in
  `toolchains/system-providers.json` als PATH-only dokumentiert; fehlend =
  klare Meldung/Skip.
- Windows-Host-Shims werden als `.cmd` erzeugt; auf macOS/Linux nicht
  ausfuehrbar. Getesteter PE-Pfad ist Windows-GNU ueber Zig.

### Tests

```sh
cargo +1.100.0 test -p wasmrustwasm --test toolchain
node scripts/fetch_toolchain.mjs --help
```

Die Standardtests nutzen Fake-Provider (lokale Shell-Skripte), Offline-Cache,
`--from-file` und pruefen Checksum-Fehler, Pfad-Traversal, Symlink-Ablehnung
sowie Cross-Shared/-Link ohne Netz. Ein echter `zig`-Download ist nur ein
manueller/Opt-in-Schritt.

## Host-ABI (D4-Prototyp)

`hostabi/` ist ein hostseitiger Prototyp für die D4-APIs (`fs`, `path`,
`time`, `env`, `io`) inklusive VFS/OPFS/Node-Adaptern, Capability-Modell und
ABI v1. Er ist **nicht** Teil des Compiler-/Glue-Pfads; `build`, `run` und
`build-native` nutzen weiterhin die bestehenden Builtins/VFS.

- Tests: `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` zeigt FS/Clock/Env/IO/ABI inkl.
  File-Handle.
- ABI v1: `wasmrust.*`-Importe oder HostEnv-Block im Speicher (Zeiger 1016),
  stabile Fehlercodes, Default-Deny-Capabilities (`clock`, `env`, `args`,
  `cwd`, `fs`, `stdio`).
- Pfade POSIX/UTF-8 und auf die VFS begrenzt; Env nur per Allowlist (keine
  `process.env`-Spiegelung); Clock deterministisch (Default fest).
- `fs_roundtrip` läuft als E2E-Test über Memory-, Node-, Fake-OPFS- und
  Import-ABI-Pfad; Path/Duration/SystemTime/Env sind gegen die D6-Fälle
  abgeglichen.
- **File-/Handle-ABI v1:** hostseitig fertig (`file_open/read/write/seek/
  tell/flush/close`, `FileTable` ab fd 3, Flags read/write/append/truncate/
  create/create_new, max. 64 Handles, 128 MiB pro Datei, Modus-Deny,
  Default-Deny ohne `fs`). Handles laufen über `file_*`-Importe und sind
  nicht Teil des HostEnv-Blocks; Memory-Modus-Handles sind ABI-2.
- **Kern-Anbindung offen:** `std::path`/`std::time`/`std::env` fehlen
  weiterhin (D6; in dieser Umgebung 32 rote Oracle-Fälle, 1 Extension). Die Reihenfolge der
  Anbindung: 1. `std::fs`/`std::path` auf dieselben Builtins abbilden,
  inkl. `use std::fs`; 2. `fs`-Signaturen auf `io::Result<…>` migrieren;
  3. `Path`/`PathBuf`/`Duration`/`Instant`/`SystemTime`/`io::Error` als
  Kern-Typen; 4. `match f() { Ok(..), Err(..) }` bzw. `if let` für
  D4-Cases; 5. Glue-`HostRuntime` aus `[capabilities]` und
  `createHostImports`/`writeHostEnv`; 6. Kern-Handle-Typ und
  `std::fs::File`/`OpenOptions` an `file_*` anbinden; 7. native
  libc-Anbindung mit denselben Fehlercodes.
  Vollständige Tabelle: `hostabi/INTEGRATION.md`; Details:
  `hostabi/REPORT.md`, `hostabi/API-MATRIX.md`, `hostabi/ABI.md`.

### File-/Handle-ABI v1 (hostseitig)

| Aspekt | Stand v1 |
|---|---|
| Importe | `file_open`, `file_read`, `file_write`, `file_seek`, `file_tell`, `file_flush`, `file_close` |
| Tabelle | `FileTable` ab fd 3, max. **64 Handles** pro Runtime |
| Flags/Modus | read/write/append/truncate/create/create_new; Modus-Deny pro Handle |
| Grenzen | **128 MiB** pro Datei beim Schreiben; ungültige/geschlossene Handles sind Fehler |
| Capability | Default Deny ohne `fs`-Grant; keine implizite Host-Dateisystem-Sicht |
| Persistenz | Memory-, Node- und Fake-OPFS-Adapter; Flush/Close/Reopen getestet |
| Offen (Kern) | Handle-Typ, `std::fs::File`/`OpenOptions`, Memory-Modus-Handles (ABI-2) |

Die Handle-ABI läuft über die `file_*`-Importe und nicht über den
HostEnv-Block; die Integrationscheckliste nennt die nötigen Kernschritte
(`hostabi/INTEGRATION.md`).

## Signierung / Notarisierung (Scaffold)

```sh
node scripts/native_sign.mjs --path out/<name>.app --dry-run
node scripts/native_sign.mjs --path out/<name>.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

- Ohne Owner-Identität bleibt das Artefakt unsigniert; der
  Report dokumentiert `signed:false`.
- Ohne Owner-Notary-Profil wird nicht notarisiert.
- `--dry-run` zeigt nur die Kommandos.
- Report: `compat/e6-signing.json` (Ziel, Status, Checks, Notizen).
- `scripts/release.sh` kopiert `compat/e6-signing.json` mit ins Release.

`release.sh` erzeugt zusätzlich `ATTESTATION.json` mit `signed:false` und
Begründung, solange keine Zertifikate/Apple-ID vorliegen.

## Plattformmatrix

```sh
cargo +1.100.0 build --workspace
node scripts/platform_matrix.mjs
```

Prüft pro Target:

1. `build-native --target` erfolgreich,
2. Objekt-Magic/Maschine (ELF/COFF/Mach-O),
3. statisches Archiv vorhanden und `!<arch>`-Magic,
4. Paketmanifest vollständig (`object`, `static`, `target`),
5. Shared-Library-Status (zig vorhanden → `.so`/`.dll`/`.dylib`, sonst Skip),
6. Cross-Link-Status (zig vorhanden/fehlt).

Report: `compat/j4-platform.json` mit `counts.ok/fail/skip` sowie
`counts.sharedOk/sharedSkip/linkOk/linkSkip` und `toolchains`.

## Tests

```sh
cargo +1.100.0 test -p backend-c
cargo +1.100.0 test -p backend-c --test native_c -- --ignored
cargo +1.100.0 test -p backend-c --test native_differential
cargo +1.100.0 test -p wasmrustwasm --test e2e
cargo +1.100.0 test -p wasmrustwasm --test t3_native
node scripts/native_c_agent.mjs            # Selbsttest run(5)=6
node scripts/native_c_agent.mjs <cli> <zip> <out> --main-run run --arg 5 --expect 6
node scripts/native_c_agent.mjs <cli> <zip> <out> --target x86_64-unknown-linux-musl
# Agent-Limits (B4): Timeout und ZIP-Größe
node scripts/native_c_agent.mjs <cli> <zip> <out> --timeout-ms 30000 --max-zip-bytes 104857600
node scripts/native_sign.mjs --path <app> --dry-run
node scripts/native_repro.mjs
```

Abgedeckte Artefakt-Tests (`e2e_build_native*`):

- `.c`, `.o`, `.dylib`/`.so`, `.a`/`.lib`, Binary, macOS-`.app` (Start mit
  `5` → `6`), Manifest-Hashes,
- statische und Shared-Library linkbar (`-L<out> -l<name>` → `run(5)=6`),
- zwei Läufe byte-identisch (Host + Linux/Windows/macOS-Cross),
- Cross-Shared/-Link ohne `zig`: Fehlercode + `skips` im Manifest.

## Grenzen

- Native ist die **Teilmenge** des C-Backends, nicht ganz Rust.
- Cross-**Shared**/Cross-**Linking** hängt von `zig` ab; Objekte, Archive und
  Manifeste sind unabhängig davon. Mit dem verwalteten Zig 0.13.0 bauen
  **7/9** Ziele Shared+Link; die zwei MSVC-Ziele bleiben ohne Windows-SDK
  dokumentierte Skips. Auf Hosts ohne Zig sind alle Cross-Shared/-Link-
  Schritte Skips, keine Erfolge.
- `.dll`/MSVC-`.lib`-Host-Tests brauchen Windows/MSVC; auf macOS werden
  COFF-Objekte/-Archive und (mit zig) `.dll` erzeugt, aber nicht ausgeführt.
  `x86_64-pc-windows-gnu` ist zusätzlich in der Matrix (COFF, mingw-Link via
  zig).
- Reproduzierbarkeit gilt für gleichen Zielpfad-Dateinamen; unterschiedliche
  Ausgabenamen ändern die Ad-hoc-Signatur/Install-Names der Host-Linker.
- Codesign/Notary brauchen Zertifikate/Apple-ID; der Scaffold läuft ohne.
- Keine LLVM-Optimierungsparität; Korrektheit vor Performance.

## Troubleshooting

| Symptom | Ursache/Lösung |
|---|---|
| `unknown target` | clang-Target nicht unterstützt; Matrix-Skip prüfen |
| `zig nicht gefunden` | `--link`/`--shared` ohne zig; Objekt/Archiv/Manifest weiter nutzbar |
| `cross-shared: 'zig' nicht gefunden (skip)` | erwarteter Skip auf Hosts ohne zig; `skips` im Manifest |
| `statische bibliothek (cross)` | `llvm-ar`/`ar` fehlt; Toolchain installieren |
| `codesign` schlägt fehl | Identity/Zertifikat fehlt; `--dry-run` nutzen |
| `notarytool` fehlt | Xcode-Command-Line-Tools installieren |
| `.app` nur macOS | `--app` auf anderen Hosts klar abgelehnt |
| Manifest-Hashes weichen ab | unterschiedliche Dateinamen/Ziele; `native_repro.mjs` nutzen |

## Release/CI

- `node scripts/ci/release.mjs --out release` ruft `native_repro.mjs` und
  `scripts/release.sh` auf, ergänzt native Demo-Assets (`native/`), das
  Toolchain-Addon-/Cross-Asset-Manifest (`TOOLCHAIN-ADDON.json`/`ASSETS.json`),
  SBOM/Provenienz/Lizenzen, Signier-Preflight/-Dry-Run (`SIGNING.json`) und
  die `j6`/`i4`-Reports.
- `node scripts/ci/repro.mjs` baut den Release-Baum zweimal und vergleicht
  alle SHA256 plus portablem Hash; `node scripts/ci/verify.mjs` prüft Release +
  Matrix + Repro + Assets. `node scripts/ci/ci_local.mjs --linux` führt die
  Workflow-Schritte lokal auf macOS und im Linux-Container aus.
- CI: `.github/workflows/ci.yml` (macOS/Linux/Windows, gepinnte Toolchains)
  und `release.yml` (Tag/manuell, Publish opt-in). Windows baut COFF-Smoke;
  Cross-Shared/-Link ist mit `zig` verfügbar, für Windows-MSVC kann der
  `zig`-Linker `/EXPORT:` ablehnen und wird dann als Skip dokumentiert.
- Signierung: `scripts/ci/sign.mjs` (macOS `codesign`/`notarytool`, Windows
  `signtool`) ist Dry-Run und schreibt `signed:false`; `sign_preflight.mjs`
  prüft die Owner-Env nur auf Namen/Format. Echte Zertifikate nur per
  Owner-Env.
- Die Security-Suite (`node security/run_security.mjs --strict`) deckt auch
  `build-native`-Pfade, ZIP-/Manifest-Eingaben und den Build-Server ab;
  Stand v2.613: **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**.
- Details: `docs/ci.md`, Owner-Checkliste: `docs/release-handoff.md`.
