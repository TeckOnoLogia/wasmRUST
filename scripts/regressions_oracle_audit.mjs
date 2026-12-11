#!/usr/bin/env node
// Regressions-Orakel-Audit: prueft die Erwartungswerte der Compiler-Regressionstests
// gegen native rustc (1.100.0). Ein Mismatch bedeutet: entweder Compiler-Bug oder
// ein Erwartungswert, der an eine fehlerhafte Compiler-Ausgabe angepasst wurde.
//
//   node scripts/regressions_oracle_audit.mjs [--limit N] [--only NAME] [--quiet]
//
// Nur rein numerische Vergleiche werden geprueft (String-/Float-Darstellung
// unterscheidet sich zwischen JS und rustc). Alles andere wird uebersprungen
// und mit Grund gelistet.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join, dirname, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const OUT = join(ROOT, 'compat', 'regressions-audit.json');
const WORK = join(tmpdir(), 'wasmrustwasm_regressions_audit');
const TESTS_DIR = join(ROOT, 'crates', 'compiler', 'tests');

const argv = process.argv.slice(2);
let limit = 0;
let only = '';
let quiet = false;
for (let i = 0; i < argv.length; i++) {
  if (argv[i] === '--limit') limit = Number(argv[++i]) || 0;
  else if (argv[i] === '--only') only = argv[++i] || '';
  else if (argv[i] === '--quiet') quiet = true;
}

function run(cmd, args, opts = {}) {
  return spawnSync(cmd, args, {
    cwd: WORK,
    encoding: 'utf8',
    timeout: opts.timeout || 60000,
  });
}

function unescapeRust(s) {
  return s
    .replace(/\\n/g, '\n')
    .replace(/\\t/g, '\t')
    .replace(/\\"/g, '"')
    .replace(/\\\\/g, '\\');
}

function parseTests(text) {
  const lines = text.split('\n');
  const tests = [];
  let i = 0;
  while (i < lines.length) {
    const m = lines[i].match(/^fn ([a-z0-9_]+)\(\) \{$/);
    if (!m) {
      i++;
      continue;
    }
    const name = m[1];
    const start = i + 1;
    let end = start;
    while (end < lines.length && lines[end] !== '}') end++;
    tests.push(extractTest(name, lines.slice(start, end)));
    i = end + 1;
  }
  return tests;
}

function extractTest(name, block) {
  const t = { name, src: '', script: '', expected: '', kind: 'none' };
  for (let k = 0; k < block.length; k++) {
    const line = block[k];
    if (t.kind === 'none' && line.includes('let src = ')) {
      const mInc = line.match(/include_str!\("([^"]+)"\)/);
      if (mInc) {
        try {
          t.src = readFileSync(join(TESTS_DIR, mInc[1]), 'utf8');
          t.kind = 'include';
        } catch {
          t.kind = 'include-fehlt';
        }
        continue;
      }
      if (line.includes('format!(') || line.includes('expand_includes')) {
        t.kind = 'dynamisch';
        continue;
      }
      const hashM = line.match(/r(#+)"/);
      if (hashM) {
        const hashes = hashM[1];
        const close = `"${hashes};`;
        const startIdx = line.indexOf(`r${hashes}"`) + hashes.length + 2;
        let buf = line.slice(startIdx);
        let kk = k;
        while (kk < block.length - 1 && !buf.includes(close)) {
          kk++;
          buf += '\n' + block[kk];
        }
        const cut = buf.lastIndexOf(close);
        t.src = cut >= 0 ? buf.slice(0, cut) : buf;
        t.kind = 'raw';
        continue;
      }
      if (line.includes('let src = "')) {
        let buf = line.slice(line.indexOf('let src = "') + 11);
        let kk = k;
        while (kk < block.length - 1 && !buf.includes('";')) {
          kk++;
          buf += block[kk].replace(/\\$/, '');
        }
        const cut = buf.lastIndexOf('";');
        t.src = unescapeRust(cut >= 0 ? buf.slice(0, cut) : buf);
        t.kind = 'str';
        continue;
      }
    }
    if (!t.script && line.includes('let script = "')) {
      let buf = line.slice(line.indexOf('let script = "') + 14);
      let kk = k;
      while (kk < block.length - 1 && !buf.includes('";')) {
        kk++;
        buf += block[kk].replace(/\\$/, '');
      }
      const cut = buf.lastIndexOf('";');
      t.script = cut >= 0 ? buf.slice(0, cut) : buf;
    }
    if (t.expected === '' && line.includes('assert_eq!')) {
      let mE = line.match(/assert_eq!\(\s*[a-z_]+,?\s*"((?:[^"\\]|\\.)*)"/);
      if (!mE) {
        for (let kk = k + 1; kk < Math.min(k + 8, block.length); kk++) {
          mE = block[kk].match(/^\s*"((?:[^"\\]|\\.)*)"/);
          if (mE) break;
        }
      }
      if (mE) t.expected = unescapeRust(mE[1]);
    }
  }
  return t;
}

// Extrahiert aus dem JS-Treiber die geordneten Aufrufe + Trenner je Zeile.
function parseCalls(script) {
  const segs = script.split('console.log(').slice(1);
  const out = [];
  for (const seg of segs) {
    let body = seg;
    const end = body.indexOf(');');
    if (end >= 0) body = body.slice(0, end);
    const joinM = body.match(/\]\s*\.join\('([^']*)'\)/);
    let sep = '';
    if (joinM) {
      const open = body.indexOf('[');
      body = body.slice(open + 1, body.lastIndexOf(']'));
      sep = joinM[1];
    } else if (body.includes("+','+")) {
      sep = ',';
    } else if (body.includes("+' '+")) {
      sep = ' ';
    } else if (body.includes('[')) {
      return { error: 'array-im-treiber' };
    }
    const calls = [];
    const re = /(?:e\.|exports\.)([a-zA-Z_][a-zA-Z0-9_]*)\(([-0-9.]*)\)/g;
    let m;
    while ((m = re.exec(body)) !== null) {
      calls.push({ name: m[1], arg: m[2], fixed: false });
    }
    if (body.includes('.toFixed(1)')) {
      for (const c of calls) c.fixed = true;
    }
    if (calls.length === 0) return { error: 'keine-aufrufe' };
    if (sep === '' && calls.length > 1) return { error: 'mehrere-aufrufe-ohne-trenner' };
    for (const c of calls) {
      if (c.arg !== '' && !/^-?\d+(\.\d+)?$/.test(c.arg)) return { error: 'nicht-numerisches-argument' };
    }
    out.push({ sep, calls });
  }
  return { groups: out };
}

