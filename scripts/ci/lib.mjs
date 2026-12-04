// Gemeinsame Helfer für die Release-/CI-Skripte (keine externen Abhängigkeiten).
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
    existsSync,
    lstatSync,
    mkdirSync,
    readFileSync,
    readdirSync,
    writeFileSync,
} from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';

export const ROOT = process.cwd();
export const DEFAULT_SOURCE_DATE_EPOCH = 1796083200; // 2026-12-01T00:00:00Z

export function sha256(data) {
    return createHash('sha256').update(data).digest('hex');
}

export function sha256File(path) {
    return sha256(readFileSync(path));
}

export function readJson(path) {
    return JSON.parse(readFileSync(path, 'utf8'));
}

export function writeJson(path, value) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(value, null, 2) + '\n');
}

export function ensureDir(path) {
    mkdirSync(path, { recursive: true });
}

export function relPosix(base, path) {
    return relative(base, path).split(sep).join('/');
}

export function sourceDateEpoch() {
    const raw = process.env.SOURCE_DATE_EPOCH;
    if (raw !== undefined && raw !== '') {
        const n = Number(raw);
        if (!Number.isFinite(n) || n < 0) {
            throw new Error('SOURCE_DATE_EPOCH ungueltig: ' + raw);
        }
        return Math.floor(n);
    }
    return DEFAULT_SOURCE_DATE_EPOCH;
}

export function ensureSourceDateEpoch() {
    const n = sourceDateEpoch();
    process.env.SOURCE_DATE_EPOCH = String(n);
    return n;
}

export function isoFromEpoch(epoch) {
    return new Date(epoch * 1000).toISOString();
}

export function toolVersion(cmd, args = []) {
    try {
        return execFileSync(cmd, args, {
            encoding: 'utf8',
            stdio: ['ignore', 'pipe', 'ignore'],
        })
            .trim()
            .split('\n')[0];
    } catch {
        return '';
    }
}

export function hasTool(cmd) {
    try {
        execFileSync('sh', ['-c', 'command -v ' + cmd], { stdio: 'ignore' });
        return true;
    } catch {
        return false;
    }
}

export function toolchainInfo() {
    return {
        rustc: toolVersion('rustc', ['+1.100.0', '--version']) || toolVersion('rustc', ['--version']),
        cargo: toolVersion('cargo', ['+1.100.0', '--version']) || toolVersion('cargo', ['--version']),
        node: process.version,
        clang: toolVersion('clang', ['--version']),
        python3: toolVersion('python3', ['--version']),
        zig: toolVersion('zig', ['version']),
        os: process.platform,
        arch: process.arch,
        ci: Boolean(process.env.CI || process.env.GITHUB_ACTIONS),
    };
}

export function parseArgs(argv) {
    const opts = { _: [] };
    for (let i = 0; i < argv.length; i++) {
        const a = argv[i];
        if (a.startsWith('--')) {
            const key = a.slice(2);
            const next = argv[i + 1];
            if (next !== undefined && !next.startsWith('--')) {
                opts[key] = next;
                i += 1;
            } else {
                opts[key] = true;
            }
        } else {
            opts._.push(a);
        }
    }
    return opts;
}

export function walkFiles(root, skipNames = ['.git', 'target', 'node_modules', 'dist', 'release', '.ci-bin']) {
    const skip = new Set(skipNames);
    const out = [];
    const rec = (dir) => {
        let entries;
        try {
            entries = readdirSync(dir, { withFileTypes: true });
        } catch {
            return;
        }
        for (const ent of entries) {
            if (skip.has(ent.name)) continue;
            const p = join(dir, ent.name);
            if (ent.isDirectory()) {
                rec(p);
            } else if (ent.isFile()) {
                out.push(p);
            }
        }
    };
    rec(root);
    out.sort((a, b) => relPosix(root, a).localeCompare(relPosix(root, b)));
    return out;
}

