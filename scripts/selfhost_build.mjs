import { readFileSync, writeFileSync, readdirSync, mkdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { readZip, writeZipStore } from './selfhost_zip.mjs';
import { createRunner } from './rust_runner.mjs';

function uleb(buf, p) {
    let r = 0;
    let s = 0;
    for (;;) {
        const b = buf[p++];
        r += (b & 0x7f) * 2 ** s;
        if ((b & 0x80) === 0) break;
        s += 7;
    }
    return [r, p];
}

const VAL_TYPES = { 0x7f: 'number', 0x7e: 'bigint', 0x7d: 'number', 0x7c: 'number' };

function skipLimits(buf, p) {
    const flags = buf[p++];
    let v;
    [v, p] = uleb(buf, p);
    if ((flags & 1) !== 0) {
        [v, p] = uleb(buf, p);
    }
    return p;
}

function wasmInfo(bytes) {
    const buf = Buffer.from(bytes);
    let p = 8;
    const types = [];
    const funcTypeIdx = [];
    let importFuncs = 0;
    let exportEntries = [];
    while (p < buf.length) {
        const id = buf[p++];
        let size;
        [size, p] = uleb(buf, p);
        const end = p + size;
        if (id === 1) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                p++;
                let np;
                [np, p] = uleb(buf, p);
                const params = [];
                for (let j = 0; j < np; j++) {
                    params.push(VAL_TYPES[buf[p++]] ?? 'unknown');
                }
                let nr;
                [nr, p] = uleb(buf, p);
                const results = [];
                for (let j = 0; j < nr; j++) {
                    results.push(VAL_TYPES[buf[p++]] ?? 'unknown');
                }
                types.push({ params, results });
            }
        } else if (id === 2) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                let nl;
                [nl, p] = uleb(buf, p);
                p += nl;
                let nm;
                [nm, p] = uleb(buf, p);
                p += nm;
                const kind = buf[p++];
                if (kind === 0) {
                    let ti;
                    [ti, p] = uleb(buf, p);
                    importFuncs++;
                } else if (kind === 1) {
                    p++;
                    p = skipLimits(buf, p);
                } else if (kind === 2) {
                    p = skipLimits(buf, p);
                } else if (kind === 3) {
                    p++;
                    p++;
                }
            }
        } else if (id === 3) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                let ti;
                [ti, p] = uleb(buf, p);
                funcTypeIdx.push(ti);
            }
        } else if (id === 7) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                let nl;
                [nl, p] = uleb(buf, p);
                const name = buf.toString('utf8', p, p + nl);
                p += nl;
                const kind = buf[p++];
                let idx;
                [idx, p] = uleb(buf, p);
                exportEntries.push({ name, kind, idx });
            }
        }
        p = end;
    }
    const funcs = [];
    for (const e of exportEntries) {
        if (e.kind !== 0) continue;
        const fi = e.idx - importFuncs;
        const ti = funcTypeIdx[fi];
        const t = types[ti] || { params: [], results: [] };
        funcs.push({ name: e.name, params: t.params, results: t.results });
    }
    return funcs;
}

function walkDir(root, base, out) {
    for (const name of readdirSync(join(root, base))) {
        const rel = base === '' ? name : base + '/' + name;
        const full = join(root, rel);
        if (statSync(full).isDirectory()) {
            walkDir(root, rel, out);
        } else {
            out.set(rel, readFileSync(full));
        }
    }
}

function normalizeProject(project) {
    if (project.has('Cargo.toml')) return project;
    const tops = new Set();
    for (const k of project.keys()) {
        const i = k.indexOf('/');
        if (i > 0) tops.add(k.slice(0, i));
    }
    let found = null;
    for (const t of tops) {
        if (project.has(t + '/Cargo.toml')) {
            if (found !== null) throw new Error('zip: multiple top-level folders with Cargo.toml');
            found = t;
        }
    }
    if (found === null) throw new Error('zip: no Cargo.toml in the root or a top-level folder');
    const out = new Map();
    for (const [k, v] of project) {
        if (k.startsWith(found + '/')) out.set(k.slice(found.length + 1), v);
    }
    return out;
}

function loadProject(input) {
    const st = statSync(input);
    if (st.isDirectory()) {
        const project = new Map();
        walkDir(input, '', project);
        return normalizeProject(project);
    }
    return normalizeProject(readZip(readFileSync(input)));
}

