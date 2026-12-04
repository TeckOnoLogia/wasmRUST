#!/usr/bin/env node
// REL-3: CycloneDX-SBOM + Provenienz + Lizenzübersicht aus Cargo.lock/metadata.
// Deterministisch: Zeitstempel aus SOURCE_DATE_EPOCH, Seriennummer aus dem
// Quell-Digest, keine absoluten Pfade.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import {
    ensureSourceDateEpoch,
    exists,
    fileInfo,
    isoFromEpoch,
    parseArgs,
    readJson,
    sha256File,
    sourceDigest,
    toolchainInfo,
    uuidFromDigest,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const releaseDir = String(opts.release ?? 'release');
const reportPath = String(opts.report ?? 'compat/rel-sbom.json');
const extraOut = typeof opts.out === 'string' ? opts.out : '';
const writeRelease = opts.write === true;
const epoch = ensureSourceDateEpoch();
const timestamp = typeof opts.timestamp === 'string' ? opts.timestamp : isoFromEpoch(epoch);

function cargoMetadata() {
    const base = ['metadata', '--offline', '--locked', '--format-version', '1'];
    const run = (args) =>
        JSON.parse(
            execFileSync('cargo', args, {
                encoding: 'utf8',
                stdio: ['ignore', 'pipe', 'pipe'],
                maxBuffer: 64 * 1024 * 1024,
            }),
        );
    try {
        return run(['+1.100.0', ...base]);
    } catch {
        try {
            return run(base);
        } catch (e) {
            try {
                return run(['metadata', '--locked', '--format-version', '1']);
            } catch (e2) {
                throw new Error('cargo metadata failed: ' + String(e2.message ?? e2).slice(0, 300));
            }
        }
    }
}

const meta = cargoMetadata();
const version = readFileSync('VERSION', 'utf8').trim();
const digest = sourceDigest(process.cwd());
const toolchain = toolchainInfo();
const zigManifest = exists('toolchains/zig.json') ? readJson('toolchains/zig.json') : null;
const releaseAssets = exists(join(releaseDir, 'ASSETS.json'))
    ? readJson(join(releaseDir, 'ASSETS.json'))
    : null;

const packageById = new Map(meta.packages.map((p) => [p.id, p]));
const nodeById = new Map((meta.resolve?.nodes ?? []).map((n) => [n.id, n]));
const workspace = new Set(meta.workspace_members ?? []);
const keep = new Set(workspace);
const queue = [...workspace];
while (queue.length > 0) {
    const id = queue.shift();
    const node = nodeById.get(id);
    if (!node) continue;
    for (const dep of node.deps ?? []) {
        const kinds = dep.dep_kinds ?? [];
        const normal = kinds.length === 0 || kinds.some((k) => k.kind !== 'dev');
        if (normal && !keep.has(dep.pkg)) {
            keep.add(dep.pkg);
            queue.push(dep.pkg);
        }
    }
}

function purl(p) {
    return `pkg:cargo/${encodeURIComponent(p.name)}@${encodeURIComponent(p.version)}`;
}

function licenseEntry(expr) {
    if (!expr) return { license: { name: 'NOASSERTION' } };
    return { expression: expr };
}

const components = [];
const unknown = [];
for (const id of [...keep].sort()) {
    const p = packageById.get(id);
    if (!p) continue;
    if (workspace.has(id)) continue; // Workspace-Crates sind eigene Komponenten unten
    if (!p.license) unknown.push(`${p.name}@${p.version}`);
    components.push({
        type: 'library',
        'bom-ref': purl(p),
        name: p.name,
        version: p.version,
        purl: purl(p),
        scope: 'required',
        licenses: [licenseEntry(p.license)],
        properties: [
            { name: 'wasmrust:source', value: p.source ?? 'workspace' },
            ...(p.checksum ? [{ name: 'wasmrust:checksum', value: p.checksum }] : []),
        ],
    });
}
components.sort((a, b) => a['bom-ref'].localeCompare(b['bom-ref']));

const workspaceComponents = [...workspace]
    .map((id) => packageById.get(id))
    .filter(Boolean)
    .sort((a, b) => purl(a).localeCompare(purl(b)))
    .map((p) => ({
        type: 'library',
        'bom-ref': purl(p),
        name: p.name,
        version: p.version,
        purl: purl(p),
        scope: 'required',
        licenses: [licenseEntry(p.license)],
        properties: [{ name: 'wasmrust:workspace', value: 'true' }],
    }));

