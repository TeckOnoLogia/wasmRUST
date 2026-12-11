#!/usr/bin/env node
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const baseline = JSON.parse(readFileSync(join(root, 'compat', 'baseline.json'), 'utf8'));
const bootstrap = baseline.bootstrap.rust;
const outPath = join(root, 'compat', 'std-api-matrix.json');

function rustSrcPath() {
    try {
        const sysroot = execFileSync(
            'rustup',
            ['run', bootstrap, 'rustc', '--print', 'sysroot'],
            { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }
        ).trim();
        return join(sysroot, 'lib', 'rustlib', 'src', 'rust', 'library');
    } catch {
        return '';
    }
}

function walk(dir, out) {
    for (const name of readdirSync(dir)) {
        const p = join(dir, name);
        const st = statSync(p);
        if (st.isDirectory()) {
            if (name === 'tests' || name === 'benches' || name === 'test') continue;
            walk(p, out);
        } else if (name.endsWith('.rs')) {
            out.push(p);
        }
    }
}

function moduleName(crateName, srcDir, file) {
    const rel = file
        .slice(srcDir.length + 1)
        .split('\\')
        .join('/')
        .replace(/\.rs$/, '');
    let modPath = rel;
    if (modPath === 'lib') modPath = '';
    if (modPath.endsWith('/mod')) modPath = modPath.slice(0, -4);
    if (modPath === '') return crateName;
    return crateName + '::' + modPath.split('/').join('::');
}

function moduleRec(modules, name) {
    if (!modules[name]) {
        modules[name] = {
            structs: [],
            enums: [],
            traits: [],
            types: [],
            unions: [],
            fn_count: 0,
            const_count: 0,
            static_count: 0,
            mods: [],
            use_count: 0,
        };
    }
    return modules[name];
}

function addUnique(arr, value) {
    if (!arr.includes(value)) arr.push(value);
}

const fnRe =
    /^pub\s+(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/;
const structRe = /^pub\s+struct\s+([A-Za-z_][A-Za-z0-9_]*)/;
const enumRe = /^pub\s+enum\s+([A-Za-z_][A-Za-z0-9_]*)/;
const traitRe = /^pub\s+(?:const\s+)?(?:unsafe\s+)?trait\s+([A-Za-z_][A-Za-z0-9_]*)/;
const typeRe = /^pub\s+type\s+([A-Za-z_][A-Za-z0-9_]*)/;
const unionRe = /^pub\s+union\s+([A-Za-z_][A-Za-z0-9_]*)/;
const constRe = /^pub\s+const\s+([A-Za-z_][A-Za-z0-9_]*)\s*:/;
const staticRe = /^pub\s+static\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)/;
const modRe = /^pub\s+mod\s+([A-Za-z_][A-Za-z0-9_]*)/;
const useRe = /^pub\s+use\s+/;
const fieldRe = /^pub\s+[A-Za-z_][A-Za-z0-9_]*\s*:/;
const macroRe = /^pub\s+macro\s/;
const safeFnRe = /^pub\s+safe\s+fn\s/;
const autoTraitRe = /^pub\s+(?:unsafe\s+)?auto\s+trait\s/;
const implRe = /^pub\s+impl/;
const externCrateRe = /^pub\s+extern\s+crate\s/;

const src = rustSrcPath();
if (src === '' || !existsSync(src)) {
    console.error('std-api-matrix: rust-src missing (rustup component add rust-src)');
    process.exit(2);
}

const crates = ['core', 'alloc', 'std'];
const modules = {};
const crateStats = {};