function crateName(cargoToml) {
    const text = cargoToml.toString('utf8');
    const m = text.match(/name\s*=\s*"([^"]+)"/);
    return m ? m[1] : 'wasm';
}

function manifestSectionValue(src, section, key) {
    let cur = '';
    for (const raw of src.split(/\r?\n/)) {
        const line = raw.replace(/#.*$/, '').trim();
        if (line === '') continue;
        if (line.startsWith('[') && line.endsWith(']')) {
            cur = line.slice(1, -1).trim();
            continue;
        }
        if (cur !== section) continue;
        const eq = line.indexOf('=');
        if (eq < 0) continue;
        if (line.slice(0, eq).trim() !== key) continue;
        return line.slice(eq + 1).trim();
    }
    return '';
}

export function targetName(project) {
    const manifest = project.get('Cargo.toml');
    if (!manifest) return 'wasm';
    const text = manifest.toString('utf8');
    const hasLib = project.has('src/lib.rs');
    const hasMain = project.has('src/main.rs');
    if (hasLib) {
        const ln = manifestSectionValue(text, 'lib', 'name');
        if (ln !== '') return ln.replace(/^"|"$/g, '');
    }
    if (hasMain && !hasLib) {
        let inBin = false;
        for (const raw of text.split(/\r?\n/)) {
            const line = raw.replace(/#.*$/, '').trim();
            if (line.startsWith('[[') && line.endsWith(']]')) {
                inBin = line.slice(2, -2).trim() === 'bin';
                continue;
            }
            if (line.startsWith('[') && line.endsWith(']')) {
                inBin = false;
                continue;
            }
            if (!inBin) continue;
            const eq = line.indexOf('=');
            if (eq < 0) continue;
            if (line.slice(0, eq).trim() === 'name') {
                return line.slice(eq + 1).trim().replace(/^"|"$/g, '');
            }
        }
    }
    return crateName(manifest);
}

export function profileDebugAssertions(cargoToml, release) {
    const prof = release ? 'release' : 'dev';
    const v = manifestSectionValue(cargoToml.toString('utf8'), 'profile.' + prof, 'debug-assertions');
    if (v === 'true') return true;
    if (v === 'false') return false;
    return !release;
}

function manifestOpts(src) {
    const out = { glueMode: 'minimal', glueName: '', buildBackend: '' };
    let section = '';
    for (const raw of src.split(/\r?\n/)) {
        const line = raw.replace(/#.*$/, '').trim();
        if (line === '') continue;
        if (line.startsWith('[') && line.endsWith(']')) {
            section = line.slice(1, -1).trim();
            continue;
        }
        const m = line.match(/^([A-Za-z0-9_]+)\s*=\s*"([^"]*)"/);
        if (!m) continue;
        if (section === 'glue' && m[1] === 'mode') out.glueMode = m[2];
        if (section === 'glue' && m[1] === 'name') out.glueName = m[2];
        if (section === 'build' && m[1] === 'backend') out.buildBackend = m[2];
    }
    return out;
}

function minimalGlue(name, funcs) {
    const names = funcs.map((f) => '"' + f.name + '"').join(', ');
    return `// generated by wasmrustwasm (selfhost minimal mode, raw exports: ${name})
export const EXPORTS = [${names}];

let instance = null;

export async function load(input) {
  if (instance !== null) return instance.exports;
  let bytes;
  if (input instanceof Uint8Array) {
    bytes = input;
  } else {
    const resp = await fetch(input ?? new URL("./${name}.wasm", import.meta.url));
    bytes = new Uint8Array(await resp.arrayBuffer());
  }
  const result = await WebAssembly.instantiate(bytes);
  instance = result.instance;
  return instance.exports;
}

export function instance() {
  return instance;
}

export default load;
`;
}

function tsName(name) {
    let out = '';
    let up = true;
    for (const ch of name) {
        if (ch === '-' || ch === '_' || ch === '.' || ch === ' ') {
            up = true;
        } else {
            out += up ? ch.toUpperCase() : ch;
            up = false;
        }
    }
    if (out === '') out = 'Wasm';
    return out;
}

function minimalTs(name, funcs) {
    const iface = tsName(name) + 'Exports';
    let body = '';
    for (const f of funcs) {
        const params = f.params.map((t, i) => 'arg' + i + ': ' + t).join(', ');
        let ret = 'void';
        if (f.results.length === 1) {
            ret = f.results[0];
        } else if (f.results.length > 1) {
            ret = '[' + f.results.join(', ') + ']';
        }
        body += '  ' + f.name + '(' + params + '): ' + ret + ';\n';
    }
    return `// generated by wasmrustwasm (selfhost minimal mode: ${name})
export interface ${iface} {
${body}}

export const EXPORTS: string[];
export function load(input?: Uint8Array | string | URL): Promise<${iface}>;
export function instance(): WebAssembly.Instance | null;
export default load;
`;
}

function demoHtml(name, funcs) {
    const meta = JSON.stringify(funcs);
    return `<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${name}</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 2rem; background: #fafafa; color: #222; }
  h1 { margin-bottom: .25rem; }
  p.hint { color: #666; margin-top: 0; }
  .row { display: flex; gap: .5rem; align-items: center; margin: .5rem 0; flex-wrap: wrap; }
  .row strong { min-width: 9rem; }
  input { width: 8rem; padding: .3rem .4rem; }
  button { padding: .3rem .7rem; }
  .out { color: #064; }
  .err { color: #a00; }
</style>
</head>
<body>
<h1>${name}</h1>
<p class="hint">wasmrustwasm-Demo (selfhost). Exporte: ${funcs.map((f) => f.name).join(', ')}</p>
<p class="hint">Über HTTP laden (z.&nbsp;B. <code>python3 -m http.server</code>), nicht per <code>file://</code>.</p>
<div id="rows"></div>
<script type="module">
import load, { EXPORTS } from './${name}.js';

const META = ${meta};
const api = await load();
const rows = document.getElementById('rows');
for (const f of META) {
  const row = document.createElement('div');
  row.className = 'row';
  const label = document.createElement('strong');
  label.textContent = f.name;
  row.appendChild(label);
  const inputs = [];
  for (let i = 0; i < f.params.length; i++) {
    const inp = document.createElement('input');
    inp.type = 'text';
    inp.value = '0';
    inp.placeholder = 'arg' + i + ' (' + f.params[i] + ')';
    row.appendChild(inp);
    inputs.push(inp);
  }
  const btn = document.createElement('button');
  btn.textContent = 'aufrufen';
  row.appendChild(btn);
  const out = document.createElement('span');
  out.className = 'out';
  row.appendChild(out);
  btn.onclick = () => {
    out.className = 'out';
    try {
      const args = inputs.map((inp, i) =>
        f.params[i] === 'bigint' ? BigInt(inp.value) : Number(inp.value));
      const r = api[f.name](...args);
      out.textContent = '= ' + (typeof r === 'bigint' ? r.toString() : JSON.stringify(r));
    } catch (e) {
      out.className = 'err';
      out.textContent = 'Fehler: ' + e.message;
    }
  };
  rows.appendChild(row);
}
void EXPORTS;
</script>
</body>
</html>
`;
}

function fileDir(path) {
    const i = path.lastIndexOf('/');
    return i < 0 ? '' : path.slice(0, i);
}

function pathAttrValue(t) {
    const q = t.indexOf('"');
    if (q < 0) return '';
    const rest = t.slice(q + 1);
    const e = rest.indexOf('"');
    if (e < 0) return '';
    return rest.slice(0, e);
}

function stripPathAttrs(text) {
    let out = '';
    let i = 0;
    while (i < text.length) {
        let stripHere = false;
        let attrLen = 0;
        if (text.startsWith('#[path', i)) {
            const e = attrEnd(text.slice(i));
            if (e >= 0) {
                stripHere = true;
                attrLen = e;
            }
        } else if (text.startsWith('#[cfg_attr', i)) {
            const e = attrEnd(text.slice(i));
            if (e >= 0) {
                if (pathValueIn(text.slice(i, i + e)) !== null) {
                    stripHere = true;
                    attrLen = e;
                }
            }
        }
        if (stripHere) {
            for (let k = i; k < i + attrLen; k += 1) out += text[k] === '\n' ? '\n' : ' ';
            i += attrLen;
            continue;
        }
        out += text[i];
        i += 1;
    }
    return out;
}

function cfgTopSplit(s) {
    const out = [];
    let cur = '';
    let depth = 0;
    let inStr = false;
    for (const c of s) {
        if (inStr) {
            cur += c;
            if (c === '"') inStr = false;
            continue;
        }
        if (c === '"') {
            inStr = true;
            cur += c;
            continue;
        }
        if (c === '(') {
            depth += 1;
            cur += c;
            continue;
        }
        if (c === ')') {
            depth -= 1;
            cur += c;
            continue;
        }
        if (c === ',' && depth === 0) {
            out.push(cur.trim());
            cur = '';
            continue;
        }
        cur += c;
    }
    if (cur.trim() !== '') out.push(cur.trim());
    return out;
}

function quotedIn(s) {
    const q = s.indexOf('"');
    if (q < 0) return '';
    const rest = s.slice(q + 1);
    const e = rest.indexOf('"');
    if (e < 0) return '';
    return rest.slice(0, e);
}

function cfgFeatureEval(pred, active) {
    const p = pred.trim();
    if (p.startsWith('not(') && p.endsWith(')')) {
        return !cfgFeatureEval(p.slice(4, -1), active);
    }
    if (p.startsWith('all(') && p.endsWith(')')) {
        for (const part of cfgTopSplit(p.slice(4, -1))) {
            if (!cfgFeatureEval(part, active)) return false;
        }
        return true;
    }
    if (p.startsWith('any(') && p.endsWith(')')) {
        for (const part of cfgTopSplit(p.slice(4, -1))) {
            if (cfgFeatureEval(part, active)) return true;
        }
        return false;
    }
    if (p === 'test') return false;
    if (p.startsWith('feature')) {
        const r = p.slice(7).trimStart();
        if (r.startsWith('=')) {
            const nm = quotedIn(r.slice(1));
            if (nm !== '') return active.includes(nm);
        }
    }
    throw new Error("cfg predicate '" + p + "' on module attributes is not supported (only feature/not/all/any/test)");
}

function attrEnd(t) {
    let i = 0;
    let inStr = false;
    while (i < t.length) {
        const c = t[i];
        if (inStr) {
            if (c === '"') inStr = false;
            i += 1;
            continue;
        }
        if (c === '"') {
            inStr = true;
            i += 1;
            continue;
        }
        if (c === ']') return i + 1;
        i += 1;
    }
    return -1;
}

function cfgAttrParts(t) {
    const open = t.indexOf('(');
    if (open < 0) throw new Error("cfg_attr without '('");
    let depth = 1;
    let i = open + 1;
    let inStr = false;
    while (i < t.length) {
        const c = t[i];
        if (inStr) {
            if (c === '"') inStr = false;
            i += 1;
            continue;
        }
        if (c === '"') {
            inStr = true;
            i += 1;
            continue;
        }
        if (c === '(') depth += 1;
        else if (c === ')') {
            depth -= 1;
            if (depth === 0) break;
        }
        i += 1;
    }
    if (depth !== 0) throw new Error("cfg_attr without closing ')'");
    const parts = cfgTopSplit(t.slice(open + 1, i));
    if (parts.length === 0) throw new Error('cfg_attr without predicate');
    return { pred: parts[0], inner: parts.slice(1).join(',') };
}

function pathValueIn(s) {
    let i = 0;
    let inStr = false;
    while (i < s.length) {
        const c = s[i];
        if (inStr) {
            if (c === '"') inStr = false;
            i += 1;
            continue;
        }
        if (c === '"') {
            inStr = true;
            i += 1;
            continue;
        }
        if (s.startsWith('path', i)) {
            let j = i + 4;
            while (j < s.length && (s[j] === ' ' || s[j] === '\t')) j += 1;
            if (j < s.length && s[j] === '=') {
                j += 1;
                while (j < s.length && (s[j] === ' ' || s[j] === '\t')) j += 1;
                if (j < s.length && s[j] === '"') return quotedIn(s.slice(j));
            }
        }
        i += 1;
    }
    return null;
}

function modDecls(text, active) {
    const out = [];
    let pending = '';
    let claimPending = '';
    for (const raw of text.split('\n')) {
        let t = raw.trim();
        let attrLine = false;
        if (t.startsWith('#[path')) {
            attrLine = true;
            const val = pathAttrValue(t);
            claimPending = val;
            const e = attrEnd(t);
            if (e < 0) {
                pending = val;
                continue;
            }
            t = t.slice(e).trim();
            pending = val;
        } else if (t.startsWith('#[cfg_attr')) {
            attrLine = true;
            const parts = cfgAttrParts(t);
            const keep = cfgFeatureEval(parts.pred, active);
            const pv = pathValueIn(parts.inner);
            if (pv !== null) {
                claimPending = pv;
                pending = keep ? pv : '';
            }
            const e = attrEnd(t);
            if (e < 0) continue;
            t = t.slice(e).trim();
        } else if (t.startsWith('#[')) {
            continue;
        } else if (t === '' || t.startsWith('//')) {
            continue;
        }
        if (attrLine && t === '') continue;
        if (t.startsWith('pub(crate) ')) {
            t = t.slice(11);
        } else if (t.startsWith('pub ')) {
            t = t.slice(4);
        }
        if (!t.startsWith('mod ')) {
            pending = '';
            continue;
        }
        const rest = t.slice(4).trim();
        if (!rest.endsWith(';')) {
            pending = '';
            continue;
        }
        const name = rest.slice(0, -1).trim();
        if (!/^[A-Za-z0-9_]+$/.test(name)) {
            pending = '';
            continue;
        }
        out.push({ name, path: pending, claim: claimPending });
        pending = '';
        claimPending = '';
    }
    return out;
}

function valueBalanced(v) {
    let b = 0;
    let k = 0;
    for (const ch of v) {
        if (ch === '{') b += 1;
        else if (ch === '}') b -= 1;
        else if (ch === '[') k += 1;
        else if (ch === ']') k -= 1;
    }
    return b <= 0 && k <= 0;
}

function quotedList(text) {
    const out = [];
    const re = /"([^"]*)"/g;
    let m;
    while ((m = re.exec(text)) !== null) out.push(m[1]);
    return out;
}