const toolchainComponents = [];
if (zigManifest) {
    const zigRef = `pkg:generic/zig@${zigManifest.version}`;
    toolchainComponents.push({
        type: 'library',
        'bom-ref': zigRef,
        name: 'zig',
        version: zigManifest.version,
        purl: zigRef,
        scope: 'optional',
        licenses: [{ expression: zigManifest.license || 'MIT' }],
        properties: [
            { name: 'wasmrust:toolchain-addon', value: 'true' },
            { name: 'wasmrust:toolchain-source', value: 'toolchains/zig.json' },
            { name: 'wasmrust:toolchain-sha256', value: sha256File('toolchains/zig.json') },
            { name: 'wasmrust:toolchain-hosts', value: String(Object.keys(zigManifest.urls ?? {}).length) },
            { name: 'wasmrust:toolchain-targets', value: String((zigManifest.targets ?? []).length) },
            { name: 'wasmrust:toolchain-binary-included', value: 'false' },
        ],
    });
}

const allComponents = [...workspaceComponents, ...toolchainComponents, ...components];
const keptRefs = new Set(allComponents.map((c) => c['bom-ref']));
const dependencies = [];
for (const id of [...keep].sort()) {
    const node = nodeById.get(id);
    if (!node) continue;
    const p = packageById.get(id);
    if (!p) continue;
    const ref = purl(p);
    if (!keptRefs.has(ref)) continue;
    const deps = (node.deps ?? [])
        .filter((d) => (d.dep_kinds ?? []).length === 0 || (d.dep_kinds ?? []).some((k) => k.kind !== 'dev'))
        .map((d) => packageById.get(d.pkg))
        .filter(Boolean)
        .map((d) => purl(d))
        .filter((r) => keptRefs.has(r))
        .sort();
    if (deps.length > 0) dependencies.push({ ref, dependsOn: deps });
}
dependencies.sort((a, b) => a.ref.localeCompare(b.ref));

const rootRef = `pkg:generic/wasmrustwasm@${version}`;
const serial = uuidFromDigest(digest.digest + version);
const tools = [{ vendor: 'wasmRUST', name: 'scripts/ci/sbom.mjs', version: '1' }];
if (toolchain.rustc) {
    tools.push({
        vendor: 'rust-lang',
        name: 'rustc',
        version: toolchain.rustc.replace(/^rustc\s+/, ''),
    });
}
if (toolchain.cargo) {
    tools.push({
        vendor: 'rust-lang',
        name: 'cargo',
        version: toolchain.cargo.replace(/^cargo\s+/, ''),
    });
}
if (toolchain.node) tools.push({ vendor: 'nodejs', name: 'node', version: toolchain.node });
if (toolchain.clang) {
    tools.push({
        vendor: 'llvm',
        name: 'clang',
        version: toolchain.clang.replace(/^.*clang version\s+/, ''),
    });
}
if (toolchain.python3) {
    tools.push({
        vendor: 'python',
        name: 'python3',
        version: toolchain.python3.replace(/^Python\s+/, ''),
    });
}
if (toolchain.zig) tools.push({ vendor: 'ziglang', name: 'zig', version: toolchain.zig });
const cdx = {
    bomFormat: 'CycloneDX',
    specVersion: '1.5',
    serialNumber: `urn:uuid:${serial}`,
    version: 1,
    metadata: {
        timestamp,
        tools,
        component: {
            type: 'application',
            'bom-ref': rootRef,
            name: 'wasmrustwasm',
            version,
            description: 'Rust subset compiler with a direct Wasm emitter',
            licenses: [{ expression: 'MIT OR Apache-2.0' }],
            properties: [
                { name: 'wasmrust:version', value: version },
                { name: 'wasmrust:license', value: 'MIT OR Apache-2.0' },
                { name: 'wasmrust:source-digest', value: digest.digest },
                { name: 'wasmrust:source-files', value: String(digest.files) },
                { name: 'wasmrust:rustc', value: toolchain.rustc || 'unknown' },
                { name: 'wasmrust:cargo', value: toolchain.cargo || 'unknown' },
                { name: 'wasmrust:node', value: toolchain.node || 'unknown' },
                { name: 'wasmrust:clang', value: toolchain.clang || 'unknown' },
                { name: 'wasmrust:os', value: toolchain.os },
                { name: 'wasmrust:arch', value: toolchain.arch },
                {
                    name: 'wasmrust:toolchain-addon',
                    value: zigManifest ? `zig@${zigManifest.version}` : 'none',
                },
                {
                    name: 'wasmrust:toolchain-addon-sha256',
                    value: zigManifest ? sha256File('toolchains/zig.json') : '',
                },
                {
                    name: 'wasmrust:asset-targets',
                    value: String(releaseAssets?.native?.targets?.length ?? 0),
                },
            ],
        },
        properties: [
            { name: 'wasmrust:source-date-epoch', value: String(epoch) },
            { name: 'wasmrust:ci', value: toolchain.ci ? 'true' : 'false' },
        ],
    },
    components: allComponents,
    dependencies: [{ ref: rootRef, dependsOn: workspaceComponents.map((c) => c['bom-ref']).sort() }, ...dependencies],
};

