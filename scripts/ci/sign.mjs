#!/usr/bin/env node
// REL-4: Signier-Scaffold (macOS codesign/notary, Windows signtool).
// Standard ist Dry-Run: keine Zertifikate, keine Netzwerkaufrufe, signed:false.
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { signNative } from '../native_sign.mjs';
import { signingEnvStatus } from './sign_preflight.mjs';
import {
    ensureSourceDateEpoch,
    exists,
    hasTool,
    parseArgs,
    relPosix,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const releaseDir = String(opts.release ?? 'release');
const outPath = String(opts.out ?? 'compat/rel-signing.json');
const writeRelease = opts.write === true;
const execute = opts.execute === true;
const dryRun = !execute;
ensureSourceDateEpoch();

if (!exists(releaseDir)) {
    console.error('REL-4 signing: release directory missing: ' + releaseDir);
    process.exit(1);
}

function signables(root) {
    const out = [];
    const rec = (dir) => {
        for (const ent of readdirSync(dir, { withFileTypes: true })) {
            const p = join(dir, ent.name);
            if (ent.isDirectory()) {
                if (ent.name.endsWith('.app')) {
                    out.push({ path: p, kind: 'macos-app' });
                } else {
                    rec(p);
                }
            } else if (ent.isFile()) {
                if (ent.name.endsWith('.dylib')) out.push({ path: p, kind: 'macos-library' });
                else if (ent.name.endsWith('.so')) out.push({ path: p, kind: 'linux-library' });
                else if (ent.name.endsWith('.dll')) out.push({ path: p, kind: 'windows-library' });
                else if (ent.name.endsWith('.exe')) out.push({ path: p, kind: 'windows-binary' });
            }
        }
    };
    rec(root);
    out.sort((a, b) => a.path.localeCompare(b.path));
    return out;
}

const macIdentity = process.env.CODESIGN_IDENTITY ?? process.env.MACOS_IDENTITY ?? '';
const notaryProfile = process.env.NOTARY_PROFILE ?? '';
const windowsCert = process.env.WINDOWS_CERT_SHA1 ?? '';
const ownerEnv = signingEnvStatus();
const tools = {
    codesign: hasTool('codesign'),
    notarytool: hasTool('xcrun'),
    signtool: hasTool('signtool'),
};

const artifacts = [];
let nativeSign = null;
if (process.platform === 'darwin') {
    const apps = signables(releaseDir).filter((a) => a.kind === 'macos-app');
    if (apps.length > 0) {
        const dir = mkdtempSync(join(tmpdir(), 'wasmrust-e6-'));
        try {
            const r = signNative({
                path: apps[0].path,
                identity: macIdentity,
                notaryProfile,
                bundleId: '',
                dryRun,
                out: join(dir, 'e6-signing.json'),
            });
            nativeSign = { status: r.status, signed: r.signed, notarized: r.notarized };
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }
}

for (const a of signables(releaseDir)) {
    const rel = relPosix(releaseDir, a.path);
    if (a.kind === 'macos-app') {
        const identity = macIdentity !== '' ? '<identity>' : '<identity missing>';
        const status = macIdentity === '' ? 'skip (no identity)' : 'dry-run';
        artifacts.push({
            path: rel,
            kind: a.kind,
            status,
            command: `codesign --force --deep --options runtime --sign ${identity} <file>`,
            notary: notaryProfile !== '' ? 'dry-run (notarytool, .app)' : 'skip (no notary profile)',
        });
    } else if (a.kind === 'macos-library') {
        const identity = macIdentity !== '' ? '<identity>' : '<identity missing>';
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: macIdentity === '' ? 'skip (no identity)' : 'dry-run',
            command: `codesign --force --options runtime --sign ${identity} <file>`,
        });
    } else if (a.kind === 'linux-library') {
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: 'not-required',
            note: 'ELF signing is not part of the 1.0 scope',
        });
    } else if (a.kind === 'windows-library' || a.kind === 'windows-binary') {
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: windowsCert === '' ? 'skip (no certificate)' : 'dry-run',
            command:
                'signtool sign /fd SHA256 /tr <timestamp-url> /td SHA256 /sha1 <thumbprint> <file>',
            note: 'Executed only on Windows with a certificate; report contains no secrets',
        });
    }
}

const problems = [];
if (!ownerEnv.ok) {
    problems.push('owner-env invalid: ' + ownerEnv.invalid.join(', '));
}
if (execute) {
    for (const a of artifacts) {
        if (a.status === 'skip (no identity)' || a.status === 'skip (no certificate)') {
            problems.push('execute requested but prerequisite missing: ' + a.path);
        }
    }
    if (problems.length > 0) {
        console.error('REL-4 signing: --execute not possible without certificates/identity');
    }
}

const report = {
    schema: 1,
    kind: 'rel-signing',
    dryRun,
    signed: false,
    notarized: false,
    reason:
        'no signing certificates/Apple ID/Windows certificate in the repo; ' +
        'scaffold runs without secrets and documents skips',
    tools,
    identities: {
        macos: macIdentity !== '',
        notary: notaryProfile !== '',
        windows: windowsCert !== '',
    },
    ownerEnv: {
        present: ownerEnv.present,
        valid: ownerEnv.valid,
        ready: ownerEnv.ready,
        missing: ownerEnv.missing,
        invalid: ownerEnv.invalid,
        secretsInReport: false,
    },
    commands: ownerEnv.commands,
    artifacts,
    nativeSign,
    problems,
    notes: [
        'Dry run does not execute codesign/notarytool/signtool commands',
        'real signatures only via owner env (see docs/release-handoff.md)',
        'Skips are expected and not an error',
    ],
    ok: problems.length === 0,
};

if (writeRelease) writeJson(join(releaseDir, 'SIGNING.json'), report);
writeJson(outPath, report);

const counts = artifacts.reduce((m, a) => {
    m[a.status.split(' ')[0]] = (m[a.status.split(' ')[0]] ?? 0) + 1;
    return m;
}, {});
console.log(
    'REL-4 signing: ' + artifacts.length + ' artifacts, status ' +
    Object.entries(counts).map(([k, v]) => `${k}=${v}`).join(', ') +
    ', signed=false -> ' + outPath,
);
if (!report.ok) process.exit(1);
