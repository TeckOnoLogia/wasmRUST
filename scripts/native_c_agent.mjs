import { execFileSync } from 'node:child_process';
import {
    copyFileSync,
    existsSync,
    mkdtempSync,
    mkdirSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { readZip, writeZipStore } from './selfhost_zip.mjs';

function crateName(project) {
    const manifest = project.get('Cargo.toml');
    if (!manifest) throw new Error('project: Cargo.toml missing');
    const text = manifest.toString('utf8');
    const m = text.match(/name\s*=\s*"([^"]+)"/);
    if (!m) throw new Error('project: crate name missing in Cargo.toml');
    return m[1];
}

function stripPrefix(project) {
    if (project.has('Cargo.toml')) return project;
    const tops = new Set();
    for (const key of project.keys()) {
        const i = key.indexOf('/');
        if (i > 0) tops.add(key.slice(0, i));
    }
    let found = null;
    for (const top of tops) {
        if (project.has(top + '/Cargo.toml')) {
            if (found !== null) throw new Error('zip: multiple top-level folders with Cargo.toml');
            found = top;
        }
    }
    if (found === null) throw new Error('zip: no Cargo.toml in root or a top-level folder');
    const out = new Map();
    for (const [key, value] of project) {
        if (key.startsWith(found + '/')) out.set(key.slice(found.length + 1), value);
    }
    return out;
}

function mainStub(exportName) {
    return [
        '#include <stdint.h>',
        '#include <stdio.h>',
        '#include <stdlib.h>',
        '#include <inttypes.h>',
        '',
        `extern int32_t ${exportName}(int32_t);`,
        '',
        'int main(int argc, char **argv) {',
        '    int32_t n = argc > 1 ? (int32_t)atoi(argv[1]) : 0;',
        `    printf("%d\\n", ${exportName}(n));`,
        '    return 0;',
        '}',
        '',
    ].join('\n');
}

function infoPlist(name) {
    return [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">',
        '<plist version="1.0">',
        '<dict>',
        '  <key>CFBundleName</key>',
        `  <string>${name}</string>`,
        '  <key>CFBundleIdentifier</key>',
        `  <string>com.example.${name}</string>`,
        '  <key>CFBundleExecutable</key>',
        `  <string>${name}</string>`,
        '  <key>CFBundlePackageType</key>',
        '  <string>APPL</string>',
        '  <key>CFBundleVersion</key>',
        '  <string>0.1.0</string>',
        '  <key>CFBundleShortVersionString</key>',
        '  <string>0.1.0</string>',
        '  <key>NSHighResolutionCapable</key>',
        '  <true/>',
        '</dict>',
        '</plist>',
        '',
    ].join('\n');
}