function depSectionTarget(section) {
    if (section === 'dependencies' || section === 'dev-dependencies' || section === 'build-dependencies') {
        return '';
    }
    if (section.endsWith('.dependencies')) {
        const pre = section.slice(0, -'.dependencies'.length);
        if (pre.startsWith('target.')) return pre.slice('target.'.length);
    }
    return null;
}

function depEntryTarget(section) {
    if (section.startsWith('dependencies.')) return '';
    if (section.startsWith('target.')) {
        const rest = section.slice('target.'.length);
        const pos = rest.indexOf('.dependencies.');
        if (pos >= 0) return rest.slice(0, pos);
    }
    return null;
}

function entryKey(line) {
    const eq = line.indexOf('=');
    return eq < 0 ? '' : line.slice(0, eq).trim();
}

function parseDepLine(line, name, target, deps) {
    if (!name) return;
    const d = { name, path: '', optional: false, target, features: [], noDefault: false };
    const pm = line.match(/path\s*=\s*"([^"]+)"/);
    if (pm) d.path = pm[1];
    if (line.includes('optional = true')) d.optional = true;
    if (line.includes('default-features = false')) d.noDefault = true;
    const fpos = line.indexOf('features');
    if (fpos >= 0) d.features = quotedList(line.slice(fpos));
    deps.push(d);
}

