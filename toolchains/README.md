# toolchains/ — pinned toolchain manifests

This directory contains **only manifests and checksums**, no binaries. The
downloader (`wasmrustwasm toolchain install` or
`scripts/fetch_toolchain.mjs`) downloads the archives into the cache and verifies
SHA256 + bytes before unpacking.

## `zig.json`

- Version **0.13.0** (pinned), license **MIT**, source
  `https://ziglang.org/download/index.json`.
- Hosts: `darwin-aarch64`, `darwin-x86_64`, `linux-x86_64`, `linux-aarch64`,
  `windows-x86_64`, `windows-aarch64`.
- Archives: `.tar.xz` (macOS/Linux), `.zip` (Windows).
- `strip_components: 1` removes the archive root folder; `binary` is the
  path to the executable afterwards.
- `targets` lists the cross targets for which `zig cc`/`zig ar` are used
  (ELF/COFF/Mach-O, incl. static archives).

## Schema (version 1)

```json
{
  "schema": 1,
  "kind": "zig",
  "version": "0.13.0",
  "license": "MIT",
  "homepage": "https://ziglang.org/",
  "upstream_index": "https://ziglang.org/download/index.json",
  "targets": ["x86_64-unknown-linux-musl"],
  "urls": {
    "darwin-aarch64": {
      "url": "https://…",
      "sha256": "64 hex characters",
      "bytes": 44892040,
      "archive": "tar.xz",
      "strip_components": 1,
      "root": "zig-macos-aarch64-0.13.0",
      "binary": "zig"
    }
  }
}
```

Rules:

- `schema` must be 1; `kind`, `version`, `license` not empty.
- `url` only `https://` or `file://` (the latter for tests/local mirrors).
- `sha256` exactly 64 hex characters; `bytes` > 0 and ≤ 512 MiB.
- `archive` only `zip` or `tar.xz`.
- `binary`/`root` are relative, safe paths (no `..`, no absolute
  paths, no backslash).
- Unknown hosts are rejected with a list of the available hosts.

## Cache

```
~/.cache/wasmrustwasm/toolchains/
  downloads/<sha256>.tar.xz      # verified, reusable offline
  zig-0.13.0/<host>/zig
  zig-0.13.0/<host>/.wasmrust-toolchain.json
```

`--cache-dir`/`WASMRUST_TOOLCHAIN_CACHE` override the root;
`WASMRUST_TOOLCHAIN_DIR` and an existing project `.wasmrust/toolchains/`
are fallbacks. `--offline` uses only existing
archives/installations and otherwise aborts with a clear error. `--from-file` installs a
locally available archive (still SHA256-verified).

## Providers/plugins

The built-in providers are `host-clang`, `zig`, `mingw`, `musl-gcc`; a
custom provider is a JSON manifest (schema 1) with `cc`, `ar`, and optionally
`zig`:

```json
{
  "schema": 1,
  "kind": "custom",
  "name": "mein-cc",
  "version": "1.0.0",
  "license": "test",
  "hosts": ["darwin-aarch64"],
  "targets": ["x86_64-unknown-linux-musl"],
  "cc": { "program": "bin/cc", "args": [] },
  "ar": { "program": "bin/ar", "args": [] },
  "zig": { "program": "bin/zig", "args": [], "rewrite_target": true }
}
```

Relative programs are resolved relative to the manifest; they must
be executable. `hosts`/`targets` are optional (empty = all known).
`rewrite_target` translates Rust triples into Zig triples; `drop_target` removes
`-target` for GCC wrappers (mingw/musl). Both are optional.
Selection: `--toolchain plugin:<name> --toolchain-dir <directory>`.

## System providers (unmanaged)

`system-providers.json` documents the providers that come **only from the PATH**
and are not downloaded/pinned:

| Provider | Status | Targets |
|---|---|---|
| `host-clang` | system (clang/cc/gcc + ar) | host |
| `mingw` | system; not installed on this host | `x86_64-pc-windows-gnu` |
| `musl-gcc` | system; not installed on this host | Linux musl |
| `zig` | **managed** 0.13.0 (cache) | ELF/COFF/Mach-O |

If a system provider is missing, there is a German error message/skip — no
silent fallback. Windows host shims are generated as `.cmd`
(`shim.rs`, `#[cfg(windows)]`); on macOS/Linux they are not executable and
are not tested here. The tested PE path is Windows GNU via Zig.
