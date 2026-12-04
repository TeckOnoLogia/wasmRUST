#!/usr/bin/env bash
# Erzeugt das fertige Compiler-Paket in dist/.
#   ./scripts/dist.sh [--out <dir>] [--no-wasm]
# Voraussetzung: target/wasmrustwasm/compiler.wasm ist frisch (check_all/selfhost).
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="dist"
WITH_WASM=1
while [ $# -gt 0 ]; do
    case "$1" in
        --out) OUT="$2"; shift 2 ;;
        --no-wasm) WITH_WASM=0; shift ;;
        -h|--help)
            echo "gebrauch: ./scripts/dist.sh [--out <dir>] [--no-wasm]"
            exit 0
            ;;
        *)
            echo "unbekanntes argument: $1"
            exit 2
            ;;
    esac
done

WASM="target/wasmrustwasm/compiler.wasm"
VERSION="$(cat VERSION)"

file_mtime() {
    local v
    v="$(stat -f "%Sm" -t "%Y-%m-%d %H:%M:%S" "$1" 2>/dev/null || true)"
    if printf '%s' "$v" | grep -qE '^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}$'; then
        printf '%s\n' "$v"
    else
        stat -c "%y" "$1" | cut -d. -f1
    fi
}

file_size() {
    local v
    v="$(stat -f "%z" "$1" 2>/dev/null || true)"
    case "$v" in
        ''|*[!0-9]*) stat -c "%s" "$1" ;;
        *) printf '%s\n' "$v" ;;
    esac
}

sha256_file() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        sha256sum "$1" | awk '{print $1}'
    fi
}

SRC_NEWEST=""
while IFS= read -r f; do
    t="$(file_mtime "$f")"
    if [ -z "$SRC_NEWEST" ] || [ "$t" \> "$SRC_NEWEST" ]; then
        SRC_NEWEST="$t"
    fi
done < <(find crates/compiler/src -name '*.rs' -type f -print)

if [ "$WITH_WASM" = 1 ]; then
    if [ ! -f "$WASM" ]; then
        echo "FEHLER: $WASM fehlt."
        echo "Erst ./scripts/check_all.sh (oder den Selfhost-Project-Build) laufen lassen."
        exit 1
    fi
    STALE="$(find crates/compiler/src -name '*.rs' -newer "$WASM" | head -1)"
    if [ -n "$STALE" ]; then
        echo "FEHLER: compiler.wasm ist älter als der Compiler-Quelltext ($STALE)."
        echo "Erst ./scripts/check_all.sh laufen lassen."
        exit 1
    fi
    WASM_SHA="$(sha256_file "$WASM")"
    WASM_BYTES="$(file_size "$WASM")"
else
    WASM_SHA="absent"
    WASM_BYTES="0"
fi

rm -rf "$OUT"
mkdir -p "$OUT"

if [ "$WITH_WASM" = 1 ]; then
    cp "$WASM" "$OUT/compiler.wasm"
fi
cp scripts/rust_runner.mjs "$OUT/wasmrust.js"
cp LICENSE VERSION "$OUT/"
cat > "$OUT/package.json" <<'EOF'
{
  "name": "wasmrust-dist",
  "private": true,
  "type": "module"
}
EOF

cat > "$OUT/example.mjs" <<'EOF'
import { readFileSync } from 'node:fs';
import { createRunner } from './wasmrust.js';

const wasm = readFileSync(new URL('./compiler.wasm', import.meta.url));
const runner = await createRunner(wasm);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log('run(5) =', await runner.run(src, 'run', [5]));
EOF

cat > "$OUT/wasmrust.d.ts" <<'EOF'
export class RunnerError extends Error {}

export interface RunnerOptions {
    imports?: WebAssembly.Imports;
    maxSourceBytes?: number;
    maxWasmBytes?: number;
    maxMemoryBytes?: number;
}