const licSet = new Set();
for (const c of allComponents) {
    for (const l of c.licenses ?? []) {
        if (l.expression) licSet.add(l.expression);
        else if (l.license?.id) licSet.add(l.license.id);
        else if (l.license?.name) licSet.add(l.license.name);
    }
}

const generatedNames = new Set([
    'SBOM.cdx.json',
    'PROVENANCE.json',
    'LICENSES.md',
    'SIGNING.json',
    'RELEASE.json',
    'CI-CHECKSUMS.txt',
]);
const releaseFiles = exists(releaseDir)
    ? walkFiles(releaseDir)
          .filter((p) => !generatedNames.has(p.split(/[\\/]/).pop()))
          .map((p) => fileInfo(releaseDir, p))
    : [];
const manifest = exists(join(releaseDir, 'manifest.json'))
    ? readJson(join(releaseDir, 'manifest.json'))
    : null;
const nativeIndex = exists(join(releaseDir, 'native', 'index.json'))
    ? readJson(join(releaseDir, 'native', 'index.json'))
    : null;
const n6 = exists('compat/n6-native-repro.json')
    ? readJson('compat/n6-native-repro.json')
    : null;

const provenance = {
    schema: 1,
    kind: 'wasmrust-provenance',
    version,
    license: 'MIT OR Apache-2.0',
    sourceDigest: digest.digest,
    sourceFiles: digest.files,
    sourceBytes: digest.bytes,
    cargoLock: {
        sha256: sha256File('Cargo.lock'),
        packages: meta.packages.length,
    },
    cargoMetadata: {
        workspaceMembers: (meta.workspace_members ?? []).length,
        runtimeClosure: allComponents.length,
        excludedDevDependencies: meta.packages.length - allComponents.length,
    },
    toolchain,
    toolchainAddon: zigManifest
        ? {
              version: zigManifest.version,
              license: zigManifest.license,
              manifestSha256: sha256File('toolchains/zig.json'),
              hosts: Object.keys(zigManifest.urls ?? {}).length,
              targets: (zigManifest.targets ?? []).length,
              binaryIncluded: false,
          }
        : null,
    assets: releaseAssets
        ? {
              ok: releaseAssets.ok === true,
              native: releaseAssets.native?.summary ?? null,
              cross: releaseAssets.cross ?? null,
              toolchainAddon: releaseAssets.toolchainAddon ?? null,
          }
        : null,
    sourceDateEpoch: epoch,
    releaseArtifacts: manifest?.artifacts ?? [],
    releaseFiles,
    nativeAssets: nativeIndex
        ? { ok: nativeIndex.ok, targets: (nativeIndex.entries ?? []).length, entries: nativeIndex.entries ?? [] }
        : null,
    reproducibility: n6
        ? { kind: n6.kind, ok: n6.ok === true, runs: n6.runs, targets: (n6.targets ?? []).length }
        : null,
    dist: exists('dist')
        ? {
              present: true,
              version: exists('dist/VERSION') ? readFileSync('dist/VERSION', 'utf8').trim() : null,
              compilerWasmSha256: exists('dist/compiler.wasm') ? sha256File('dist/compiler.wasm') : null,
          }
        : { present: false },
};

