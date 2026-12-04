#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const script = join(root, 'scripts', 'compat_baseline.mjs');
const out = execFileSync(process.execPath, [script, '--json'], {
    cwd: root,
    encoding: 'utf8',
});
const report = JSON.parse(out);

function must(cond, msg) {
    if (!cond) throw new Error(msg);
}

must(report.schema === 1, 'schema fehlt');
must(report.targetRelease === '1.110.0', 'ziel-release falsch: ' + report.targetRelease);
must(report.bootstrap === '1.100.0', 'bootstrap falsch: ' + report.bootstrap);
must(report.bootstrapMatches === true, 'bootstrap-versionen passen nicht');
must(report.rustSrc === true, 'rust-src fehlt');
must(
    report.status === 'bootstrap' || report.status === 'target-ready',
    'status unerwartet: ' + report.status
);
must(
    report.requiredTargets.includes('wasm32-unknown-unknown'),
    'wasm32 fehlt in pflichtmatrix'
);
must(
    report.requiredTargets.includes('x86_64-unknown-linux-gnu'),
    'linux-target fehlt in pflichtmatrix'
);
must(
    report.requiredTargets.includes('aarch64-apple-darwin'),
    'macos-target fehlt in pflichtmatrix'
);
must(
    report.requiredTargets.includes('x86_64-pc-windows-msvc'),
    'windows-target fehlt in pflichtmatrix'
);
must(report.checks.every((c) => typeof c.name === 'string'), 'checks unvollständig');
const boot = report.checks.find((c) => c.name === 'bootstrap-rustc');
must(boot && boot.ok === true, 'bootstrap-rustc check fehlgeschlagen');
must(typeof report.rustcSha256 === 'string' && report.rustcSha256.length === 64, 'rustc-hash fehlt');
must(typeof report.cargoSha256 === 'string' && report.cargoSha256.length === 64, 'cargo-hash fehlt');

console.log(
    'compat-baseline=ok status=' +
        report.status +
        ' bootstrap=' +
        report.bootstrap +
        ' ziel=' +
        report.targetRelease +
        ' targets=' +
        report.installedTargets.length +
        '/' +
        report.requiredTargets.length
);
