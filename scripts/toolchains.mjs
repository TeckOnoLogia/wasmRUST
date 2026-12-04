import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { homedir } from 'node:os';
import { pathToFileURL } from 'node:url';

function has(cmd) {
    try {
        execFileSync('sh', ['-c', 'command -v ' + cmd], { stdio: 'ignore' });
        return true;
    } catch {
        return false;
    }
}

function ndkRoot() {
    const env = process.env.ANDROID_NDK_HOME ?? process.env.ANDROID_NDK_ROOT;
    if (env !== undefined && env !== '' && existsSync(env)) return env;
    const sdk = join(homedir(), 'Library', 'Android', 'sdk', 'ndk');
    if (existsSync(sdk)) {
        const dirs = readdirSync(sdk).sort();
        if (dirs.length > 0) return join(sdk, dirs[dirs.length - 1]);
    }
    return '';
}

export function toolchainInfo() {
    const ndk = ndkRoot();
    const clang = has('clang');
    const rustc = has('rustc');
    const cargo = has('cargo');
    const mingw = has('x86_64-w64-mingw32-gcc');
    const zig = has('zig');
    const ar = has('ar');
    const llvmAr = has('llvm-ar');
    const tauri = has('cargo-tauri') || has('tauri');
    const wasmBindgen = has('wasm-bindgen');
    return {
        platform: process.platform,
        arch: process.arch,
        node: process.version,
        clang,
        rustc,
        cargo,
        zig,
        mingw,
        ar,
        llvmAr,
        ndk: ndk !== '',
        ndkPath: ndk,
        tauri,
        wasmBindgen,
        targets: {
            wasm32: true,
            nativeC: clang,
            nativeArchive: ar || llvmAr,
            nativeShared: clang,
            windowsMingw: mingw,
            windowsClang: clang && zig,
            linuxZig: zig,
            crossShared: clang && zig,
            crossLink: clang && zig,
            android: ndk !== '' && clang,
            tauri: tauri && rustc && cargo,
        },
    };
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    console.log(JSON.stringify(toolchainInfo(), null, 2));
}
