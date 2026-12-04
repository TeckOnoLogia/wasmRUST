#!/usr/bin/env node
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const baselinePath = join(root, 'compat', 'baseline.json');
const reportPath = join(root, 'compat', 'report.json');
const baseline = JSON.parse(readFileSync(baselinePath, 'utf8'));

function run(cmd, args) {
    try {
        const out = execFileSync(cmd, args, {
            encoding: 'utf8',
            stdio: ['ignore', 'pipe', 'pipe'],
        });
        return { ok: true, out: out.trim() };
    } catch (e) {
        const text = e && e.stderr ? String(e.stderr) : String(e && e.message ? e.message : e);
        return { ok: false, out: text.trim() };
    }
}

function versionMatches(text, name, expected) {
    return text.startsWith(name + ' ' + expected + ' ');
}

function sha256(path) {
    if (!existsSync(path)) return null;
    return createHash('sha256').update(readFileSync(path)).digest('hex');
}

const bootstrap = baseline.bootstrap.rust;
const target = baseline.targetRelease.rust;

const rustc = run('rustup', ['run', bootstrap, 'rustc', '--version']);
const cargo = run('rustup', ['run', bootstrap, 'cargo', '--version']);
const toolchains = run('rustup', ['toolchain', 'list']);
const installed = run('rustup', ['target', 'list', '--installed', '--toolchain', bootstrap]);
const sysroot = run('rustup', ['run', bootstrap, 'rustc', '--print', 'sysroot']);
const rustcPath = sysroot.ok ? join(sysroot.out, 'bin', 'rustc') : '';
const cargoPath = sysroot.ok ? join(sysroot.out, 'bin', 'cargo') : '';
const rustcHash = rustcPath === '' ? null : sha256(rustcPath);
const cargoHash = cargoPath === '' ? null : sha256(cargoPath);
const rustSrcPath = sysroot.ok
    ? join(sysroot.out, 'lib', 'rustlib', 'src', 'rust', 'library')
    : '';
const rustSrc =
    rustSrcPath !== '' &&
    existsSync(join(rustSrcPath, 'core')) &&
    existsSync(join(rustSrcPath, 'alloc')) &&
    existsSync(join(rustSrcPath, 'std'));
const targetProbe = run('rustup', ['run', target, 'rustc', '--version']);

const installedTargets = installed.ok
    ? installed.out
          .split(/\r?\n/)
          .map((s) => s.trim())
          .filter((s) => s !== '')
    : [];
const requiredTargets = baseline.targets
    .filter((t) => t.required)
    .map((t) => t.triple);
const missingTargets = requiredTargets.filter((t) => !installedTargets.includes(t));
const editionsOk =
    Array.isArray(baseline.editions) &&
    baseline.editions.length > 0 &&
    baseline.editions.every((e) => ['2015', '2018', '2021', '2024'].includes(e));

const bootstrapRustcOk = rustc.ok && versionMatches(rustc.out, 'rustc', bootstrap);
const bootstrapCargoOk = cargo.ok && versionMatches(cargo.out, 'cargo', bootstrap);
const rustcHashOk =
    rustcHash !== null &&
    (baseline.bootstrap.rustcSha256 === undefined ||
        baseline.bootstrap.rustcSha256 === rustcHash);
const cargoHashOk =
    cargoHash !== null &&
    (baseline.bootstrap.cargoSha256 === undefined ||
        baseline.bootstrap.cargoSha256 === cargoHash);
const targetAvailable =
    targetProbe.ok && targetProbe.out.startsWith('rustc ' + target + ' ');
const platformsReady = missingTargets.length === 0;

const checks = [
    {
        name: 'bootstrap-rustc',
        ok: bootstrapRustcOk,
        detail: rustc.ok ? rustc.out : rustc.out,
    },
    {
        name: 'bootstrap-cargo',
        ok: bootstrapCargoOk,
        detail: cargo.ok ? cargo.out : cargo.out,
    },
    {
        name: 'bootstrap-rustc-sha256',
        ok: rustcHashOk,
        detail: rustcHash === null ? 'nicht lesbar' : rustcHash,
    },
    {
        name: 'bootstrap-cargo-sha256',
        ok: cargoHashOk,
        detail: cargoHash === null ? 'nicht lesbar' : cargoHash,
    },
    {
        name: 'target-release-available',
        ok: targetAvailable,
        detail: targetAvailable
            ? targetProbe.out
            : 'nicht verfügbar (Bootstrap-Modus erlaubt)',
    },
    {
        name: 'rust-src',
        ok: rustSrc,
        detail: rustSrc ? rustSrcPath : 'rust-src fehlt (rustup component add rust-src)',
    },
    {
        name: 'editions-configured',
        ok: editionsOk,
        detail: (baseline.editions || []).join(', '),
    },
    {
        name: 'required-targets-installed',
        ok: platformsReady,
        detail:
            installedTargets.length +
            '/' +
            requiredTargets.length +
            ' installiert' +
            (missingTargets.length > 0 ? ': fehlt ' + missingTargets.join(', ') : ''),
    },
];

const broken = checks.some(
    (c) =>
        !c.ok &&
        c.name !== 'target-release-available' &&
        c.name !== 'required-targets-installed'
);

const report = {
    schema: 1,
    targetRelease: target,
    targetAvailable,
    bootstrap,
    bootstrapRustc: rustc.ok ? rustc.out : null,
    bootstrapCargo: cargo.ok ? cargo.out : null,
    bootstrapMatches: bootstrapRustcOk && bootstrapCargoOk,
    rustcSha256: rustcHash,
    cargoSha256: cargoHash,
    editions: baseline.editions,
    requiredTargets,
    installedTargets,
    missingTargets,
    platformsReady,
    rustSrc,
    rustSrcPath: rustSrc ? rustSrcPath : null,
    toolchains: toolchains.ok ? toolchains.out.split(/\r?\n/) : [],
    checks,
    status: broken ? 'broken' : targetAvailable ? 'target-ready' : 'bootstrap',
};

if (process.argv.includes('--write')) {
    writeFileSync(reportPath, JSON.stringify(report, null, 2) + '\n');
}

if (process.argv.includes('--json')) {
    process.stdout.write(JSON.stringify(report, null, 2) + '\n');
} else {
    console.log(
        'compat-baseline: ziel=' +
            target +
            (targetAvailable ? ' (verfügbar)' : ' (nicht verfügbar, bootstrap)') +
            ' bootstrap=' +
            bootstrap
    );
    console.log('rustc: ' + (report.bootstrapRustc || 'fehlt'));
    console.log('cargo: ' + (report.bootstrapCargo || 'fehlt'));
    console.log('editionen: ' + report.editions.join(', '));
    console.log(
        'targets: ' +
            installedTargets.length +
            '/' +
            requiredTargets.length +
            ' pflicht-targets installiert'
    );
    console.log('rust-src: ' + (rustSrc ? report.rustSrcPath : 'fehlt'));
    console.log('status: ' + report.status);
}

process.exit(broken ? 1 : 0);