function parseFeatLine(line, feats) {
    const eq = line.indexOf('=');
    if (eq < 0) return;
    const name = line.slice(0, eq).trim();
    if (!name) return;
    feats.push({ name, items: quotedList(line.slice(eq + 1)) });
}

export function manifestInfo(text) {
    const members = [];
    const deps = [];
    const features = [];
    let section = '';
    let buf = '';
    let inArray = false;
    for (const raw of text.split('\n')) {
        const line = raw.trim();
        if (line === '' || line.startsWith('#')) continue;
        if (inArray) {
            buf += ' ' + line;
            if (line.includes(']')) {
                if (section === 'workspace') members.push(...quotedList(buf));
                else if (section === 'features') parseFeatLine(buf, features);
                inArray = false;
            }
            continue;
        }
        if (line.startsWith('[') && line.endsWith(']')) {
            section = line.slice(1, -1).trim();
            continue;
        }
        if (section === 'workspace' && line.startsWith('members')) {
            const eq = line.indexOf('=');
            if (eq >= 0) {
                const value = line.slice(eq + 1).trim();
                buf = value;
                if (value.includes(']')) members.push(...quotedList(value));
                else inArray = true;
            }
            continue;
        }
        if (section === 'features') {
            const eq = line.indexOf('=');
            if (eq >= 0) {
                const value = line.slice(eq + 1).trim();
                if (valueBalanced(value)) parseFeatLine(line, features);
                else {
                    buf = line;
                    inArray = true;
                }
            }
            continue;
        }
        const st = depSectionTarget(section);
        if (st !== null) {
            if (line.includes('=')) {
                if (valueBalanced(line)) {
                    parseDepLine(line, entryKey(line), st, deps);
                    continue;
                }
                buf = line;
            } else if (buf !== '') {
                buf += ' ' + line;
            }
            if (buf !== '' && valueBalanced(buf)) {
                const entry = buf;
                buf = '';
                parseDepLine(entry, entryKey(entry), st, deps);
            }
            continue;
        }
        const et = depEntryTarget(section);
        if (et !== null) {
            buf = buf === '' ? line : buf + ' ' + line;
            if (valueBalanced(buf)) {
                const entry = buf;
                buf = '';
                let nm = section;
                const pos = nm.lastIndexOf('.');
                if (pos >= 0) nm = nm.slice(pos + 1);
                parseDepLine(entry, nm, et, deps);
            }
            continue;
        }
    }
    return { members, deps, features };
}

