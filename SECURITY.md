# Security Policy

## Status

wasmRUST ist ein **Early-Preview**-Projekt (v2.613). Es gibt noch keine
stabile 1.0-Sicherheitsgarantie. Der Compiler läuft im Browser in einer
Sandbox; native Artefakte sind derzeit **unsigniert**.

## Unterstützte Versionen

Sicherheitsfixes werden für den jeweils letzten öffentlichen Freitagsstand
(`snapshot-JJJJ-MM-TT`) bereitgestellt. Ältere Snapshots werden nicht separat
gepflegt.

## Meldeweg

Bitte Sicherheitslücken **nicht** als öffentliches Issue melden. Nutze
GitHub Security Advisories (Repository → Security → Advisories) oder den
privaten Kontakt zum Maintainer. Bitte keine Secrets, Tokens oder privaten
Schlüssel in Berichten ablegen.

## Bekannter Stand

- Security-Suite: **480 Fälle / 471 PASS / 0 FINDING / 9 INFO**
  (`compat/security-report.json`).
- Die 9 INFO-Fälle sind dokumentierte Grenzen und keine offenen Findings.
- Native Binaries sind unsigniert; Prüfsummen liegen in `dist/SHA256SUMS`.
- ZIP-Härtung, Pfad-Sanitizer, Parser-Tiefenlimit und Build-Server-Timeouts
  sind implementiert.

Details: [`docs/security.md`](docs/security.md).