// Bindet Release-Inhalte an Quelltext + Release-Skripte. Bewusst ohne
// absolute Pfade, damit der Digest auf jedem Runner gleich ist.
export function sourceDigest(root = ROOT) {
    const files = walkFiles(root).filter((p) => {
        const rel = relPosix(root, p);
        if (['Cargo.toml', 'Cargo.lock', 'VERSION', 'LICENSE'].includes(rel)) return true;
        if (rel.startsWith('crates/') && (rel.endsWith('/Cargo.toml') || rel.endsWith('.rs'))) return true;
        if ([
            'scripts/release.sh',
            'scripts/release_verify.mjs',
            'scripts/native_repro.mjs',
            'scripts/native_sign.mjs',
            'scripts/dist.sh',
        ].includes(rel)) return true;
        if (rel.startsWith('scripts/ci/')) return true;
        if (rel.startsWith('.github/workflows/')) return true;
        return false;
    });
    const h = createHash('sha256');
    let bytes = 0;
    for (const p of files) {
        const rel = relPosix(root, p);
        const data = readFileSync(p);
        bytes += data.length;
        h.update(rel);
        h.update('\u0000');
        h.update(sha256(data));
        h.update('\n');
    }
    return { digest: h.digest('hex'), files: files.length, bytes };
}

export function uuidFromDigest(hex) {
    const s = hex.slice(0, 32).split('');
    s[12] = '5';
    s[16] = '8';
    const t = s.join('');
    return `${t.slice(0, 8)}-${t.slice(8, 12)}-${t.slice(12, 16)}-${t.slice(16, 20)}-${t.slice(20, 32)}`;
}

export function run(cmd, args, opts = {}) {
    const res = execFileSync(cmd, args, {
        cwd: opts.cwd ?? ROOT,
        encoding: 'utf8',
        stdio: opts.stdio ?? 'pipe',
        env: { ...process.env, ...(opts.env ?? {}) },
        timeout: opts.timeoutMs ?? 0,
    });
    return typeof res === 'string' ? res : '';
}

export function fileInfo(root, path) {
    const data = readFileSync(path);
    return {
        path: relPosix(root, path),
        bytes: data.length,
        sha256: sha256(data),
    };
}

export function isDirectory(path) {
    try {
        return lstatSync(path).isDirectory();
    } catch {
        return false;
    }
}

export function exists(path) {
    return existsSync(path);
}

export function resolveCli(explicit = '') {
    if (explicit !== '') return explicit;
    const base = join(process.env.CARGO_TARGET_DIR ?? 'target', 'debug', 'wasmrustwasm');
    if (process.platform === 'win32' && existsSync(base + '.exe')) return base + '.exe';
    return base;
}

// REL-10: plattformuebergreifend vergleichbare Release-Dateien. Der Host-
// Anteil (native/host/**, manifest/attestation/checksums mit Tagesdatum und
// Host-Hashes) bleibt aussen vor; Cross-Objekte und compiler.wasm muessen
// auf jedem Runner identisch sein.
export const PORTABLE_EXACT = [
    'LICENSE',
    'LICENSES.md',
    'TOOLCHAIN-ADDON.json',
    'compiler.wasm',
    'compiler2.wasm',
    'corpus-report.json',
    'h5-builder-zip.json',
    'i3-fuzz.json',
    'j1-checklist.json',
    'j2-std-report.json',
    'j5-budgets.json',
];

export function portableReleaseFiles(root) {
    const exact = new Set(PORTABLE_EXACT);
    return walkFiles(root)
        .map((p) => relPosix(root, p))
        .filter((rel) => {
            if (exact.has(rel)) return true;
            if (rel.startsWith('native/')) {
                return !rel.startsWith('native/host/') && rel !== 'native/index.json';
            }
            return false;
        })
        .sort();
}

export function hashReleaseFiles(root, rels) {
    const files = rels.map((rel) => {
        const data = readFileSync(join(root, rel));
        return {
            path: rel,
            bytes: data.length,
            sha256: sha256(data),
        };
    });
    const h = createHash('sha256');
    for (const f of files) h.update(`${f.path}\u0000${f.sha256}\n`);
    return {
        files,
        hash: h.digest('hex'),
        bytes: files.reduce((n, f) => n + f.bytes, 0),
    };
}

export function portableReleaseSummary(root) {
    const all = portableReleaseFiles(root);
    const core = all.filter((rel) => !rel.startsWith('native/'));
    const cross = all.filter((rel) => rel.startsWith('native/'));
    const allSummary = hashReleaseFiles(root, all);
    const coreSummary = hashReleaseFiles(root, core);
    const crossSummary = hashReleaseFiles(root, cross);
    return {
        files: allSummary.files,
        hash: allSummary.hash,
        bytes: allSummary.bytes,
        coreHash: coreSummary.hash,
        coreFiles: coreSummary.files.length,
        crossHash: crossSummary.hash,
        crossFiles: crossSummary.files.length,
    };
}
