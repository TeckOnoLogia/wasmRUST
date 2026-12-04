import { existsSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const PROC_MACRO = [
    'serde_derive',
    'syn',
    'quote',
    'proc-macro2',
    'darling',
    'darling_core',
    'async-trait',
];
const HEAVY = ['tauri', 'tauri-build', 'wry', 'tokio', 'windows', 'windows-sys', 'objc2', 'jni', 'bevy', 'egui', 'eframe'];

function parseDeps(text) {
    const deps = [];
    let section = '';
    const lines = text.split('\n');
    for (const raw of lines) {
        const line = raw.trim();
        if (line === '' || line.startsWith('#')) continue;
        if (line.startsWith('[') && line.endsWith(']')) {
            section = line.slice(1, -1);
            continue;
        }
        if (!section.endsWith('dependencies')) continue;
        const eq = line.indexOf('=');
        if (eq < 0) continue;
        const name = line.slice(0, eq).trim();
        const value = line.slice(eq + 1).trim();
        const pathDep = value.includes('path') || value.startsWith('{ path');
        deps.push({ name, value, path: pathDep });
    }
    return deps;
}

export function probeCargo(input) {
    let manifest = input;
    if (existsSync(input) && statSync(input).isDirectory()) {
        manifest = join(input, 'Cargo.toml');
    }
    if (!existsSync(manifest)) {
        throw new Error('Cargo.toml nicht gefunden: ' + manifest);
    }
    const text = readFileSync(manifest, 'utf8');
    const nameMatch = text.match(/^\s*name\s*=\s*"([^"]+)"/m);
    const editionMatch = text.match(/^\s*edition\s*=\s*"([^"]+)"/m);
    const deps = parseDeps(text);
    const dir = manifest.slice(0, manifest.lastIndexOf('/'));
    const buildScript = existsSync(join(dir, 'build.rs'));
    const lockfile = existsSync(join(dir, 'Cargo.lock'));
    const procMacroDeps = deps.filter((d) => PROC_MACRO.includes(d.name)).map((d) => d.name);
    const heavyDeps = deps.filter((d) => HEAVY.includes(d.name)).map((d) => d.name);
    const pathDeps = deps.filter((d) => d.path).map((d) => d.name);
    let tier = 'T3';
    let reason = 'registry-abhängigkeiten';
    if (heavyDeps.length > 0) {
        tier = 'T4';
        reason = 'plattform-/öko-abhängig: ' + heavyDeps.join(', ');
    } else if (buildScript || procMacroDeps.length > 0) {
        tier = 'T4';
        reason = buildScript ? 'build.rs vorhanden' : 'proc-macro-abhängig: ' + procMacroDeps.join(', ');
    } else if (deps.length === 0) {
        tier = 'T0';
        reason = 'keine abhängigkeiten';
    } else if (pathDeps.length === deps.length) {
        tier = 'T1';
        reason = 'nur path-abhängigkeiten';
    }
    return {
        manifest,
        name: nameMatch ? nameMatch[1] : '',
        edition: editionMatch ? editionMatch[1] : '',
        tier,
        reason,
        buildScript,
        lockfile,
        dependencies: deps.map((d) => d.name),
        pathDependencies: pathDeps,
        procMacroDependencies: procMacroDeps,
        heavyDependencies: heavyDeps,
        ownCompiler: tier === 'T0' || tier === 'T1',
    };
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const input = process.argv[2];
    if (!input) {
        console.error('aufruf: node cargo_probe.mjs <Cargo.toml|verzeichnis>');
        process.exit(2);
    }
    try {
        const r = probeCargo(input);
        console.log(JSON.stringify(r, null, 2));
    } catch (e) {
        console.error(String(e && e.message ? e.message : e));
        process.exit(1);
    }
}
