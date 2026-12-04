import { createBrowserBuilder } from '/build_client.mjs';
import { seedVfs, flushVfs, loadOpfs, saveOpfs, opfsAvailable } from '/vfs.mjs';
import { readFileChunked, previewWasm } from '/upload.mjs';
import { runSandboxTests } from '/sandbox_client.mjs';

const uiBuilder = createBrowserBuilder('/build_worker.mjs');
const editor = document.getElementById('editor');
const logs = document.getElementById('logs');
const uiDownload = document.getElementById('download');
const fileList = document.getElementById('filelist');
const enc = new TextEncoder();
const dec = new TextDecoder();

let project = {};
let activeFile = 'src/lib.rs';
window.__UI__ = { status: 'idle' };

function projectPaths() {
    return Object.keys(project).sort();
}

function renderFiles() {
    fileList.textContent = '';
    for (const p of projectPaths()) {
        const li = document.createElement('li');
        const b = document.createElement('button');
        b.textContent = p + (p === activeFile ? ' *' : '');
        b.addEventListener('click', () => {
            project[activeFile] = editor.value;
            activeFile = p;
            editor.value = project[p] || '';
            renderFiles();
        });
        li.appendChild(b);
        fileList.appendChild(li);
    }
}

function concatProject(files) {
    const paths = Object.keys(files);
    const ordered = [];
    if (paths.includes('src/lib.rs')) ordered.push('src/lib.rs');
    for (const p of paths.sort()) {
        if (p !== 'src/lib.rs') ordered.push(p);
    }
    let out = '';
    for (const p of ordered) {
        const text = String(files[p] || '');
        for (const line of text.split('\n')) {
            const t = line.trim();
            if (/^mod\s+[A-Za-z_][A-Za-z0-9_]*\s*;$/.test(t)) continue;
            out += line + '\n';
        }
    }
    return out;
}

async function saveProject() {
    const entries = projectPaths().map((p) => ({ path: p, data: enc.encode(project[p] || '') }));
    await saveOpfs(entries, 'builder-project');
}

async function loadProject() {
    const entries = await loadOpfs('builder-project');
    const m = {};
    for (const e of entries) m[e.path] = dec.decode(e.data);
    return m;
}

async function initProject() {
    try {
        const r = await fetch('/sample.rs');
        const sample = r.ok ? await r.text() : '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n }\n';
        project = { 'src/lib.rs': sample };
        try {
            const saved = await loadProject();
            if (Object.keys(saved).length > 0) project = saved;
        } catch (e) {
            logs.textContent = 'opfs-projekt nicht ladbar: ' + String((e && e.message) || e) + '\n';
        }
        activeFile = projectPaths()[0] || 'src/lib.rs';
        if (!project[activeFile]) project[activeFile] = '';
        editor.value = project[activeFile];
        renderFiles();
    } catch (e) {
        logs.textContent = 'init-fehler: ' + String((e && e.message) || e) + '\n';
    }
}
initProject();

document.getElementById('addfile').addEventListener('click', () => {
    const input = document.getElementById('newfile');
    let name = String(input.value || '').trim();
    if (!name || name.indexOf('..') >= 0 || name.startsWith('/')) return;
    if (!name.endsWith('.rs')) name += '.rs';
    if (name.indexOf('/') < 0) name = 'src/' + name;
    project[activeFile] = editor.value;
    if (!project[name]) project[name] = '';
    activeFile = name;
    editor.value = project[name];
    input.value = '';
    renderFiles();
});

