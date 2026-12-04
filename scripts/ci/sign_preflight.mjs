#!/usr/bin/env node
// REL-11: Signier-/Notar-Preflight. Prueft nur Praesenz/Format der
// Owner-Env-Variablen, gibt niemals Werte aus und schreibt
// compat/rel-signing-env.json. Echte Signaturen bleiben sign.mjs --execute.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import {
    ensureSourceDateEpoch,
    exists,
    isoFromEpoch,
    parseArgs,
    writeJson,
} from './lib.mjs';

const NAMES = {
    macosCert: 'MACOS_CERT_P12_BASE64',
    macosPassword: 'MACOS_CERT_PASSWORD',
    macosIdentity: 'MACOS_IDENTITY',
    notaryProfile: 'NOTARY_PROFILE',
    notaryAppleId: 'NOTARY_APPLE_ID',
    notaryTeamId: 'NOTARY_TEAM_ID',
    notaryPassword: 'NOTARY_PASSWORD',
    windowsCert: 'WINDOWS_CERT_PFX_BASE64',
    windowsPassword: 'WINDOWS_CERT_PASSWORD',
    windowsThumbprint: 'WINDOWS_CERT_SHA1',
};

function value(env, name) {
    return String(env[name] ?? '').trim();
}

function looksLikeBase64Certificate(text) {
    if (text === '') return { present: false, valid: false };
    if (text.includes('-----BEGIN')) return { present: true, valid: true };
    const compact = text.replace(/\s+/g, '');
    if (!/^[A-Za-z0-9+/=]+$/.test(compact)) return { present: true, valid: false };
    try {
        const buf = Buffer.from(compact, 'base64');
        return { present: true, valid: buf.length > 64 && buf[0] === 0x30 };
    } catch {
        return { present: true, valid: false };
    }
}

function emailOk(text) {
    return /^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(text);
}

function teamOk(text) {
    return /^[A-Z0-9]{10}$/.test(text);
}

function thumbOk(text) {
    return /^([0-9A-Fa-f]{2}:){19}[0-9A-Fa-f]{2}$/.test(text) || /^[0-9A-Fa-f]{40}$/.test(text);
}