function featItems(info, name) {
    for (const f of info.features) {
        if (f.name === name) return f.items;
    }
    return [];
}

function pushUnique(v, s) {
    if (!v.includes(s)) v.push(s);
}

function featuresActive(info, wanted) {
    const act = [];
    for (const w of wanted) pushUnique(act, w);
    for (let i = 0; i < act.length; i++) {
        for (const it of featItems(info, act[i])) {
            if (it.startsWith('dep:')) continue;
            const slash = it.indexOf('/');
            if (slash >= 0) {
                const baseRaw = it.slice(0, slash).trim();
                const weak = baseRaw.endsWith('?');
                const base = baseRaw.replace(/\?$/, '');
                if (base && !weak) pushUnique(act, base);
                continue;
            }
            pushUnique(act, it);
        }
    }
    return act;
}

function depFeatureExtras(info, active, dep) {
    const out = [];
    for (const a of active) {
        for (const it of featItems(info, a)) {
            const slash = it.indexOf('/');
            if (slash < 0) continue;
            const baseRaw = it.slice(0, slash).trim();
            const base = baseRaw.replace(/\?$/, '');
            if (base === dep) {
                const f = it.slice(slash + 1).trim();
                if (f) pushUnique(out, f);
            }
        }
    }
    return out;
}

