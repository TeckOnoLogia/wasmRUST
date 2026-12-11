#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const script = join(root, 'scripts', 'std_api_matrix.mjs');
const out = execFileSync(process.execPath, [script, '--json'], {
    cwd: root,
    encoding: 'utf8',
});
const m = JSON.parse(out);

function must(cond, msg) {
    if (!cond) throw new Error(msg);
}

must(m.schema === 1, 'schema fehlt');
must(m.release === '1.100.0', 'release falsch: ' + m.release);
must(m.totals.modules > 500, 'zu wenige module: ' + m.totals.modules);
must(m.totals.fn_count > 3000, 'zu wenige funktionen: ' + m.totals.fn_count);
must(m.crates.core.items > 1000, 'core zu klein');
must(m.crates.alloc.items > 500, 'alloc zu klein');
must(m.crates.std.items > 3000, 'std zu klein');

must(m.coverage, 'coverage fehlt');
must(m.coverage.files === m.coverage.module_entries, 'datei/modul-abdeckung unvollstaendig');
must(m.coverage.file_module_ratio === 100, 'datei/modul-ratio != 100');
must(m.coverage.pub_lines === m.coverage.classified_lines, 'unclassified pub-lines');
must(m.coverage.unclassified_lines === 0, 'unclassified != 0');
for (const c of ['core', 'alloc', 'std']) {
    must(m.crates[c].files === m.crates[c].modules, c + ': files/modules ungleich');
}

const coreOption = m.modules['core::option'];
must(coreOption, 'core::option fehlt');
must(coreOption.enums.includes('Option'), 'Option fehlt');
must(coreOption.structs.includes('Iter'), 'Option-Iter fehlt');

const allocVec = m.modules['alloc::vec'];
must(allocVec && allocVec.structs.includes('Vec'), 'Vec fehlt');

const fmt = m.modules['core::fmt'];
must(fmt && fmt.traits.includes('Display'), 'Display fehlt');
must(fmt && fmt.traits.includes('Debug'), 'Debug fehlt');

const hashMap = m.modules['std::collections::hash::map'];
must(hashMap && hashMap.structs.includes('HashMap'), 'HashMap fehlt');
must(hashMap && hashMap.structs.includes('VacantEntry'), 'HashMap-Entry fehlt');

console.log(
    'std-api-matrix=ok module=' +
        m.totals.modules +
        ' items=' +
        m.totals.items +
        ' fns=' +
        m.totals.fn_count
);