export function signingEnvStatus(options = {}) {
    const simulated = options.simulate === true;
    const env = simulated
        ? {
              MACOS_CERT_P12_BASE64: Buffer.from([0x30, 0x82, 0x02, 0x00, ...Array(80).fill(0)]).toString('base64'),
              MACOS_CERT_PASSWORD: 'simulated',
              MACOS_IDENTITY: 'Developer ID Application: Test (ABCDE12345)',
              NOTARY_PROFILE: 'wasmrust-notary-simulated',
              NOTARY_APPLE_ID: 'owner@example.invalid',
              NOTARY_TEAM_ID: 'ABCDE12345',
              NOTARY_PASSWORD: 'simulated',
              WINDOWS_CERT_PFX_BASE64: Buffer.from([0x30, 0x82, 0x02, 0x00, ...Array(80).fill(0)]).toString('base64'),
              WINDOWS_CERT_PASSWORD: 'simulated',
              WINDOWS_CERT_SHA1: '0123456789ABCDEF0123456789ABCDEF01234567',
          }
        : process.env;

    const macCert = looksLikeBase64Certificate(value(env, NAMES.macosCert));
    const winCert = looksLikeBase64Certificate(value(env, NAMES.windowsCert));
    const macIdentity = value(env, NAMES.macosIdentity) || value(env, 'CODESIGN_IDENTITY');
    const notaryProfile = value(env, NAMES.notaryProfile);
    const appleId = value(env, NAMES.notaryAppleId);
    const teamId = value(env, NAMES.notaryTeamId);
    const notaryPassword = value(env, NAMES.notaryPassword);
    const winPassword = value(env, NAMES.windowsPassword);
    const thumbprint = value(env, NAMES.windowsThumbprint);

    const present = {
        macosCert: macCert.present,
        macosPassword: value(env, NAMES.macosPassword) !== '',
        macosIdentity: macIdentity !== '',
        notaryProfile: notaryProfile !== '',
        notaryAppleId: appleId !== '',
        notaryTeamId: teamId !== '',
        notaryPassword: notaryPassword !== '',
        windowsCert: winCert.present,
        windowsPassword: winPassword !== '',
        windowsThumbprint: thumbprint !== '',
    };
    const valid = {
        macosCert: macCert.valid,
        macosPassword: present.macosPassword,
        macosIdentity: macIdentity === '' || macIdentity.length >= 10,
        notaryProfile: present.notaryProfile,
        notaryAppleId: appleId === '' || emailOk(appleId),
        notaryTeamId: teamId === '' || teamOk(teamId),
        notaryPassword: present.notaryPassword,
        windowsCert: winCert.valid,
        windowsPassword: present.windowsPassword,
        windowsThumbprint: thumbprint === '' || thumbOk(thumbprint),
    };
    const ready = {
        macos: valid.macosCert && present.macosPassword && valid.macosIdentity,
        notary:
            present.notaryProfile &&
            valid.notaryAppleId &&
            valid.notaryTeamId &&
            present.notaryPassword,
        windows: valid.windowsCert && present.windowsPassword && valid.windowsThumbprint,
    };
    const invalid = Object.entries(valid)
        .filter(([name, ok]) => !ok && present[name] === true)
        .map(([name]) => name);
    const missing = Object.entries(present)
        .filter(([, ok]) => !ok)
        .map(([name]) => name);

    const commands = [
        {
            platform: 'macos',
            purpose: 'codesign app',
            command:
                'codesign --force --deep --options runtime --sign "$MACOS_IDENTITY" <release>/native/host/demo.app',
        },
        {
            platform: 'macos',
            purpose: 'codesign library',
            command:
                'codesign --force --options runtime --sign "$MACOS_IDENTITY" <release>/native/host/libdemo.dylib',
        },
        {
            platform: 'macos',
            purpose: 'notary zip',
            command: 'ditto -c -k --keepParent <release>/native/host/demo.app demo-notary.zip',
        },
        {
            platform: 'macos',
            purpose: 'notary submit',
            command:
                'xcrun notarytool submit demo-notary.zip --keychain-profile "$NOTARY_PROFILE" --wait',
        },
        {
            platform: 'macos',
            purpose: 'notary staple',
            command: 'xcrun stapler staple <release>/native/host/demo.app',
        },
        {
            platform: 'macos',
            purpose: 'gatekeeper assess',
            command: 'spctl --assess --type execute -vv <release>/native/host/demo.app',
        },
        {
            platform: 'windows',
            purpose: 'signtool sign',
            command:
                'signtool sign /fd SHA256 /tr https://timestamp.digicert.com /td SHA256 /sha1 "$WINDOWS_CERT_SHA1" <file>',
        },
        {
            platform: 'windows',
            purpose: 'signtool verify',
            command: 'signtool verify /pa /v <file>',
        },
    ];

    return {
        schema: 1,
        kind: 'rel-signing-env',
        simulated,
        secretsInReport: false,
        names: NAMES,
        present,
        valid,
        ready,
        missing,
        invalid,
        commands,
        ok: invalid.length === 0,
        notes: [
            'Presence/format only; no values and no certificates in the report',
            'ready=false without owner env is expected (scaffold, signed:false)',
            'real execution only with sign.mjs --execute on the owner host/runner',
        ],
    };
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const opts = parseArgs(process.argv.slice(2));
    const epoch = ensureSourceDateEpoch();
    const simulate = opts.simulate === true;
    const status = signingEnvStatus({ simulate });
    const report = {
        ...status,
        generated: isoFromEpoch(epoch),
        sourceDateEpoch: epoch,
    };
    const outPath = String(opts.out ?? 'compat/rel-signing-env.json');
    writeJson(outPath, report);
    if (opts['write-release'] !== undefined && opts['write-release'] !== true) {
        const releaseDir = String(opts['write-release']);
        if (!exists(releaseDir)) {
            console.error('REL-11 preflight: release directory missing: ' + releaseDir);
            process.exit(1);
        }
        writeJson(join(releaseDir, 'SIGNING-PREFLIGHT.json'), report);
    }
    const bits = Object.entries(status.ready)
        .map(([k, v]) => `${k}=${v ? 'ready' : 'missing'}`)
        .join(', ');
    console.log(
        'REL-11 signing-preflight: ' + (status.ok ? 'ok' : 'ERROR') +
        ' — ' + bits + (simulate ? ' (simulated)' : '') + ' -> ' + outPath,
    );
    for (const name of status.invalid) console.error('  invalid: ' + name);
    process.exit(status.ok ? 0 : 1);
}