function depIsActive(info, d, active) {
    if (!targetActive(d.target)) return false;
    if (!d.optional) return true;
    for (const a of active) {
        for (const it of featItems(info, a)) {
            if (it === 'dep:' + d.name) return true;
        }
    }
    return active.includes(d.name);
}

function groupInner(t, name) {
    if (!t.startsWith(name)) return null;
    const rest = t.slice(name.length);
    if (rest.startsWith('(') && rest.endsWith(')')) return rest.slice(1, -1);
    return null;
}

function splitTop(s, sep) {
    const out = [];
    let depth = 0;
    let cur = '';
    for (const ch of s) {
        if (ch === '(') {
            depth += 1;
            cur += ch;
        } else if (ch === ')') {
            depth -= 1;
            cur += ch;
        } else if (ch === sep && depth === 0) {
            out.push(cur.trim());
            cur = '';
        } else {
            cur += ch;
        }
    }
    if (cur.trim() !== '') out.push(cur.trim());
    return out;
}

function cfgKv(key, val) {
    if (key === 'target_arch') return val === 'wasm32';
    if (key === 'target_os') return val === 'unknown';
    if (key === 'target_family') return val === 'wasm';
    if (key === 'target_pointer_width') return val === '32';
    if (key === 'target_endian') return val === 'little';
    return false;
}

