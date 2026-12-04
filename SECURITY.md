# Security Policy

## Status

wasmRUST is an **Early Preview** project (v2.613). There is no stable 1.0
security guarantee yet. The compiler runs in a browser sandbox; native
artifacts are currently **unsigned**.

## Supported versions

Security fixes are provided for the latest public Friday snapshot
(`snapshot-YYYY-MM-DD`). Older snapshots are not maintained separately.

## Reporting

Please **do not** report security vulnerabilities as a public issue. Use
GitHub Security Advisories (repository → Security → Advisories) or the
private contact to the maintainer. Do not include secrets, tokens, or private
keys in reports.

## Known status

- Security suite: **480 cases / 471 PASS / 0 FINDING / 9 INFO**
  (`compat/security-report.json`).
- The 9 INFO cases are documented limits, not open findings.
- Native binaries are unsigned; checksums are in `dist/SHA256SUMS`.
- ZIP hardening, path sanitizer, parser depth limit, and build-server
  timeouts are implemented.

Details: [`docs/security.md`](docs/security.md).
