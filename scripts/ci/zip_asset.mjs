#!/usr/bin/env node
// REL-5: deterministische Release-Assets (Store-ZIP, keine Zeitstempel).
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { writeZipStore } from '../selfhost_zip.mjs';
import { ensureDir, exists, parseArgs, relPosix, walkFiles } from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const version = String(
    opts.version ?? (exists('VERSION') ? readFileSync('VERSION', 'utf8').trim() : 'dev'),
);

function zipDir(dir, outFile) {
    const entries = walkFiles(dir).map((p) => ({
        name: relPosix(dir, p),
        data: readFileSync(p),
    }));
    entries.sort((a, b) => a.name.localeCompare(b.name));
    writeFileSync(outFile, writeZipStore(entries));
    const data = readFileSync(outFile);
    return {
        file: basename(outFile),
        bytes: data.length,
        sha256: createHash('sha256').update(data).digest('hex'),
        entries: entries.length,
    };
}

if (opts.assets !== undefined) {
    const assetsDir = String(opts.assets);
    const outDir = String(opts.out ?? 'assets-out');
    if (!exists(assetsDir)) {
        console.error('REL-5 zip: assets directory missing: ' + assetsDir);
        process.exit(1);
    }
    ensureDir(outDir);
    const dirs = readdirSync(assetsDir, { withFileTypes: true })
        .filter((e) => e.isDirectory())
        .map((e) => e.name)
        .sort();
    if (dirs.length === 0) {
        console.error('REL-5 zip: no platform directories in ' + assetsDir);
        process.exit(1);
    }
    const results = [];
    for (const d of dirs) {
        const label = d.replace(/^release-/, '');
        const out = join(outDir, `wasmrustwasm-${version}-${label}.zip`);
        results.push(zipDir(join(assetsDir, d), out));
    }
    console.log(
        'REL-5 zip: ' + results.length + ' assets -> ' + outDir + ' (' +
        results.map((r) => r.file).join(', ') + ')',
    );
} else if (opts.sums !== undefined) {
    const dir = String(opts.sums);
    if (!exists(dir)) {
        console.error('REL-5 zip: directory missing: ' + dir);
        process.exit(1);
    }
    const files = readdirSync(dir)
        .filter((n) => n.endsWith('.zip'))
        .sort();
    const lines = [];
    for (const n of files) {
        const data = readFileSync(join(dir, n));
        lines.push(createHash('sha256').update(data).digest('hex') + '  ' + n);
    }
    writeFileSync(join(dir, 'SHA256SUMS.assets'), lines.join('\n') + '\n');
    console.log('REL-5 zip: SHA256SUMS.assets with ' + files.length + ' entries -> ' + join(dir, 'SHA256SUMS.assets'));
} else {
    console.error('usage: node scripts/ci/zip_asset.mjs --assets <dir> --out <dir> [--version V]');
    console.error('       node scripts/ci/zip_asset.mjs --sums <dir>');
    process.exit(2);
}
