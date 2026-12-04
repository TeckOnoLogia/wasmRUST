# Security and reporting

**As of:** v2.613 (2026-12-04) · **Status:** Early Preview

wasmRUST is a compiler for a defined Rust subset. This document describes the
security status, the reporting process, and the intentionally accepted limits.
It is not a 1.0 security guarantee.

## Reporting

Please **do not** report security vulnerabilities as a public issue. Use
GitHub Security Advisories (repository → Security → Advisories) or the
private contact to the maintainer. Do not include secrets, tokens, or private
keys in reports.

Support covers the latest public Friday snapshot
(`snapshot-YYYY-MM-DD`); older snapshots are not maintained separately.

## Current status

- Security suite: **480 cases / 471 PASS / 0 FINDING / 9 INFO**
  (`compat/security-report.json`, strict green).
- The 9 INFO cases are documented limits (including sandbox/toolchain
  assumptions), not open findings.
- Native binaries are **unsigned**; checksums are in
  `dist/SHA256SUMS`. macOS/Windows may therefore show warnings.
- The browser compiler runs import-free in a sandbox; the browser builder
  uses Web Workers, CSP, and OPFS (details: [`browser.md`](browser.md)).

## Hardening (excerpt)

- ZIP inputs: path sanitizer (no `..`, no absolute paths), size/count limits,
  symlink/duplicate detection.
- Parser: depth limit against stack exhaustion.
- Build server: body limits, timeouts, rate limits, worker isolation.
- Build outputs: store-only ZIP, fixed name validation, no path
  traversal/JS injection through the glue name.

## Limits

- No formal verification, no complete borrow checker, no full
  Rust/ecosystem coverage.
- No signing/notarization of native artifacts.
- Early Preview: APIs, CLI options, and ZIP layout may change.

## Related documents

- [`subset.md`](subset.md) — Rust subset and T4 rejections
- [`std-api.md`](std-api.md) — supported std APIs
- [`deployment.md`](deployment.md) — deployment and sandbox
- [`../SECURITY.md`](../SECURITY.md) — short GitHub security policy
