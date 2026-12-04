#!/usr/bin/env node
// H5: Builder-Projekt als ZIP exportieren/importieren (Store-only, ohne
// Abhaengigkeiten). Selbsttest: Roundtrip + CRC-Erkennung manueller
// Korruption. Ergebnis: compat/h5-builder-zip.json
import { writeFileSync } from 'node:fs';
import { writeZipStore, readZip, crc32 } from './selfhost_zip.mjs';

export function exportBuilderProject(project) {
    const meta = JSON.stringify(
        {
            schema: 1,
            kind: 'wasmrustwasm-builder',
            server: project.server ?? '',
            name: project.name ?? 'demo',
        },
        null,
        2,
    );
    const source = project.source ?? '';
    return writeZipStore([
        { name: 'builder.json', data: Buffer.from(meta, 'utf8') },
        { name: 'src/lib.rs', data: Buffer.from(source, 'utf8') },
        { name: 'README.txt', data: Buffer.from('wasmrustwasm builder import: src/lib.rs + builder.json\n', 'utf8') },
    ]);
}

export function importBuilderProject(bytes) {
    const files = readZip(bytes);
    const metaRaw = files.get('builder.json');
    const source = files.get('src/lib.rs');
    if (!source) {
        throw new Error('builder-import: src/lib.rs fehlt');
    }
    let meta = {};
    if (metaRaw) {
        meta = JSON.parse(metaRaw.toString('utf8'));
        if (meta.kind !== 'wasmrustwasm-builder') {
            throw new Error('builder-import: unbekanntes format ' + meta.kind);
        }
    }
    return { server: meta.server ?? '', name: meta.name ?? 'demo', source: source.toString('utf8') };
}

export function crcErrors(bytes) {
    const buf = Buffer.from(bytes);
    const bad = [];
    let p = 0;
    while (p + 30 <= buf.length && buf.readUInt32LE(p) === 0x04034b50) {
        const crc = buf.readUInt32LE(p + 14);
        const size = buf.readUInt32LE(p + 18);
        const nameLen = buf.readUInt16LE(p + 26);
        const extraLen = buf.readUInt16LE(p + 28);
        const name = buf.toString('utf8', p + 30, p + 30 + nameLen);
        const start = p + 30 + nameLen + extraLen;
        const data = buf.subarray(start, start + size);
        if (crc32(data) !== crc) {
            bad.push(name);
        }
        p = start + size;
    }
    return bad;
}

const sample = {
    server: 'http://127.0.0.1:8787',
    name: 'roundtrip',
    source:
        '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\n' +
        '    let mut s: i32 = 0;\n    let mut i: i32 = 0;\n' +
        '    while i <= n {\n        s += i;\n        i += 1;\n    }\n    s\n}\n',
};

const zip = exportBuilderProject(sample);
const back = importBuilderProject(zip);
const roundtrip =
    back.server === sample.server && back.name === sample.name && back.source === sample.source;

const mixed = { ...sample, name: 'zweite datei', source: sample.source.replace('s += i', 's += i * 2') };
const zip2 = exportBuilderProject(mixed);
const back2 = importBuilderProject(zip2);
const roundtrip2 =
    back2.name === mixed.name && back2.source === mixed.source && back2.server === mixed.server;

const corrupt = Buffer.from(zip);
const idx = corrupt.indexOf('fn run(');
if (idx >= 0) {
    corrupt[idx] = 0x46;
}
const corrupted = crcErrors(corrupt);
const crcDetected = corrupted.includes('src/lib.rs');

const ok = roundtrip && roundtrip2 && crcDetected && zip.length > 0;
const report = {
    schema: 1,
    kind: 'h5-builder-zip',
    generated: new Date().toISOString(),
    format: 'store-zip',
    files: ['builder.json', 'src/lib.rs', 'README.txt'],
    checks: {
        roundtrip,
        roundtrip_zweites_projekt: roundtrip2,
        crc_korruption_erkannt: crcDetected,
        korrupte_eintraege: corrupted,
    },
    bytes: { sample: zip.length, zweites: zip2.length },
    ok,
};
writeFileSync('compat/h5-builder-zip.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'H5: builder-zip ' + zip.length + ' B, roundtrip=' + roundtrip +
    ' zweites=' + roundtrip2 + ' crc-erkannt=' + crcDetected +
    ' -> compat/h5-builder-zip.json',
);
process.exit(ok ? 0 : 1);
