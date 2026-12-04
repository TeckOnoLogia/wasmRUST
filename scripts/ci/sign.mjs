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
    console.error('REL-4 signing: release-verzeichnis fehlt: ' + releaseDir);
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
        const identity = macIdentity !== '' ? '<identity>' : '<identity fehlt>';
        const status = macIdentity === '' ? 'skip (keine identity)' : 'dry-run';
        artifacts.push({
            path: rel,
            kind: a.kind,
            status,
            command: `codesign --force --deep --options runtime --sign ${identity} <file>`,
            notary: notaryProfile !== '' ? 'dry-run (notarytool, .app)' : 'skip (kein notary-profile)',
        });
    } else if (a.kind === 'macos-library') {
        const identity = macIdentity !== '' ? '<identity>' : '<identity fehlt>';
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: macIdentity === '' ? 'skip (keine identity)' : 'dry-run',
            command: `codesign --force --options runtime --sign ${identity} <file>`,
        });
    } else if (a.kind === 'linux-library') {
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: 'not-required',
            note: 'ELF-Signierung ist nicht Teil des 1.0-Scopes',
        });
    } else if (a.kind === 'windows-library' || a.kind === 'windows-binary') {
        artifacts.push({
            path: rel,
            kind: a.kind,
            status: windowsCert === '' ? 'skip (kein zertifikat)' : 'dry-run',
            command:
                'signtool sign /fd SHA256 /tr <timestamp-url> /td SHA256 /sha1 <thumbprint> <file>',
            note: 'Ausführung nur auf Windows mit Zertifikat; Report enthält keine Secrets',
        });
    }
}

const problems = [];
if (!ownerEnv.ok) {
    problems.push('owner-env ungueltig: ' + ownerEnv.invalid.join(', '));
}
if (execute) {
    for (const a of artifacts) {
        if (a.status === 'skip (keine identity)' || a.status === 'skip (kein zertifikat)') {
            problems.push('execute angefordert, aber voraussetzung fehlt: ' + a.path);
        }
    }
    if (problems.length > 0) {
        console.error('REL-4 signing: --execute ohne Zertifikate/Identitaet nicht moeglich');
    }
}

const report = {
    schema: 1,
    kind: 'rel-signing',
    dryRun,
    signed: false,
    notarized: false,
    reason:
        'keine Signaturzertifikate/Apple-ID/Windows-Zertifikat im Repo; ' +
        'Scaffold arbeitet ohne Secrets und dokumentiert Skips',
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
        'Dry-Run führt keine codesign/notarytool/signtool-Kommandos aus',
        'echte Signaturen nur über Owner-Env (siehe docs/release-handoff.md)',
        'Skips sind erwartet und kein Fehler',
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
    'REL-4 signing: ' + artifacts.length + ' artefakte, status ' +
    Object.entries(counts).map(([k, v]) => `${k}=${v}`).join(', ') +
    ', signed=false -> ' + outPath,
);
if (!report.ok) process.exit(1);