export interface Runner {
    compile(src: string): Uint8Array;
    instantiate(
        bytes: Uint8Array | ArrayBuffer,
        imports?: WebAssembly.Imports
    ): Promise<WebAssembly.Instance>;
    run(
        src: string,
        exportName?: string,
        args?: unknown[],
        imports?: WebAssembly.Imports
    ): Promise<unknown>;
    evalNumber(body: string, n?: number): Promise<number>;
    instance: WebAssembly.Instance;
    exports: WebAssembly.Exports;
}

export function createRunner(
    source: Uint8Array | ArrayBuffer | WebAssembly.Module,
    options?: RunnerOptions
): Promise<Runner>;

export function loadRunner(
    url?: string | URL,
    options?: RunnerOptions
): Promise<Runner>;
EOF

if [ "$WITH_WASM" = 1 ]; then
    WASM_LINE="compiler.wasm (${WASM_BYTES} Bytes, SHA256 ${WASM_SHA})"
else
    WASM_LINE="nicht enthalten (--no-wasm)"
fi

cat > "$OUT/README.md" <<EOF
# wasmRUST ${VERSION} — fertiger Compiler

> **Status: Early Preview.** Definierte Rust-Teilmenge, kein vollständiges
> Rust. Native Binaries sind unsigniert; Prüfsummen siehe SHA256SUMS.
> Öffentliche Snapshots: möglichst jeden Freitag (Best Effort, Pre-Release).

Dieses Verzeichnis enthält den gebauten Compiler und den JS-Treiber.
Quelltext, Tests und die ausführliche Doku liegen im Repository.

## Inhalt

- compiler.wasm — der Compiler (Rust-Teilmenge → WebAssembly)
- wasmrust.js — ESM-Treiber (createRunner/loadRunner/compile/run)
- wasmrust.d.ts — Typen für die JS-API
- example.mjs — Node-Minimalbeispiel
- package.json — macht wasmrust.js in Node zu einem ES-Modul
- SHA256SUMS, BUILD-INFO.txt, VERSION, LICENSE

Wasm: ${WASM_LINE}

## Node

\`\`\`sh
node example.mjs
# run(5) = 6
\`\`\`

Eigener Code:

\`\`\`js
import { readFileSync } from 'node:fs';
import { createRunner } from './wasmrust.js';

const runner = await createRunner(
    readFileSync(new URL('./compiler.wasm', import.meta.url))
);
const src = '#[no_mangle]\\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\\n';
console.log(await runner.run(src, 'run', [5]));
\`\`\`

## Browser

\`\`\`js
import { loadRunner } from './wasmrust.js';

const runner = await loadRunner();          // lädt ./compiler.wasm
const wasm = runner.compile(quelle);        // Uint8Array
const wert = await runner.run(quelle, 'run', [5]);
\`\`\`

Für einen lokalen Test den Ordner über HTTP ausliefern (Module/Wasm gehen
nicht über file://):

\`\`\`sh
python3 -m http.server 8000
# http://localhost:8000/
\`\`\`

## Prüfsumme

\`\`\`sh
shasum -a 256 -c SHA256SUMS      # macOS
sha256sum -c SHA256SUMS          # Linux
\`\`\`

Die vollständige Doku: docs/README.md im Repository.
EOF

RUNNER_SHA="$(sha256_file "$OUT/wasmrust.js")"
cat > "$OUT/BUILD-INFO.txt" <<EOF
version=$VERSION
snapshot=$(date +%Y-%m-%d)
compiler_wasm=$([ "$WITH_WASM" = 1 ] && echo compiler.wasm || echo absent)
compiler_wasm_sha256=$WASM_SHA
compiler_wasm_bytes=$WASM_BYTES
runner=wasmrust.js
runner_sha256=$RUNNER_SHA
source_newest=$SRC_NEWEST
generated=$(date +%Y-%m-%dT%H:%M:%S)
EOF

(
    cd "$OUT"
    find . -maxdepth 1 -type f ! -name SHA256SUMS -print \
        | sed 's|^\./||' \
        | sort \
        | while IFS= read -r f; do
              printf '%s  %s\n' "$(sha256_file "$f")" "$f"
          done > SHA256SUMS
)

echo "dist: $OUT (version=$VERSION, wasm=$WITH_WASM, ${WASM_BYTES} Bytes)"