window.__PROJECT__ = {
    setFiles(obj) {
        project = {};
        for (const k of Object.keys(obj)) project[k] = String(obj[k]);
        const ks = projectPaths();
        activeFile = ks.length > 0 ? ks[0] : 'src/lib.rs';
        if (!project[activeFile]) project[activeFile] = '';
        editor.value = project[activeFile];
        renderFiles();
        return projectPaths();
    },
    getFiles() {
        project[activeFile] = editor.value;
        const out = {};
        for (const p of Object.keys(project)) out[p] = project[p];
        return out;
    },
    async save() {
        project[activeFile] = editor.value;
        await saveProject();
        return projectPaths();
    },
    async reload() {
        const m = await loadProject();
        if (Object.keys(m).length > 0) project = m;
        activeFile = projectPaths()[0] || 'src/lib.rs';
        if (!project[activeFile]) project[activeFile] = '';
        editor.value = project[activeFile];
        renderFiles();
        return projectPaths();
    },
    async opfsPaths() {
        const e = await loadOpfs('builder-project');
        return e.map((x) => x.path).sort();
    },
};

document.getElementById('build').addEventListener('click', async () => {
    window.__UI__ = { status: 'building' };
    logs.textContent = 'starte build …\n';
    try {
        project[activeFile] = editor.value;
        const source = concatProject(project);
        const t0 = performance.now();
        const built = await uiBuilder.build(source, (phase) => {
            logs.textContent += 'phase: ' + phase + '\n';
        });
        const preview = await previewWasm(built.wasm, 'editor-result.wasm');
        const n = Number(document.getElementById('un').value);
        const runv = preview.instance.exports.run(n);
        uiDownload.href = preview.url;
        uiDownload.download = preview.downloadName;
        const editorBytes = enc.encode(editor.value).length;
        try {
            await saveProject();
        } catch (e) {
            logs.textContent += 'opfs-save fehler: ' + String((e && e.message) || e) + '\n';
        }
        logs.textContent +=
            'fertig: ' + preview.bytes + ' B, valid=' + preview.valid +
            ', run(' + n + ')=' + runv + '\n';
        window.__UI__ = {
            status: 'done',
            run: runv,
            n,
            bytes: preview.bytes,
            validated: preview.valid,
            downloadName: uiDownload.download,
            hasBlobUrl: String(uiDownload.href).startsWith('blob:'),
            buildMs: performance.now() - t0,
            editorBytes,
            files: projectPaths(),
            multiFile: projectPaths().length > 1,
            sourceBytes: enc.encode(source).length,
            logs: logs.textContent,
        };
    } catch (e) {
        window.__UI__ = { status: 'error', error: String((e && e.message) || e) };
        logs.textContent += 'fehler: ' + String((e && e.message) || e) + '\n';
    }
});

window.__RESULT__ = { status: 'running' };