function cfgExpr(s) {
    const t = s.trim();
    let inner = groupInner(t, 'all');
    if (inner !== null) return splitTop(inner, ',').every((p) => cfgExpr(p));
    inner = groupInner(t, 'any');
    if (inner !== null) return splitTop(inner, ',').some((p) => cfgExpr(p));
    inner = groupInner(t, 'not');
    if (inner !== null) return !cfgExpr(inner);
    if (['unix', 'windows', 'test', 'debug_assertions'].includes(t)) return false;
    const eq = t.indexOf('=');
    if (eq >= 0) {
        const key = t.slice(0, eq).trim().replace(/^['"]|['"]$/g, '');
        const val = t.slice(eq + 1).trim().replace(/^['"]|['"]$/g, '');
        return cfgKv(key, val);
    }
    return false;
}

function targetActive(target) {
    const t = (target ?? '').trim().replace(/^['"]|['"]$/g, '');
    if (t === '') return true;
    if (t.startsWith('cfg(') && t.endsWith(')')) return cfgExpr(t.slice(4, -1));
    return t === 'wasm32-unknown-unknown';
}

function depDirCandidates(project, dir, d) {
    if (d.path) return [joinRel(dir, d.path)];
    const rootVendor = joinDir('vendor', d.name);
    if (project.has(rootVendor + '/Cargo.toml')) return [rootVendor];
    if (dir !== '') {
        const local = joinDir(joinDir(dir, 'vendor'), d.name);
        if (project.has(local + '/Cargo.toml')) return [local];
    }
    return [];
}

function joinRel(base, rel) {
    const parts = [];
    for (const c of (base === '' ? [] : base.split('/'))) {
        if (c !== '' && c !== '.') parts.push(c);
    }
    for (const c of rel.split('/')) {
        if (c === '' || c === '.') continue;
        if (c === '..') {
            if (parts.length === 0) throw new Error('path leaves project root: ' + rel);
            parts.pop();
            continue;
        }
        parts.push(c);
    }
    return parts.join('/');
}

function joinDir(base, name) {
    return base === '' ? name : base + '/' + name;
}

function moduleBase(path) {
    if (path.endsWith('/mod.rs')) return path.slice(0, -'/mod.rs'.length);
    const cut = path.lastIndexOf('/');
    const parent = cut < 0 ? '' : path.slice(0, cut);
    const file = path.slice(cut + 1);
    const stem = file.endsWith('.rs') ? file.slice(0, -3) : file;
    if (stem === 'lib' || stem === 'main') return parent;
    return parent === '' ? stem : parent + '/' + stem;
}

function visitModule(path, base, project, seen, out, active, claimed) {
    if (!project.has(path) || seen.has(path)) return;
    seen.add(path);
    out.push(path);
    const text = project.get(path).toString('utf8');
    const dir = fileDir(path);
    for (const d of modDecls(text, active)) {
        const cb = base + '/' + d.name;
        claimed.add(cb + '.rs');
        claimed.add(cb + '/mod.rs');
        if (d.claim) claimed.add(joinRel(dir, d.claim));
        if (d.path) {
            const joined = joinRel(dir, d.path);
            claimed.add(joined);
            visitModule(joined, fileDir(joined), project, seen, out, active, claimed);
            continue;
        }
        visitModule(cb + '.rs', cb, project, seen, out, active, claimed);
        visitModule(cb + '/mod.rs', cb, project, seen, out, active, claimed);
    }
}

function crateFiles(project, dir) {
    const prefix = dir === '' ? 'src/' : dir + '/src/';
    return [...project.keys()]
        .filter((k) => k.startsWith(prefix) && k.endsWith('.rs') && !k.endsWith('/tests.rs'))
        .sort();
}

function crateSource(project, dir, stack, seen, out, wanted, allFeats) {
    if (stack.includes(dir)) {
        throw new Error('cyclic path dependency at ' + dir);
    }
    stack.push(dir);
    const manifestPath = joinDir(dir, 'Cargo.toml');
    const manifest = project.has(manifestPath)
        ? project.get(manifestPath).toString('utf8')
        : '';
    const info = manifestInfo(manifest);
    const active = featuresActive(info, wanted ?? ['default']);
    if (allFeats) {
        for (const nm of active) {
            if (nm !== 'default') pushUnique(allFeats, nm);
        }
    }
    for (const d of info.deps) {
        if (!depIsActive(info, d, active)) continue;
        const cands = depDirCandidates(project, dir, d);
        if (cands.length === 0) continue;
        const depDir = cands[0];
        const libPath = depDir === '' ? 'src/lib.rs' : depDir + '/src/lib.rs';
        if (!project.has(libPath)) continue;
        const dwanted = [...d.features];
        for (const f of depFeatureExtras(info, active, d.name)) pushUnique(dwanted, f);
        if (!d.noDefault) dwanted.push('default');
        crateSource(project, depDir, stack, seen, out, dwanted, allFeats);
    }
    const claimed = new Set();
    const lib = joinDir(dir, 'src/lib.rs');
    if (!project.has(lib)) {
        throw new Error(joinDir(dir, 'src/lib.rs') + ' is missing');
    }
    visitModule(lib, moduleBase(lib), project, seen, out, active, claimed);
    for (const f of crateFiles(project, dir)) {
        if (claimed.has(f)) continue;
        visitModule(f, moduleBase(f), project, seen, out, active, claimed);
    }
    stack.pop();
}

export function orderProjectSources(project, features = [], allFeats = null) {
    const seen = new Set();
    const out = [];
    const stack = [];
    const rootText = project.has('Cargo.toml')
        ? project.get('Cargo.toml').toString('utf8')
        : '';
    const root = manifestInfo(rootText);
    const rootWanted = ['default', ...features];
    if (root.members.length === 0) {
        crateSource(project, '', stack, seen, out, rootWanted, allFeats);
    } else {
        for (const m of root.members) crateSource(project, joinRel('', m), stack, seen, out, rootWanted, allFeats);
        if (project.has('src/lib.rs')) crateSource(project, '', stack, seen, out, rootWanted, allFeats);
    }
    return out;
}

export async function buildProject(runner, project, opts = {}) {
    if (!project.has('src/lib.rs')) {
        throw new Error('project: src/lib.rs is missing');
    }
    let manifest = { glueMode: 'minimal', glueName: '', buildBackend: '' };
    if (project.has('wasmrustwasm.toml')) {
        manifest = manifestOpts(project.get('wasmrustwasm.toml').toString('utf8'));
    }
    if (manifest.glueMode !== 'minimal') {
        throw new Error(
            "wasmrustwasm.toml: glue mode '" + manifest.glueMode +
            "' is not supported by the selfhost driver (only 'minimal')"
        );
    }
    let name = opts.name ?? '';
    if (!name) name = manifest.glueName;
    if (!name) name = targetName(project);
    if (!/^[A-Za-z0-9_-]{1,128}$/.test(name)) {
        throw new Error(
            "glue-name '" + name + "' is invalid: only A-Z, a-z, 0-9, '-' and '_' allowed (no path)"
        );
    }

    const allFeats = [];
    const files = orderProjectSources(project, opts.features ?? [], allFeats);
    const feats = allFeats.filter((n) => n !== 'default');
    let text = '';
    if (feats.length > 0) {
        text += '#[features(' + feats.map((f) => '"' + f + '"').join(',') + ')]\n';
    }
    const release = opts.release !== false;
    if (profileDebugAssertions(project.get('Cargo.toml'), release)) {
        text += '#[profile(debug_assertions)]\n';
    }
    for (const k of files) {
        text += stripPathAttrs(project.get(k).toString('utf8'));
        text += '\n';
    }

    const wasm = await runner.compile(text);
    const funcs = wasmInfo(wasm);
    const glueText = minimalGlue(name, funcs);
    const tsText = minimalTs(name, funcs);
    const htmlText = demoHtml(name, funcs);
    const zip = writeZipStore([
        { name: name + '.wasm', data: wasm },
        { name: name + '.js', data: Buffer.from(glueText, 'utf8') },
        { name: name + '.d.ts', data: Buffer.from(tsText, 'utf8') },
        { name: 'index.html', data: Buffer.from(htmlText, 'utf8') },
    ]);
    return { zip, wasm, name, funcs, glueText, tsText, htmlText, text };
}

export async function buildProjectFromZip(runner, zipBytes, opts = {}) {
    const bytes = Buffer.isBuffer(zipBytes) ? zipBytes : Buffer.from(zipBytes);
    return buildProject(runner, normalizeProject(readZip(bytes)), opts);
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const argv = process.argv.slice(2);
    if (argv.length < 3) {
        console.error('usage: node selfhost_build.mjs <compiler.wasm> <in.zip|dir> <out.zip> [--name n] [--outdir d]');
        process.exit(2);
    }
    const compilerWasm = argv[0];
    const input = argv[1];
    const outZip = argv[2];
    let name = '';
    let outDir = '';
    const features = [];
    for (let i = 3; i < argv.length; i++) {
        if (argv[i] === '--name') {
            name = argv[++i];
        } else if (argv[i] === '--outdir') {
            outDir = argv[++i];
        } else if (argv[i] === '--features') {
            for (const part of (argv[++i] ?? '').split(',')) {
                const nm = part.trim();
                if (nm) features.push(nm);
            }
        }
    }
    const runner = await createRunner(new Uint8Array(readFileSync(compilerWasm)));
    const project = loadProject(input);
    const built = await buildProject(runner, project, { name, features });
    writeFileSync(outZip, built.zip);
    if (outDir) {
        mkdirSync(outDir, { recursive: true });
        writeFileSync(join(outDir, built.name + '.wasm'), built.wasm);
        writeFileSync(join(outDir, built.name + '.js'), built.glueText);
        writeFileSync(join(outDir, built.name + '.d.ts'), built.tsText);
        writeFileSync(join(outDir, 'index.html'), built.htmlText);
    }
    console.log(
        'OK ' + built.wasm.length + ' bytes, ' + built.funcs.length + ' exports, name=' + built.name +
        ' -> ' + outZip
    );
}
