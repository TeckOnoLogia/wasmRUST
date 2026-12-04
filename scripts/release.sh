#!/usr/bin/env bash
# J6: Release-Paket — Artefakte, Lizenzen, SBOM, Hashes, Manifest.
#   scripts/release.sh [version] [outdir]
set -euo pipefail
cd "$(dirname "$0")/.."

VER="${1:-$(cat VERSION 2>/dev/null || echo dev)}"
OUT="${2:-release}"
rm -rf "$OUT"
mkdir -p "$OUT"

cp LICENSE "$OUT/LICENSE"
if [ -f target/wasmrustwasm/compiler.wasm ]; then
    cp target/wasmrustwasm/compiler.wasm "$OUT/compiler.wasm"
fi
if [ -f target/wasmrustwasm/compiler2.wasm ]; then
    cp target/wasmrustwasm/compiler2.wasm "$OUT/compiler2.wasm"
fi
for f in j1-checklist.json j2-std-report.json j4-platform.json j5-budgets.json corpus-report.json i3-fuzz.json h5-builder-zip.json e6-signing.json n6-native-repro.json; do
    if [ -f "compat/$f" ]; then
        cp "compat/$f" "$OUT/$f"
    fi
done

python3 - "$VER" "$OUT" <<'PY'
import hashlib, json, os, re, subprocess, sys, datetime

ver, out = sys.argv[1], sys.argv[2]

def sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()

artifacts = []
for name in sorted(os.listdir(out)):
    p = os.path.join(out, name)
    if os.path.isfile(p) and (name.endswith('.wasm') or name.endswith('.json')):
        artifacts.append({'name': name, 'bytes': os.path.getsize(p), 'sha256': sha256(p)})

packages = []
lock = 'Cargo.lock'
if os.path.exists(lock):
    text = open(lock, encoding='utf-8').read()
    for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"(?:\nsource = "([^"]+)")?', text):
        packages.append({'name': m.group(1), 'version': m.group(2), 'source': m.group(3) or 'workspace'})

def cmd(args):
    try:
        return subprocess.run(args, capture_output=True, text=True).stdout.strip()
    except Exception:
        return ''

rustc_v = cmd(['rustc', '+1.100.0', '--version']) or cmd(['rustc', '--version'])
node_v = cmd(['node', '--version'])

manifest = {
    'schema': 1,
    'kind': 'release',
    'version': ver,
    'date': datetime.date.today().isoformat(),
    'license': 'MIT',
    'module_name': 'wasmrustwasm',
    'toolchain': {'rustc': rustc_v, 'node': node_v},
    'artifacts': artifacts,
}
with open(os.path.join(out, 'manifest.json'), 'w', encoding='utf-8') as f:
    json.dump(manifest, f, indent=2)
    f.write('\n')

sbom = {
    'schema': 1,
    'kind': 'sbom',
    'version': ver,
    'license': 'MIT',
    'packages': packages,
    'artifacts': artifacts,
}
with open(os.path.join(out, 'SBOM.json'), 'w', encoding='utf-8') as f:
    json.dump(sbom, f, indent=2)
    f.write('\n')

with open(os.path.join(out, 'SHA256SUMS'), 'w', encoding='utf-8') as f:
    for a in artifacts:
        f.write(a['sha256'] + '  ' + a['name'] + '\n')

repro = None
det_path = 'compat/j5-budgets.json'
if os.path.exists(det_path):
    try:
        det = json.load(open(det_path, encoding='utf-8'))
        repro = {
            'deterministic': bool(det.get('checks', {}).get('determinism', {}).get('ok')),
            'sample': det.get('checks', {}).get('determinism', {}).get('sample', ''),
            'hash': det.get('checks', {}).get('determinism', {}).get('hash', ''),
            'budgets_ok': bool(det.get('ok')),
        }
    except Exception:
        repro = None

sums_sha = sha256(os.path.join(out, 'SHA256SUMS'))
attestation = {
    'schema': 1,
    'kind': 'attestation',
    'version': ver,
    'date': datetime.date.today().isoformat(),
    'license': 'MIT',
    'signed': False,
    'reason': 'no signing certificates/Apple ID available (owner input); '
              'attestation = sha256 binding of the artifacts',
    'toolchain': {'rustc': rustc_v, 'node': node_v},
    'checksums_file': {'name': 'SHA256SUMS', 'sha256': sums_sha},
    'artifacts': artifacts,
    'reproducibility': repro,
    'sbom': {'name': 'SBOM.json', 'packages': len(packages)},
}
with open(os.path.join(out, 'ATTESTATION.json'), 'w', encoding='utf-8') as f:
    json.dump(attestation, f, indent=2)
    f.write('\n')

with open(os.path.join(out, 'CHECKSUMS.txt'), 'w', encoding='utf-8') as f:
    f.write('# wasmrustwasm release ' + ver + ' ' + datetime.date.today().isoformat() + '\n')
    f.write('# license MIT, signed: false (attestation see ATTESTATION.json)\n')
    for a in artifacts:
        f.write(a['sha256'] + '  ' + a['name'] + '\n')
    f.write(sha256(os.path.join(out, 'ATTESTATION.json')) + '  ATTESTATION.json\n')

print('release ' + ver + ': ' + str(len(artifacts)) + ' artifacts, ' +
      str(len(packages)) + ' packages, attestation + checksums')
PY

echo "OK $OUT (version $VER)"