(async () => {
    const out = document.getElementById('out');
    const builder = createBrowserBuilder('/build_worker.mjs');
    try {
        const sampleResp = await fetch('/sample.rs');
        if (!sampleResp.ok) throw new Error('sample.rs: HTTP ' + sampleResp.status);
        const src = await sampleResp.text();

        const phases = [];
        const t0 = performance.now();
        const built = await builder.build(src, (phase) => phases.push(phase));
        const buildMs = performance.now() - t0;
        const wasm = built.wasm;
        const { instance } = await WebAssembly.instantiate(wasm, {});
        const v0 = instance.exports.run(0);
        const v5 = instance.exports.run(5);

        let aborted = false;
        try {
            const p = builder.build(src, () => {});
            builder.cancel();
            await p;
        } catch (e) {
            aborted = e && e.name === 'BuildAbortError';
        }
        const rebuilt = await builder.build(src, () => {});
        const rebuiltModule = await WebAssembly.instantiate(rebuilt.wasm, {});
        const rv5 = rebuiltModule.instance.exports.run(5);
        const rebuildOk = rv5 === v5;

        const uploadFile = new File([new TextEncoder().encode(src)], 'sample.rs', {
            type: 'text/plain',
        });
        const progressEvents = [];
        const uploaded = await readFileChunked(uploadFile, 64, (p) => progressEvents.push(p));
        const uploadedText = new TextDecoder().decode(uploaded.bytes);
        const uploadedBuilt = await builder.build(uploadedText, () => {});
        const upMod = await WebAssembly.instantiate(uploadedBuilt.wasm, {});
        const upRun5 = upMod.instance.exports.run(5);
        const expectedBytes = new TextEncoder().encode(src);
        let sameBytes = expectedBytes.length === uploaded.bytes.length;
        for (let i = 0; i < expectedBytes.length && sameBytes; i++) {
            if (expectedBytes[i] !== uploaded.bytes[i]) sameBytes = false;
        }
        const preview = await previewWasm(uploadedBuilt.wasm, 'result.wasm');
        const previewRun5 = preview.instance ? preview.instance.exports.run(5) : null;
        const dl = document.createElement('a');
        dl.href = preview.url;
        dl.download = preview.downloadName;
        dl.textContent = 'Download result.wasm';
        dl.id = 'download';
        document.body.appendChild(dl);
        const upload = {
            ok:
                uploaded.total === uploadFile.size &&
                sameBytes &&
                uploaded.chunks === Math.ceil(uploadFile.size / 64) &&
                progressEvents.length === uploaded.chunks &&
                upRun5 === v5,
            bytes: uploaded.total,
            chunks: uploaded.chunks,
            progressEvents: progressEvents.length,
            sameBytes,
            run5: upRun5,
        };
        const previewRes = {
            ok:
                preview.valid &&
                preview.magic &&
                preview.bytes === uploadedBuilt.wasm.length &&
                previewRun5 === v5 &&
                dl.download === 'result.wasm',
            bytes: preview.bytes,
            magic: preview.magic,
            validated: preview.valid,
            run5: previewRun5,
            downloadName: dl.download,
            hasUrl: preview.url.startsWith('blob:'),
        };

        const vfsSrc = await (await fetch('/vfs_sample.rs')).text();
        const vfsBuilt = await builder.build(vfsSrc, () => {});
        const vfsMod = await WebAssembly.instantiate(vfsBuilt.wasm, {});
        const vfsInst = vfsMod.instance;
        let vfs = { ok: false, backend: 'memory', step: 'start' };
        try {
            let entries;
            let backend = 'memory';
            try {
                await saveOpfs([{ path: 'in.txt', data: new TextEncoder().encode('hallo') }], 'browser-smoke');
                entries = await loadOpfs('browser-smoke');
                backend = 'opfs';
            } catch (e) {
                entries = [{ path: 'in.txt', data: new TextEncoder().encode('hallo') }];
                backend = 'memory';
            }
            vfs.step = 'seed';
            const seeded = seedVfs(vfsInst, entries);
            vfs.step = 'run';
            const vfsRun = vfsInst.exports.run(5);
            vfs.step = 'flush';
            const flushed = flushVfs(vfsInst);
            const outEnt = flushed.find((x) => x.path === 'out.txt');
            const outText = outEnt ? new TextDecoder().decode(outEnt.data) : '';
            let opfsRoundtrip = false;
            if (backend === 'opfs') {
                vfs.step = 'opfs-save';
                await saveOpfs(flushed, 'browser-smoke');
                const back = await loadOpfs('browser-smoke');
                const bo = back.find((x) => x.path === 'out.txt');
                opfsRoundtrip = !!bo && new TextDecoder().decode(bo.data) === 'hallo-5';
            }
            vfs = {
                ok: vfsRun === 3 && outText === 'hallo-5',
                backend,
                seeded,
                entryCount: entries.length,
                run: vfsRun,
                outText,
                flushed: flushed.map((x) => x.path),
                opfsRoundtrip,
                step: 'done',
            };
        } catch (e) {
            vfs = { ok: false, backend: 'fehler', error: String((e && e.stack) || e), step: vfs.step };
        }

        let big = { ok: false, skipped: true };
        try {
            const bigResp = await fetch('/big_sample.rs');
            if (bigResp.ok) {
                const bigSrc = await bigResp.text();
                const tBig = performance.now();
                const bigBuilt = await builder.build(bigSrc, () => {});
                const wallMs = performance.now() - tBig;
                const bigMod = await WebAssembly.instantiate(bigBuilt.wasm, {});
                const bigRun = bigMod.instance.exports.run;
                const bigRun5 = typeof bigRun === 'function' ? bigRun(5) : null;
                big = {
                    ok: true,
                    inputBytes: new TextEncoder().encode(bigSrc).length,
                    wasmBytes: bigBuilt.wasm.length,
                    compileMs: bigBuilt.compileMs,
                    wallMs,
                    initialBytes: bigBuilt.initialMemoryBytes,
                    peakBytes: bigBuilt.peakMemoryBytes,
                    run5: bigRun5,
                };
            }
        } catch (e) {
            big = { ok: false, error: String((e && e.stack) || e) };
        }

        let stress = { skipped: true };
        try {
            const sq = new URLSearchParams(location.search);
            if (sq.get('stress') === '1') {
                const n = Math.max(1, Math.min(50000, Number(sq.get('stressN') || '20000')));
                let stressSrc = '';
                for (let i = 0; i < n; i++) {
                    stressSrc += 'pub fn f' + i + '(x: i32) -> i32 { x + ' + (i % 97) + ' }\n';
                }
                stressSrc += '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\nlet mut r: i32 = 0;\n';
                for (let i = 0; i < n; i++) stressSrc += 'r += f' + i + '(n);\n';
                stressSrc += 'r\n}\n';
                const tStress = performance.now();
                const stressBuilt = await builder.build(stressSrc, () => {});
                stress = {
                    ok: true,
                    functions: n,
                    inputBytes: new TextEncoder().encode(stressSrc).length,
                    wasmBytes: stressBuilt.wasm.length,
                    compileMs: stressBuilt.compileMs,
                    wallMs: performance.now() - tStress,
                    initialBytes: stressBuilt.initialMemoryBytes,
                    peakBytes: stressBuilt.peakMemoryBytes,
                };
            }
        } catch (e) {
            stress = { ok: false, error: String((e && e.stack) || e) };
        }
        builder.terminate();

        let cspProbe = { evalBlocked: false, inlineBlocked: false };
        try {
            eval('1+1');
        } catch (e) {
            cspProbe.evalBlocked = true;
        }
        try {
            const probe = document.createElement('script');
            probe.textContent = 'window.__INLINE_RAN = 1;';
            document.body.appendChild(probe);
            probe.remove();
            await new Promise((r) => setTimeout(r, 50));
            cspProbe.inlineBlocked = !window.__INLINE_RAN;
            delete window.__INLINE_RAN;
        } catch (e) {
            cspProbe.inlineBlocked = true;
        }
        const sandbox = await runSandboxTests(
            '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\n    n * 7 + 1\n}\n'
        );
        const sandboxOk =
            sandbox.ok && cspProbe.evalBlocked && cspProbe.inlineBlocked;
        const res = {
            status: 'ok',
            csp: cspProbe,
            sandbox: { ...sandbox, cspOk: cspProbe.evalBlocked && cspProbe.inlineBlocked, ok: sandboxOk },
            browser: navigator.userAgent,
            wasmBytes: wasm.length,
            buildMs,
            compileMs: built.compileMs,
            run0: v0,
            run5: v5,
            guestMemoryBytes: built.guestMemoryBytes,
            initialMemoryBytes: built.initialMemoryBytes,
            peakMemoryBytes: built.peakMemoryBytes,
            big,
            stress,
            worker: {
                phases,
                aborted,
                rebuildOk,
                rebuildRun5: rv5,
            },
            vfs,
            upload,
            preview: previewRes,
        };
        window.__RESULT__ = res;
        out.textContent = JSON.stringify(res, null, 2);
    } catch (e) {
        builder.terminate();
        window.__RESULT__ = { status: 'error', error: String((e && e.stack) || e) };
        out.textContent = 'fehler: ' + String((e && e.message) || e);
    }
})();