export function nativeC(cliBinary, projectZip, outDir, options = {}) {
    const cc = options.cc ?? 'clang';
    const target = options.target ?? '';
    const cross = target !== '';
    const timeoutMs = Number(options.timeoutMs ?? 0);
    const maxZipBytes = Number(options.maxZipBytes ?? 0);
    if (maxZipBytes > 0 && statSync(projectZip).size > maxZipBytes) {
        throw new Error('project ZIP too large: ' + statSync(projectZip).size + ' > ' + maxZipBytes);
    }
    const runTool = (cmd, args, opts = {}) =>
        execFileSync(cmd, args, {
            ...opts,
            env: {
                ...process.env,
                SOURCE_DATE_EPOCH: process.env.SOURCE_DATE_EPOCH ?? '0',
                ZERO_AR_DATE: '1',
            },
            ...(timeoutMs > 0 ? { timeout: timeoutMs } : {}),
        });
    const project = stripPrefix(readZip(readFileSync(projectZip)));
    const name = options.name ?? crateName(project);
    const work = mkdtempSync(join(tmpdir(), 'wasmrustwasm-native-c-'));
    try {
        mkdirSync(outDir, { recursive: true });
        const cFile = join(work, 'native.c');
        runTool(cliBinary, ['emit-c', projectZip, '-o', cFile], { stdio: 'pipe' });
        const safe = target.replace(/[^a-z0-9\-_.]/gi, '_');
        const obj = cross ? join(outDir, `${name}_${safe}.o`) : join(work, 'native.o');
        const compileArgs = [
            '-std=c11',
            '-O2',
            '-fPIC',
            ...(cross ? ['-target', target, '-ffreestanding', '-DRT_FREESTANDING'] : []),
            '-c',
            '-o',
            obj,
            cFile,
        ];
        runTool(cc, compileArgs, { stdio: 'pipe' });
        let lib = '';
        if (!cross) {
            const ext = process.platform === 'darwin' ? 'dylib' : 'so';
            lib = join(outDir, `lib${name}.${ext}`);
            runTool(cc, ['-std=c11', '-O2', '-shared', '-fPIC', '-o', lib, cFile], {
                stdio: 'pipe',
            });
        }
        const ar = process.platform === 'win32' ? 'llvm-ar' : 'ar';
        const arExt = cross
            ? target.includes('windows')
                ? 'lib'
                : 'a'
            : process.platform === 'win32'
              ? 'lib'
              : 'a';
        const statBasename = cross ? `${name}_${safe}.${arExt}` : `lib${name}.${arExt}`;
        const stat = join(outDir, statBasename);
        runTool(ar, ['rcs', stat, obj], { stdio: 'pipe' });
        let binary = '';
        let value = null;
        let app = '';
        if (options.mainRun) {
            if (cross) {
                throw new Error('cross-binary: requires zig (build-native --link); object/archive were created');
            }
            const stub = join(work, 'main.c');
            writeFileSync(stub, mainStub(options.mainRun));
            binary = join(outDir, name);
            runTool(cc, ['-std=c11', '-O2', '-o', binary, cFile, stub], { stdio: 'pipe' });
            if (options.app) {
                if (process.platform !== 'darwin') {
                    throw new Error('app-bundle: only supported on macOS');
                }
                app = join(outDir, name + '.app');
                const macos = join(app, 'Contents', 'MacOS');
                mkdirSync(macos, { recursive: true });
                const exe = join(macos, name);
                copyFileSync(binary, exe);
                writeFileSync(join(app, 'Contents', 'Info.plist'), infoPlist(name));
                writeFileSync(join(app, 'Contents', 'PkgInfo'), 'APPL????');
            }
            if (options.runArgs !== undefined) {
                const text = runTool(
                    app !== '' ? join(app, 'Contents', 'MacOS', name) : binary,
                    options.runArgs.map(String)
                ).toString().trim();
                value = Number(text);
                if (Number.isNaN(value)) throw new Error('agent: binary output is not a number: ' + text);
            }
        }
        return { name, lib, staticLib: stat, object: obj, binary, value, cFile, app, target };
    } finally {
        rmSync(work, { recursive: true, force: true });
    }
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const argv = process.argv.slice(2);
    if (argv.length === 0) {
        const cliBinary = join(process.env.CARGO_TARGET_DIR ?? 'target', 'debug', 'wasmrustwasm');
        if (!existsSync(cliBinary)) {
            console.error('aufruf: node native_c_agent.mjs <wasmrustwasm-cli> <in.zip> <out-dir> [...]');
            console.error('self-test: CLI missing: ' + cliBinary + ' (cargo build --workspace)');
            process.exit(2);
        }
        const work = mkdtempSync(join(tmpdir(), 'wasmrustwasm-agent-self-'));
        try {
            const zip = join(work, 'demo.zip');
            writeFileSync(
                zip,
                writeZipStore([
                    {
                        name: 'Cargo.toml',
                        data: Buffer.from('[package]\nname = "agentdemo"\nversion = "0.1.0"\nedition = "2021"\n'),
                    },
                    {
                        name: 'src/lib.rs',
                        data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
                    },
                ]),
            );
            const out = nativeC(cliBinary, zip, join(work, 'out'), {
                mainRun: 'run',
                runArgs: [5],
                app: process.platform === 'darwin',
            });
            const bits = [`name=${out.name}`, `lib=${out.lib}`, `static=${out.staticLib}`];
            if (out.binary) bits.push(`bin=${out.binary}`);
            if (out.app) bits.push(`app=${out.app}`);
            bits.push(`wert=${out.value}`);
            console.log('OK selbsttest ' + bits.join(' '));
            process.exit(out.value === 6 ? 0 : 1);
        } catch (e) {
            console.error('selbsttest: ' + String(e && e.message ? e.message : e));
            process.exit(1);
        } finally {
            rmSync(work, { recursive: true, force: true });
        }
    }
    if (argv.length < 3) {
        console.error(
            'aufruf: node native_c_agent.mjs <wasmrustwasm-cli> <in.zip> <out-dir> [--main-run fn] [--arg n] [--expect n] [--app] [--cc clang] [--target triple] [--timeout-ms n] [--max-zip-bytes n]',
        );
        process.exit(2);
    }
    const [cliBinary, inZip, outDir] = argv;
    let mainRun = '';
    let runArgs;
    let cc = 'clang';
    let expect = null;
    let app = false;
    let timeoutMs = 0;
    let maxZipBytes = 0;
    let target = '';
    for (let i = 3; i < argv.length; i++) {
        if (argv[i] === '--main-run') mainRun = argv[++i];
        else if (argv[i] === '--arg') {
            runArgs = runArgs ?? [];
            runArgs.push(Number(argv[++i]));
        } else if (argv[i] === '--expect') expect = Number(argv[++i]);
        else if (argv[i] === '--app') app = true;
        else if (argv[i] === '--cc') cc = argv[++i];
        else if (argv[i] === '--target') target = argv[++i];
        else if (argv[i] === '--timeout-ms') timeoutMs = Number(argv[++i]);
        else if (argv[i] === '--max-zip-bytes') maxZipBytes = Number(argv[++i]);
        else {
            console.error('unbekannte option: ' + argv[i]);
            process.exit(2);
        }
    }
    try {
        const out = nativeC(cliBinary, inZip, outDir, {
            mainRun,
            runArgs,
            cc,
            app,
            target,
            timeoutMs,
            maxZipBytes,
        });
        const bits = [`name=${out.name}`];
        if (out.target) bits.push(`target=${out.target}`);
        bits.push(`object=${out.object}`, `static=${out.staticLib}`);
        if (out.lib) bits.push(`lib=${out.lib}`);
        if (out.binary) bits.push(`bin=${out.binary}`);
        if (out.app) bits.push(`app=${out.app}`);
        if (out.value !== null) bits.push(`wert=${out.value}`);
        console.log('OK ' + bits.join(' '));
        if (expect !== null && out.value !== expect) process.exit(1);
    } catch (e) {
        console.error(String(e && e.message ? e.message : e));
        process.exit(1);
    }
}
