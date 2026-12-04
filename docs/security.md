# Sicherheit und Meldeweg

**Stand:** v2.613 (04.12.2026) · **Status:** Early Preview

wasmRUST ist ein Compiler für eine definierte Rust-Teilmenge. Dieses Dokument
beschreibt den Sicherheitsstatus, den Meldeweg und die bewusst akzeptierten
Grenzen. Es ersetzt keine 1.0-Sicherheitsgarantie.

## Meldeweg

Bitte Sicherheitslücken **nicht** als öffentliches Issue melden. Nutze
GitHub Security Advisories (Repository → Security → Advisories) oder den
privaten Kontakt zum Maintainer. Bitte keine Secrets, Tokens oder privaten
Schlüssel in Berichten ablegen.

Unterstützt wird der jeweils letzte öffentliche Freitagsstand
(`snapshot-JJJJ-MM-TT`); ältere Snapshots werden nicht separat gepflegt.

## Aktueller Stand

- Security-Suite: **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**
  (`compat/security-report.json`, strict grün).
- Die 9 INFO-Fälle sind dokumentierte Grenzen (u. a. Sandbox-/Toolchain-
  Annahmen), keine offenen Findings.
- Native Binaries sind **unsigniert**; Prüfsummen liegen in
  `dist/SHA256SUMS` bei. macOS/Windows können deshalb Warnungen zeigen.
- Der Browser-Compiler läuft importfrei in einer Sandbox; der Browser-Builder
  nutzt Web-Worker, CSP und OPFS (Details: [`browser.md`](browser.md)).

## Härtung (Auszug)

- ZIP-Eingaben: Pfad-Sanitizer (kein `..`, kein absolut), Größen-/Zähllimits,
  Symlink-/Duplikat-Erkennung.
- Parser: Tiefenlimit gegen Stack-Erschöpfung.
- Build-Server: Body-Limits, Timeouts, Rate-Limits, Worker-Isolation.
- Build-Ausgaben: Store-only-ZIP, feste Namensvalidierung, keine
  Pfad-Traversal-/JS-Injection über den Glue-Namen.

## Grenzen

- Keine formale Verifikation, kein vollständiger Borrow-Checker, kein
  vollständiges Rust/Ökosystem.
- Keine Signierung/Notarisierung der nativen Artefakte.
- Early Preview: APIs, CLI-Optionen und ZIP-Layout können sich ändern.

## Verwandte Dokumente

- [`subset.md`](subset.md) — Rust-Teilmenge und T4-Ablehnungen
- [`std-api.md`](std-api.md) — unterstützte Std-APIs
- [`deployment.md`](deployment.md) — Deployment und Sandbox
- [`../SECURITY.md`](../SECURITY.md) — kurze GitHub-Security-Policy
