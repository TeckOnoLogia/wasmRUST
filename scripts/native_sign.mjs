#!/usr/bin/env node
// E6-Scaffold: Codesign/Notarization vorbereiten, ohne Zertifikate zu erzwingen.
//   node scripts/native_sign.mjs --path <app|dylib> [--identity <id>]
//        [--notary-profile <profile>] [--bundle-id <id>] [--dry-run]
//        [--out compat/e6-signing.json]
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { dirname, basename, join } from 'node:path';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';

function opt(args, name, def) {
    const i = args.indexOf(name);
    if (i >= 0 && i + 1 < args.length) return args[i + 1];
    return def;
}

function has(cmd) {
    try {
        execFileSync('sh', ['-c', 'command -v ' + cmd], { stdio: 'ignore' });
        return true;
    } catch {
        return false;
    }
}

function run(cmd, args) {
    const out = execFileSync(cmd, args, { encoding: 'utf8', stdio: 'pipe' });
    return String(out || '').trim();
}

export function signNative(options = {}) {
    const target = String(options.path || '');
    const identity = String(options.identity || '');
    const profile = String(options.notaryProfile || '');
    const bundleId = String(options.bundleId || '');
    const dryRun = options.dryRun === true;
    const out = String(options.out || 'compat/e6-signing.json');

    const report = {
        schema: 1,
        kind: 'e6-native-signing',
        generated: new Date().toISOString(),
        target,
        bundleId,
        app: target.endsWith('.app'),
        dryRun,
        identityPresent: identity !== '',
        notaryProfilePresent: profile !== '',
        signed: false,
        notarized: false,
        status: 'skipped',
        checks: {},
        notes: [],
        ok: true,
    };

    if (!target || !existsSync(target)) {
        report.ok = false;
        report.status = 'error';
        report.notes.push('ziel fehlt: ' + target);
        return finalize(report, out);
    }

    report.checks.codesign = has('codesign');
    report.checks.notarytool = has('xcrun');
    report.checks.ditto = has('ditto');

    const isApp = report.app;
    if (identity !== '') {
        const args = isApp
            ? ['--force', '--deep', '--options', 'runtime', '--sign', identity, target]
            : ['--force', '--options', 'runtime', '--sign', identity, target];
        if (dryRun) {
            report.notes.push('dry-run: codesign ' + args.join(' '));
            report.status = 'dry-run';
        } else if (!report.checks.codesign) {
            report.ok = false;
            report.notes.push('codesign fehlt');
        } else {
            run('codesign', args);
            report.signed = true;
            report.status = 'signed';
        }
    } else {
        report.notes.push('keine identity (--identity/CODESIGN_IDENTITY) -> unsigniert');
        if (dryRun) report.status = 'dry-run';
    }

    if (profile !== '' && !isApp) {
        report.ok = false;
        report.notes.push('notarisierung nur fuer .app-bundles unterstuetzt');
    } else if (profile !== '') {
        const zip = join(tmpdir(), basename(target) + '.zip');
        const zipArgs = ['-c', '-k', '--keepParent', target, zip];
        const submitArgs = ['notarytool', 'submit', zip, '--keychain-profile', profile, '--wait'];
        if (dryRun) {
            report.notes.push('dry-run: ditto ' + zipArgs.join(' '));
            report.notes.push('dry-run: xcrun ' + submitArgs.join(' '));
            report.status = 'dry-run';
        } else if (!report.checks.notarytool) {
            report.ok = false;
            report.notes.push('notarytool/xcrun fehlt');
        } else if (!report.checks.ditto) {
            report.ok = false;
            report.notes.push('ditto fehlt (App-ZIP fuer Notary)');
        } else {
            run('ditto', zipArgs);
            run('xcrun', submitArgs);
            report.notarized = true;
            report.status = 'notarized';
        }
    } else {
        report.notes.push('kein notary-profile (--notary-profile/NOTARY_PROFILE) -> keine Notarisierung');
        if (dryRun) report.status = 'dry-run';
    }

    if (!dryRun && !report.signed && !report.notarized) report.status = 'skipped';
    return finalize(report, out);
}

function finalize(report, out) {
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, JSON.stringify(report, null, 2) + '\n');
    const bits = [
        'E6 ' + report.status,
        report.signed ? 'signed' : 'unsigned',
        report.notarized ? 'notarized' : 'not-notarized',
        '-> ' + out,
    ];
    console.log(bits.join(' '));
    if (report.notes.length > 0) console.log('  ' + report.notes.join('\n  '));
    return report;
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const args = process.argv.slice(2);
    const path = opt(args, '--path', '');
    const identity = opt(args, '--identity', process.env.CODESIGN_IDENTITY || '');
    const notaryProfile = opt(args, '--notary-profile', process.env.NOTARY_PROFILE || '');
    const bundleId = opt(args, '--bundle-id', '');
    const out = opt(args, '--out', 'compat/e6-signing.json');
    const dryRun = args.includes('--dry-run');
    if (!path) {
        console.error(
            'aufruf: node scripts/native_sign.mjs --path <app|dylib> [--identity <id>] ' +
            '[--notary-profile <profile>] [--bundle-id <id>] [--dry-run] [--out <json>]'
        );
        process.exit(2);
    }
    const report = signNative({ path, identity, notaryProfile, bundleId, dryRun, out });
    process.exit(report.ok ? 0 : 1);
}
