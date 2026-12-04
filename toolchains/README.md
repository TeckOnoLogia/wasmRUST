# toolchains/ — gepinnte Toolchain-Manifeste

Hier liegen **nur Manifeste und Pruefsummen**, keine Binaerdateien. Der
Downloader (`wasmrustwasm toolchain install` oder
`scripts/fetch_toolchain.mjs`) laedt die Archive in den Cache und prueft
SHA256 + Bytes vor dem Auspacken.

## `zig.json`

- Version **0.13.0** (gepinnt), Lizenz **MIT**, Quelle
  `https://ziglang.org/download/index.json`.
- Hosts: `darwin-aarch64`, `darwin-x86_64`, `linux-x86_64`, `linux-aarch64`,
  `windows-x86_64`, `windows-aarch64`.
- Archive: `.tar.xz` (macOS/Linux), `.zip` (Windows).
- `strip_components: 1` entfernt den Archiv-Wurzelordner; `binary` ist der
  Pfad zur ausfuehrbaren Datei danach.
- `targets` listet die Cross-Ziele, fuer die `zig cc`/`zig ar` genutzt werden
  (ELF/COFF/Mach-O, inkl. statischer Archive).

## Schema (Version 1)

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
      "sha256": "64 hex zeichen",
      "bytes": 44892040,
      "archive": "tar.xz",
      "strip_components": 1,
      "root": "zig-macos-aarch64-0.13.0",
      "binary": "zig"
    }
  }
}
```

Regeln:

- `schema` muss 1 sein; `kind`, `version`, `license` nicht leer.
- `url` nur `https://` oder `file://` (letzteres fuer Tests/lokale Mirrors).
- `sha256` exakt 64 Hex-Zeichen; `bytes` > 0 und ≤ 512 MiB.
- `archive` nur `zip` oder `tar.xz`.
- `binary`/`root` sind relative, sichere Pfade (keine `..`, keine absoluten
  Pfade, kein Backslash).
- Unbekannte Hosts werden mit einer Liste der verfuegbaren Hosts abgelehnt.

## Cache

```
~/.cache/wasmrustwasm/toolchains/
  downloads/<sha256>.tar.xz      # geprueft, offline wiederverwendbar
  zig-0.13.0/<host>/zig
  zig-0.13.0/<host>/.wasmrust-toolchain.json
```

`--cache-dir`/`WASMRUST_TOOLCHAIN_CACHE` ueberschreiben die Wurzel;
`WASMRUST_TOOLCHAIN_DIR` und ein vorhandenes Projekt-`.wasmrust/toolchains/`
sind Fallbacks. `--offline` nutzt nur vorhandene
Archive/Installationen und bricht sonst klar ab. `--from-file` installiert ein
lokal vorliegendes Archiv (weiterhin SHA256-geprueft).

## Providers/Plugins

Die eingebauten Provider sind `host-clang`, `zig`, `mingw`, `musl-gcc`; ein
Custom-Provider ist ein JSON-Manifest (Schema 1) mit `cc`, `ar` und optional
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

Relative Programme werden relativ zum Manifest aufgeloest; sie muessen
ausfuehrbar sein. `hosts`/`targets` sind optional (leer = alle bekannten).
`rewrite_target` uebersetzt Rust-Tripel in Zig-Tripel; `drop_target` entfernt
`-target` fuer GCC-Wrapper (mingw/musl). Beides ist optional.
Auswahl: `--toolchain plugin:<name> --toolchain-dir <verzeichnis>`.

## System-Provider (nicht verwaltet)

`system-providers.json` dokumentiert die Provider, die **nur aus dem PATH**
kommen und nicht heruntergeladen/gepinnt werden:

| Provider | Status | Targets |
|---|---|---|
| `host-clang` | System (clang/cc/gcc + ar) | Host |
| `mingw` | System; auf diesem Host nicht installiert | `x86_64-pc-windows-gnu` |
| `musl-gcc` | System; auf diesem Host nicht installiert | Linux musl |
| `zig` | **managed** 0.13.0 (Cache) | ELF/COFF/Mach-O |

Fehlt ein System-Provider, gibt es eine deutsche Fehlermeldung/Skip – kein
stiller Fallback. Windows-Host-Shims werden als `.cmd` erzeugt
(`shim.rs`, `#[cfg(windows)]`); auf macOS/Linux sind sie nicht ausführbar und
werden hier nicht getestet. Der getestete PE-Pfad ist Windows-GNU über Zig.