function licensesMarkdown() {
    const lines = [];
    lines.push('# Licenses — wasmRUST');
    lines.push('');
    lines.push('Project: **MIT OR Apache-2.0** per `Cargo.toml`; the bundled `LICENSE` text is MIT.');
    lines.push('');
    lines.push('## Workspace crates');
    lines.push('');
    lines.push('| Crate | Version | License |');
    lines.push('|---|---|---|');
    for (const c of workspaceComponents) {
        lines.push(`| ${c.name} | ${c.version} | ${c.licenses?.[0]?.expression ?? 'NOASSERTION'} |`);
    }
    lines.push('');
    lines.push('## Included dependencies (runtime/build closure)');
    lines.push('');
    lines.push('| Crate | Version | License | Source |');
    lines.push('|---|---|---|---|');
    for (const c of components) {
        const src = c.properties?.find((p) => p.name === 'wasmrust:source')?.value ?? '';
        lines.push(`| ${c.name} | ${c.version} | ${c.licenses?.[0]?.expression ?? 'NOASSERTION'} | ${src} |`);
    }
    if (unknown.length > 0) {
        lines.push('');
        lines.push('## Without license information in Cargo metadata');
        lines.push('');
        for (const u of unknown) lines.push(`- ${u}`);
    }
    lines.push('');
    lines.push('## Tools (not embedded)');
    lines.push('');
    lines.push('| Tool | Purpose | License/Note |');
    lines.push('|---|---|---|');
    lines.push('| rustc/cargo 1.100.0 | Bootstrap and oracle | MIT/Apache-2.0 |');
    lines.push('| clang/lld | C backend, linking | Apache-2.0 with LLVM exception |');
    lines.push('| node | Tests, glue, build server | MIT |');
    lines.push('| zig (optional) | Cross-linking | MIT (addon; only manifest/checksums in the repo) |');
    if (zigManifest) {
        lines.push('');
        lines.push('## Toolchain addon');
        lines.push('');
        lines.push(
            `Zig **${zigManifest.version}** (${zigManifest.license}) from ` +
            `\`toolchains/zig.json\`; SHA256 of the manifest: ` +
            `\`${sha256File('toolchains/zig.json')}\`. Binaries are ` +
            'not bundled but downloaded on demand with SHA256 verification.',
        );
    }
    lines.push('');
    lines.push('Source: `cargo metadata --offline --locked`, `compat/THIRD_PARTY.md`.');
    lines.push('');
    return lines.join('\n');
}

const licensesMd = licensesMarkdown();
const cdxText = JSON.stringify(cdx, null, 2) + '\n';
const provText = JSON.stringify(provenance, null, 2) + '\n';

if (writeRelease) {
    if (!exists(releaseDir)) {
        console.error('SBOM: release directory missing: ' + releaseDir);
        process.exit(1);
    }
    writeFileSync(join(releaseDir, 'SBOM.cdx.json'), cdxText);
    writeFileSync(join(releaseDir, 'PROVENANCE.json'), provText);
    writeFileSync(join(releaseDir, 'LICENSES.md'), licensesMd);
}
if (extraOut !== '') {
    writeFileSync(extraOut, cdxText);
}

const report = {
    schema: 1,
    kind: 'rel-sbom',
    version,
    sourceDigest: digest.digest,
    sourceFiles: digest.files,
    sourceDateEpoch: epoch,
    format: 'CycloneDX 1.5',
    serialNumber: cdx.serialNumber,
    components: allComponents.length,
    workspaceComponents: workspaceComponents.length,
    thirdPartyComponents: components.length,
    toolchainComponents: toolchainComponents.length,
    excludedDevDependencies: meta.packages.length - allComponents.length,
    toolchainAddon: zigManifest
        ? {
              version: zigManifest.version,
              license: zigManifest.license,
              manifestSha256: sha256File('toolchains/zig.json'),
          }
        : null,
    assets: releaseAssets
        ? {
              ok: releaseAssets.ok === true,
              nativeTargets: releaseAssets.native?.targets?.length ?? 0,
              crossTargets: releaseAssets.cross?.targets ?? 0,
          }
        : null,
    licenses: [...licSet].sort(),
    unknownLicenses: unknown,
    releaseFiles: releaseFiles.length,
    ok: allComponents.length > 0 && unknown.length === 0 && Boolean(toolchain.rustc && toolchain.node),
    problems: unknown.length > 0 ? unknown.map((u) => 'license missing: ' + u) : [],
    files: {
        cdx: writeRelease ? 'SBOM.cdx.json' : '',
        provenance: writeRelease ? 'PROVENANCE.json' : '',
        licenses: writeRelease ? 'LICENSES.md' : '',
    },
};
writeJson(reportPath, report);
console.log(
    'REL-3 SBOM: ' + allComponents.length + ' components (' + components.length +
    ' third-party), ' + licSet.size + ' license expressions, digest ' + digest.digest.slice(0, 12) +
    '… -> ' + reportPath,
);
if (!report.ok) {
    for (const p of report.problems) console.error('  ' + p);
    process.exit(1);
}
