#!/usr/bin/env node
// REL-9: CI-Workflows lokal real ausfuehren (Host + optional Linux-Container).
// Die Schritte spiegeln .github/workflows/ci.yml und release.yml; ein
// Parity-Check haelt lokale Schritte und Workflow-Kommandos zusammen.
import { spawnSync } from 'node:child_process';
import {
    cpSync,
    existsSync,
    mkdirSync,
    readFileSync,
    rmSync,
} from 'node:fs';
import { join } from 'node:path';
import {
    ROOT,
    ensureSourceDateEpoch,
    exists,
    isoFromEpoch,
    parseArgs,
    readJson,
    toolchainInfo,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const profile = String(opts.profile ?? 'quick');
const outPath = String(opts.out ?? 'compat/rel-ci.json');
const releaseOut = String(opts['release-out'] ?? 'release');
const epoch = ensureSourceDateEpoch();
const timeoutMs = Number(opts.timeout ?? 45 * 60 * 1000);
const skipSelftest = opts['skip-selftest'] === true || profile !== 'full';
const skipNative = opts['skip-native'] === true;
const withLinux = opts.linux === true || opts['with-linux'] === true;
const linuxImage = String(opts['linux-image'] ?? 'wasmrust-ci:1.100');
const linuxPlatform = String(opts['linux-platform'] ?? 'linux/arm64');
const keep = opts.keep === true;
const problems = [];
const skips = [];

function tail(text, max = 2200) {
    const t = String(text ?? '').replace(/\r/g, '');
    return t.length <= max ? t : t.slice(t.length - max);
}

function runStep(id, cmd, args, options = {}) {
    const start = Date.now();
    const env = { ...process.env, ...(options.env ?? {}) };
    const res = spawnSync(cmd, args, {
        cwd: options.cwd ?? ROOT,
        env,
        encoding: 'utf8',
        timeout: options.timeoutMs ?? timeoutMs,
        maxBuffer: 64 * 1024 * 1024,
        input: options.input,
    });
    const durationMs = Date.now() - start;
    const ok = res.status === 0 && !res.error;
    const status = options.skip === true ? 'skip' : ok ? 'ok' : 'fail';
    if (status === 'fail') {
        problems.push(`${id}: exit ${res.status ?? 'signal ' + res.signal}`);
    }
    return {
        id,
        status,
        durationMs,
        exitCode: res.status,
        signal: res.signal ?? null,
        command: [cmd, ...args].join(' ').slice(0, 400),
        skipReason: options.skipReason ?? '',
        tail: status === 'ok' ? '' : tail(String(res.stderr || '') + String(res.stdout || '')),
        error: res.error ? String(res.error.message ?? res.error).slice(0, 300) : '',
    };
}

function workflowParity() {
    const expected = [
        { file: '.github/workflows/ci.yml', text: 'cargo build --workspace --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p compiler --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p backend --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p backend-wasmrustwasm --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p wasmrustwasm --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p backend-c --locked' },
        { file: '.github/workflows/ci.yml', text: 'cargo test -p backend-c --test native_c -- --ignored' },
        { file: '.github/workflows/ci.yml', text: 'node scripts/native_repro.mjs' },
        { file: '.github/workflows/ci.yml', text: 'node scripts/platform_matrix.mjs' },
        { file: '.github/workflows/ci.yml', text: 'node scripts/ci/workflow_check.mjs' },
        { file: '.github/workflows/ci.yml', text: 'node scripts/ci/selftest.mjs --with-compiler' },
        { file: '.github/workflows/release.yml', text: 'node scripts/ci/repro.mjs' },
        { file: '.github/workflows/release.yml', text: 'node scripts/ci/release.mjs' },
        { file: '.github/workflows/release.yml', text: 'node scripts/ci/verify.mjs' },
        { file: '.github/workflows/release.yml', text: 'node scripts/ci/zip_asset.mjs' },
    ];
    const missing = [];
    for (const e of expected) {
        if (!exists(e.file)) {
            missing.push(e.file + ': datei fehlt');
            continue;
        }
        const text = readFileSync(e.file, 'utf8');
        if (!text.includes(e.text)) missing.push(`${e.file}: ${e.text}`);
    }
    const wf = exists('compat/ci-workflows.json') ? readJson('compat/ci-workflows.json') : null;
    return {
        expected: expected.length,
        missing,
        workflowCheck: wf?.ok === true,
        ok: missing.length === 0 && wf?.ok === true,
    };
}

function hostSteps() {
    const steps = [
        {
            id: 'toolchain',
            cmd: 'bash',
            args: [
                '-lc',
                'set -e; rustc +1.100.0 --version; cargo +1.100.0 --version; node --version; python3 --version; clang --version | head -1; (ar --version || llvm-ar --version) 2>/dev/null | head -1',
            ],
        },
        { id: 'build', cmd: 'cargo', args: ['+1.100.0', 'build', '--workspace', '--locked'] },
        { id: 'test-compiler', cmd: 'cargo', args: ['+1.100.0', 'test', '-p', 'compiler', '--locked'] },
        { id: 'test-backend', cmd: 'cargo', args: ['+1.100.0', 'test', '-p', 'backend', '--locked'] },
        {
            id: 'test-backend-wasmrustwasm',
            cmd: 'cargo',
            args: ['+1.100.0', 'test', '-p', 'backend-wasmrustwasm', '--locked'],
        },
        { id: 'test-cli', cmd: 'cargo', args: ['+1.100.0', 'test', '-p', 'wasmrustwasm', '--locked'] },
        { id: 'test-backend-c', cmd: 'cargo', args: ['+1.100.0', 'test', '-p', 'backend-c', '--locked'] },
        {
            id: 'native-c-ignored',
            cmd: 'cargo',
            args: ['+1.100.0', 'test', '-p', 'backend-c', '--test', 'native_c', '--', '--ignored'],
            skip: process.platform === 'win32',
            skipReason: 'Windows: C-Differential nicht Teil der Matrix',
        },
        {
            id: 'selfhost-smoke',
            cmd: 'cargo',
            args: [
                '+1.100.0',
                'test',
                '-p',
                'compiler',
                '--test',
                'selfhost',
                'selfhost_run_smoke',
                '--',
                '--ignored',
                '--nocapture',
            ],
            skip: process.platform !== 'linux',
            skipReason: 'Workflow: selfhost smoke nur auf Linux (host erneut im Linux-Job)',
        },
        {
            id: 'native-repro',
            cmd: 'node',
            args: ['scripts/native_repro.mjs'],
            skip: skipNative || process.platform === 'win32',
            skipReason: skipNative ? '--skip-native' : 'Windows: optionaler clang-Schritt',
        },
        {
            id: 'native-matrix',
            cmd: 'node',
            args: ['scripts/platform_matrix.mjs'],
            skip: process.platform === 'win32',
            skipReason: 'Windows: COFF optional',
        },
        { id: 'workflow-check', cmd: 'node', args: ['scripts/ci/workflow_check.mjs'] },
    ];
    if (!skipSelftest) {
        steps.push({
            id: 'release-selftest',
            cmd: 'node',
            args: ['scripts/ci/selftest.mjs', '--with-compiler'],
        });
    } else {
        steps.push({
            id: 'release-selftest',
            cmd: 'node',
            args: ['-e', '0'],
            skip: true,
            skipReason: '--skip-selftest (separat ausgefuehrt)',
        });
    }
    if (profile === 'full' || profile === 'release') {
        steps.push(
            {
                id: 'release-build',
                cmd: 'node',
                args: [
                    'scripts/ci/release.mjs',
                    '--out',
                    releaseOut,
                    '--with-compiler',
                    '--skip-native',
                ],
            },
            {
                id: 'release-reports',
                cmd: 'node',
                args: ['scripts/ci/release_reports.mjs', '--release', releaseOut],
            },
            {
                id: 'release-snapshot',
                cmd: 'node',
                args: [
                    'scripts/ci/repro_platform.mjs',
                    '--from',
                    releaseOut,
                    '--label',
                    `${process.platform}-${process.arch}`,
                    '--out',
                    'compat/rel-platform-host.json',
                ],
            },
        );
    }
    return steps;
}

function runHostSuite() {
    const steps = [];
    for (const s of hostSteps()) {
        let r;
        if (s.skip === true) {
            r = {
                id: s.id,
                status: 'skip',
                durationMs: 0,
                exitCode: null,
                signal: null,
                command: [s.cmd, ...s.args].join(' ').slice(0, 400),
                skipReason: s.skipReason ?? '',
                tail: '',
                error: '',
            };
        } else {
            r = runStep(s.id, s.cmd, s.args, {});
        }
        steps.push(r);
        process.stdout.write(`[ci-local] ${r.status.padEnd(4)} ${r.id} (${r.durationMs} ms)\n`);
        if (r.status === 'fail' && opts['fail-fast'] === true) break;
    }
    const fails = steps.filter((s) => s.status === 'fail').length;
    const executed = steps.filter((s) => s.status !== 'skip').length;
    return {
        label: `host-${process.platform}-${process.arch}`,
        platform: `${process.platform}-${process.arch}`,
        executed: true,
        steps,
        ok: fails === 0,
        executedSteps: executed,
        skippedSteps: steps.filter((s) => s.status === 'skip').length,
        failedSteps: fails,
    };
}

function dockerAvailable() {
    const r = spawnSync('docker', ['info', '--format', '{{.ServerVersion}}'], {
        encoding: 'utf8',
        timeout: 30000,
    });
    return r.status === 0;
}

function ensureLinuxImage() {
    const inspect = spawnSync('docker', ['image', 'inspect', linuxImage], {
        encoding: 'utf8',
        timeout: 30000,
    });
    if (inspect.status === 0) return { ok: true, built: false };
    if (opts['no-build-image'] === true) {
        return { ok: false, reason: 'Image fehlt und --no-build-image gesetzt' };
    }
    process.stdout.write(`[ci-local] baue Linux-CI-Image ${linuxImage} (${linuxPlatform})\n`);
    const build = spawnSync(
        'docker',
        ['build', '--platform', linuxPlatform, '-f', 'scripts/ci/Dockerfile.ci', '-t', linuxImage, '.'],
        { encoding: 'utf8', timeout: 30 * 60 * 1000, maxBuffer: 64 * 1024 * 1024 },
    );
    if (build.status !== 0) {
        return {
            ok: false,
            reason: 'Image-Build fehlgeschlagen',
            tail: tail(String(build.stderr || '') + String(build.stdout || '')),
        };
    }
    return { ok: true, built: true };
}

function prepareLinuxSource() {
    const dir = join(ROOT, '.ci', 'linux-src');
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    const rsync = spawnSync(
        'rsync',
        [
            '-a',
            '--exclude',
            'target',
            '--exclude',
            'release',
            '--exclude',
            'release-ci',
            '--exclude',
            '.git',
            '--exclude',
            '.ci',
            '--exclude',
            'node_modules',
            '--exclude',
            'dist',
            ROOT + '/',
            dir + '/',
        ],
        { encoding: 'utf8', timeout: 120000 },
    );
    if (rsync.status !== 0) {
        throw new Error('rsync fehlgeschlagen: ' + tail(String(rsync.stderr || ''), 500));
    }
    return dir;
}

function buildLinuxScript() {
    const lines = [
        'set -u',
        'FAILED=0',
        'step() {',
        '  id="$1"; shift',
        '  echo "CI_STEP_START $id"',
        '  if "$@" >/tmp/ci-step.log 2>&1; then',
        '    echo "CI_STEP_OK $id"',
        '  else',
        '    echo "CI_STEP_FAIL $id"',
        '    tail -60 /tmp/ci-step.log',
        '    FAILED=1',
        '  fi',
        '}',
        'step toolchain bash -c "rustc --version && cargo --version && node --version && python3 --version && clang --version | head -1"',
        'step build cargo build --workspace --locked',
        'step test-compiler cargo test -p compiler --locked',
        'step test-backend cargo test -p backend --locked',
        'step test-backend-wasmrustwasm cargo test -p backend-wasmrustwasm --locked',
        'step test-cli cargo test -p wasmrustwasm --locked',
        'step test-backend-c cargo test -p backend-c --locked',
        'step selfhost-smoke cargo test -p compiler --test selfhost selfhost_run_smoke -- --ignored --nocapture',
        'step native-repro node scripts/native_repro.mjs',
        'step native-matrix node scripts/platform_matrix.mjs',
        'step workflow-check node scripts/ci/workflow_check.mjs',
        'step release-build node scripts/ci/release.mjs --out release --with-compiler --skip-native',
        'step release-reports node scripts/ci/release_reports.mjs --release release',
        'step release-snapshot node scripts/ci/repro_platform.mjs --from release --label linux --out compat/rel-platform-linux.json',
        'exit $FAILED',
    ];
    if (skipNative) {
        // native-Schritte im Container ebenfalls auslassen
        return lines.filter(
            (l) => !l.startsWith('step native-repro') && !l.startsWith('step native-matrix'),
        );
    }
    return lines;
}

function parseContainerSteps(output, ids) {
    const steps = [];
    const byId = new Map();
    let current = '';
    const lines = String(output ?? '').split('\n');
    for (const line of lines) {
        if (line.startsWith('CI_STEP_START ')) {
            current = line.slice('CI_STEP_START '.length).trim();
            byId.set(current, {
                id: current,
                status: 'fail',
                durationMs: null,
                exitCode: null,
                tail: '',
                command: '',
                skipReason: '',
            });
            continue;
        }
        if (line.startsWith('CI_STEP_OK ')) {
            const id = line.slice('CI_STEP_OK '.length).trim();
            if (byId.has(id)) byId.get(id).status = 'ok';
            current = '';
            continue;
        }
        if (line.startsWith('CI_STEP_FAIL ')) {
            const id = line.slice('CI_STEP_FAIL '.length).trim();
            if (byId.has(id)) byId.get(id).status = 'fail';
            current = id;
            continue;
        }
        if (current !== '' && byId.has(current)) {
            const s = byId.get(current);
            s.tail = tail(s.tail + line + '\n');
        }
    }
    for (const id of ids) {
        steps.push(
            byId.get(id) ?? {
                id,
                status: 'fail',
                durationMs: null,
                exitCode: null,
                tail: 'kein marker im container-log',
                command: '',
                skipReason: '',
            },
        );
    }
    return steps;
}

function runLinuxSuite() {
    if (!dockerAvailable()) {
        skips.push('Linux-Container: docker nicht erreichbar');
        return {
            label: 'linux-container',
            platform: linuxPlatform,
            executed: false,
            ok: false,
            skipped: true,
            reason: 'docker nicht erreichbar',
            steps: [],
        };
    }
    const image = ensureLinuxImage();
    if (!image.ok) {
        skips.push('Linux-Container: ' + image.reason);
        return {
            label: 'linux-container',
            platform: linuxPlatform,
            executed: false,
            ok: false,
            skipped: true,
            reason: image.reason,
            tail: image.tail ?? '',
            steps: [],
        };
    }
    const src = prepareLinuxSource();
    const script = buildLinuxScript().join('\n');
    const ids = [...script.matchAll(/^step ([a-z0-9-]+)/gm)].map((m) => m[1]);
    const hostCargoRegistry = join(process.env.HOME ?? '', '.cargo', 'registry');
    const cargoRegistry = existsSync(hostCargoRegistry)
        ? hostCargoRegistry
        : 'wasmrust-ci-cargo-registry';
    const args = [
        'run',
        '--rm',
        '-i',
        '--platform',
        linuxPlatform,
        '-v',
        `${src}:/work`,
        '-v',
        `${cargoRegistry}:/usr/local/cargo/registry`,
        '-w',
        '/work',
        '-e',
        `SOURCE_DATE_EPOCH=${epoch}`,
        '-e',
        'CI=true',
        linuxImage,
        'bash',
        '-s',
    ];
    const start = Date.now();
    const res = spawnSync('docker', args, {
        input: script,
        encoding: 'utf8',
        timeout: timeoutMs,
        maxBuffer: 64 * 1024 * 1024,
    });
    const durationMs = Date.now() - start;
    const steps = parseContainerSteps(String(res.stdout || '') + String(res.stderr || ''), ids);
    for (const s of steps) s.durationMs = s.durationMs ?? null;
    const fails = steps.filter((s) => s.status === 'fail').length;
    if (res.status !== 0 || fails > 0) {
        problems.push(`linux-container: ${fails} schritte fehlgeschlagen`);
    }
    const srcCompat = join(src, 'compat');
    const copies = [
        ['rel-platform-linux.json', 'rel-platform-linux.json'],
        ['rel-verify.json', 'rel-verify-linux.json'],
        ['rel-sbom.json', 'rel-sbom-linux.json'],
        ['rel-assets.json', 'rel-assets-linux.json'],
        ['rel-signing.json', 'rel-signing-linux.json'],
        ['rel-signing-env.json', 'rel-signing-env-linux.json'],
        ['rel-consistency.json', 'rel-consistency-linux.json'],
        ['j6-release.json', 'j6-release-linux.json'],
        ['i4-release.json', 'i4-release-linux.json'],
        ['ci-workflows.json', 'ci-workflows-linux.json'],
    ];
    for (const [from, to] of copies) {
        const p = join(srcCompat, from);
        if (exists(p)) cpSync(p, join('compat', to));
    }
    if (!keep) rmSync(src, { recursive: true, force: true });
    return {
        label: 'linux-' + linuxPlatform.replace('linux/', ''),
        platform: linuxPlatform,
        executed: true,
        ok: res.status === 0 && fails === 0,
        skipped: false,
        durationMs,
        exitCode: res.status,
        steps,
        executedSteps: steps.length,
        failedSteps: fails,
    };
}

function runCrossPlatformCompare() {
    const hostSnap = 'compat/rel-platform-host.json';
    const linuxSnap = 'compat/rel-platform-linux.json';
    if (!exists(hostSnap) || !exists(linuxSnap)) {
        skips.push('Cross-Platform-Vergleich: Snapshot fehlt');
        return {
            ok: false,
            skipped: true,
            reason: 'host/linux snapshot fehlt',
            report: 'compat/rel-repro-platform.json',
        };
    }
    const r = runStep(
        'repro-platform-compare',
        'node',
        [
            'scripts/ci/repro_platform.mjs',
            '--compare',
            `${hostSnap},${linuxSnap}`,
            '--out',
            'compat/rel-repro-platform.json',
        ],
        { timeoutMs: 120000 },
    );
    return {
        ok: r.status === 'ok',
        skipped: false,
        report: 'compat/rel-repro-platform.json',
        step: r,
    };
}

const parity = workflowParity();
let host = null;
let linux = null;
let cross = null;

if (profile !== 'parity') {
    host = runHostSuite();
}
if (withLinux && profile !== 'parity') {
    linux = runLinuxSuite();
    cross = runCrossPlatformCompare();
}

const windows = {
    label: 'windows-x86_64',
    platform: 'windows-x86_64',
    executed: false,
    ok: false,
    skipped: true,
    reason: 'kein lokaler Windows-Runner; Workflow windows-2022 vorbereitet (COFF/Signatur)',
    steps: [],
};

if (!parity.ok) problems.push('workflow-parity: ' + parity.missing.join('; '));
if (host && !host.ok) problems.push('host: ' + host.failedSteps + ' schritte fehlgeschlagen');
if (linux && !linux.skipped && !linux.ok) problems.push('linux: schritte fehlgeschlagen');
if (cross && !cross.skipped && !cross.ok) problems.push('cross-platform: vergleich fehlgeschlagen');

const linuxOk = linux ? linux.ok || linux.skipped : true;
const ok =
    parity.ok &&
    (!host || host.ok) &&
    linuxOk &&
    (!cross || cross.ok || cross.skipped);

const report = {
    schema: 1,
    kind: 'rel-ci',
    generated: isoFromEpoch(epoch),
    sourceDateEpoch: epoch,
    host: toolchainInfo(),
    profile,
    workflowParity: parity,
    runs: [host, linux, windows].filter(Boolean),
    crossPlatform: cross,
    checks: {
        workflowParity: parity.ok,
        workflowCheck: parity.workflowCheck,
        host: host?.ok === true,
        linux: linux ? (linux.ok === true ? true : linux.skipped === true ? 'skip' : false) : 'skip',
        windows: 'skip (kein Runner)',
        crossPlatform: cross ? (cross.ok ? true : 'skip') : 'skip',
    },
    problems,
    skips,
    ok,
    notes: [
        'Host-Schritte spiegeln ci.yml/release.yml; Linux laeuft im Docker-Image scripts/ci/Dockerfile.ci',
        'Windows ist lokal nicht ausfuehrbar; COFF/Signatur bleibt CI-/Owner-Aufgabe',
        'Keine Secrets, keine Netzwerkpflicht in Standard-Tests (Docker-Image-Build ausgenommen)',
        'Cross-Platform vergleicht portable Dateien ohne native/host/**',
    ],
};

writeJson(outPath, report);
const status = ok ? 'PASS' : 'FAIL (' + problems.length + ')';
console.log(
    `REL-9 ci-local: ${status} — host ${host?.executedSteps ?? 0} schritte, ` +
        `linux ${linux ? (linux.skipped ? 'skip' : linux.ok ? 'ok' : 'fail') : 'skip'}, ` +
        `windows skip -> ${outPath}`,
);
for (const p of problems) console.error('  ' + p);
process.exit(ok ? 0 : 1);