function nativeTransform(src) {
  return src
    .replace(/#\[no_mangle\]/g, '')
    .replace(/pub extern "C" fn/g, 'pub fn')
    .replace(/extern "C" fn/g, 'fn')
    .replace(/::with_cap\(/g, '::with_capacity(')
    .replace(/with_capacity\(([^()]*)\)/g, 'with_capacity(($1) as usize)');
}

function main() {
  const text = readFileSync(join(TESTS_DIR, 'regressions.rs'), 'utf8');
  let tests = parseTests(text);
  if (only) tests = tests.filter((t) => t.name === only);
  if (limit > 0) tests = tests.slice(0, limit);
  mkdirSync(WORK, { recursive: true });

  const result = {
    schema: 1,
    kind: 'regressions-oracle-audit',
    audited: 0,
    matched: 0,
    mismatched: 0,
    skipped: 0,
    skip_reasons: {},
    mismatches: [],
    skipped_names: [],
  };
  const skip = (name, reason) => {
    result.skipped++;
    result.skip_reasons[reason] = (result.skip_reasons[reason] || 0) + 1;
    result.skipped_names.push(name);
  };

  for (const t of tests) {
    if (t.kind === 'dynamisch' || t.kind === 'none' || t.kind === 'include-fehlt') {
      skip(t.name, 'quelltext ' + t.kind);
      continue;
    }
    if (!t.expected || !t.script) {
      skip(t.name, 'ohne erwartung/treiber');
      continue;
    }
    const parsed = parseCalls(t.script);
    if (parsed.error) {
      skip(t.name, parsed.error);
      continue;
    }
    const groups = parsed.groups;
    if (t.expected.split('\n').length !== groups.length) {
      skip(t.name, 'zeilenzahl weicht ab');
      continue;
    }
    let onlyInts = true;
    for (const line of t.expected.split(/[\n, ]/)) {
      if (line === '') continue;
      if (!/^-?\d+$/.test(line)) onlyInts = false;
    }
    if (!onlyInts) {
      skip(t.name, 'nicht rein ganzzahlig');
      continue;
    }

    let mainBody = '';
    for (const g of groups) {
      const fmtParts = g.calls.map((c) => (c.fixed ? '{:.1}' : '{}'));
      const callParts = g.calls.map((c) => `${c.name}(${c.arg})${c.fixed ? ' as f64' : ''}`);
      mainBody += `    println!("${fmtParts.join(g.sep)}", ${callParts.join(', ')});\n`;
    }
    const prog = `#![allow(dead_code, unused_variables, unused_assignments, unused_mut, unused_parens, unused_imports)]\n${nativeTransform(t.src)}\nfn main() {\n${mainBody}}\n`;
    const mainPath = join(WORK, 'audit_main.rs');
    const binPath = join(WORK, 'audit_prog');
    writeFileSync(mainPath, prog);
    const c = run('rustc', ['--edition', '2021', '-O', '-o', binPath, mainPath], { timeout: 120000 });
    if (c.status !== 0) {
      skip(t.name, 'rustc-inkompatibel');
      continue;
    }
    const r = run(binPath, []);
    if (r.status !== 0) {
      skip(t.name, 'native trap');
      continue;
    }
    const got = r.stdout.replace(/\r/g, '').trim();
    const want = t.expected.trim();
    result.audited++;
    if (got === want) {
      result.matched++;
    } else {
      result.mismatched++;
      result.mismatches.push({ test: t.name, expected: want, rustc_native: got });
      if (!quiet) console.log(`MISMATCH ${t.name}: erwartet=${want} rustc=${got}`);
    }
    if (!quiet && result.audited % 50 === 0) console.log(`... ${result.audited} geprueft`);
  }

  writeFileSync(OUT, JSON.stringify(result, null, 2));
  console.log(
    `AUDIT ${result.audited} geprueft: ${result.matched} identisch, ${result.mismatched} MISMATCH, ${result.skipped} uebersprungen -> compat/regressions-audit.json`
  );
  if (result.mismatched > 0) process.exitCode = 1;
}

main();