for (const crateName of crates) {
    const crateDir = join(src, crateName, 'src');
    const files = [];
    if (existsSync(crateDir)) walk(crateDir, files);
    files.sort();
    const stats = {
        files: files.length,
        items: 0,
        fn_count: 0,
        const_count: 0,
        static_count: 0,
        use_count: 0,
        pub_lines: 0,
        fields: 0,
        macros: 0,
        safe_fns: 0,
        auto_traits: 0,
        impls: 0,
        extern_crates: 0,
        macro_generated: 0,
        unclassified: 0,
        unclassified_samples: [],
    };
    for (const file of files) {
        const modName = moduleName(crateName, crateDir, file);
        const rec = moduleRec(modules, modName);
        const lines = readFileSync(file, 'utf8').split(/\r?\n/);
        for (const raw of lines) {
            const line = raw.trim();
            if (!line.startsWith('pub ')) continue;
            stats.pub_lines += 1;
            let m = fnRe.exec(line);
            if (m) {
                rec.fn_count += 1;
                stats.fn_count += 1;
                stats.items += 1;
                continue;
            }
            m = structRe.exec(line);
            if (m) {
                addUnique(rec.structs, m[1]);
                stats.items += 1;
                continue;
            }
            m = enumRe.exec(line);
            if (m) {
                addUnique(rec.enums, m[1]);
                stats.items += 1;
                continue;
            }
            m = traitRe.exec(line);
            if (m) {
                addUnique(rec.traits, m[1]);
                stats.items += 1;
                continue;
            }
            m = typeRe.exec(line);
            if (m) {
                addUnique(rec.types, m[1]);
                stats.items += 1;
                continue;
            }
            m = unionRe.exec(line);
            if (m) {
                addUnique(rec.unions, m[1]);
                stats.items += 1;
                continue;
            }
            m = constRe.exec(line);
            if (m) {
                rec.const_count += 1;
                stats.const_count += 1;
                stats.items += 1;
                continue;
            }
            m = staticRe.exec(line);
            if (m) {
                rec.static_count += 1;
                stats.static_count += 1;
                stats.items += 1;
                continue;
            }
            m = modRe.exec(line);
            if (m) {
                addUnique(rec.mods, m[1]);
                stats.items += 1;
                continue;
            }
            if (useRe.test(line)) {
                rec.use_count += 1;
                stats.use_count += 1;
                stats.items += 1;
                continue;
            }
            if (fieldRe.test(line)) {
                stats.fields += 1;
                continue;
            }
            if (macroRe.test(line)) {
                stats.macros += 1;
                continue;
            }
            if (safeFnRe.test(line)) {
                stats.safe_fns += 1;
                continue;
            }
            if (autoTraitRe.test(line)) {
                stats.auto_traits += 1;
                continue;
            }
            if (implRe.test(line)) {
                stats.impls += 1;
                continue;
            }
            if (externCrateRe.test(line)) {
                stats.extern_crates += 1;
                continue;
            }
            if (line.includes('$')) {
                stats.macro_generated += 1;
                continue;
            }
            stats.unclassified += 1;
            if (stats.unclassified_samples.length < 5) {
                stats.unclassified_samples.push(file + ': ' + line);
            }
        }
    }
    stats.modules = Object.keys(modules).filter(
        (k) => k === crateName || k.startsWith(crateName + '::')
    ).length;
    crateStats[crateName] = stats;
}

const moduleNames = Object.keys(modules).sort();
const sortedModules = {};
for (const name of moduleNames) {
    const m = modules[name];
    m.structs.sort();
    m.enums.sort();
    m.traits.sort();
    m.types.sort();
    m.unions.sort();
    m.mods.sort();
    sortedModules[name] = m;
}

const totals = {
    modules: moduleNames.length,
    items: crates.reduce((n, c) => n + crateStats[c].items, 0),
    fn_count: crates.reduce((n, c) => n + crateStats[c].fn_count, 0),
    const_count: crates.reduce((n, c) => n + crateStats[c].const_count, 0),
    static_count: crates.reduce((n, c) => n + crateStats[c].static_count, 0),
    use_count: crates.reduce((n, c) => n + crateStats[c].use_count, 0),
};

const sumStat = (key) => crates.reduce((n, c) => n + (crateStats[c][key] ?? 0), 0);
const covFiles = sumStat('files');
const covModules = totals.modules;
const covPub = sumStat('pub_lines');
const covClassified =
    totals.items +
    sumStat('fields') +
    sumStat('macros') +
    sumStat('safe_fns') +
    sumStat('auto_traits') +
    sumStat('impls') +
    sumStat('extern_crates') +
    sumStat('macro_generated');
const coverage = {
    files: covFiles,
    module_entries: covModules,
    file_module_ratio: covModules > 0 ? Math.round((covModules / covFiles) * 10000) / 100 : 0,
    pub_lines: covPub,
    classified_lines: covClassified,
    unclassified_lines: sumStat('unclassified'),
    unclassified_samples: crates.flatMap((c) => crateStats[c].unclassified_samples).slice(0, 5),
    categories: {
        items: totals.items,
        fields: sumStat('fields'),
        macros: sumStat('macros'),
        safe_fns: sumStat('safe_fns'),
        auto_traits: sumStat('auto_traits'),
        impls: sumStat('impls'),
        extern_crates: sumStat('extern_crates'),
        macro_generated: sumStat('macro_generated'),
    },
};

const report = {
    schema: 1,
    release: bootstrap,
    source: 'rust-src',
    rustSrcPath: src,
    crates: crateStats,
    totals,
    coverage,
    modules: sortedModules,
};

if (process.argv.includes('--write')) {
    writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
}

if (process.argv.includes('--json')) {
    process.stdout.write(JSON.stringify(report, null, 2) + '\n');
} else {
    console.log(
        'std-api-matrix: release=' +
            bootstrap +
            ' module=' +
            totals.modules +
            ' items=' +
            totals.items +
            ' fns=' +
            totals.fn_count +
            ' coverage=' +
            coverage.file_module_ratio +
            '% unclassified=' +
            coverage.unclassified_lines
    );
    for (const c of crates) {
        const s = crateStats[c];
        console.log(
            '  ' +
                c +
                ': files=' +
                s.files +
                ' module=' +
                s.modules +
                ' items=' +
                s.items +
                ' fns=' +
                s.fn_count +
                ' fields=' +
                s.fields +
                ' macros=' +
                s.macros
        );
    }
}
