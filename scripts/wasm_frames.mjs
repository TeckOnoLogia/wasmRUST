import { readFileSync } from 'node:fs';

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

function parse(bytes) {
    const buf = Buffer.from(bytes);
    let p = 8;
    const types = [];
    const funcTypes = [];
    const bodies = [];
    const names = new Map();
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
                types.push(np);
                p += np;
                let nr;
                [nr, p] = uleb(buf, p);
                p += nr;
            }
        } else if (id === 3) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                let t;
                [t, p] = uleb(buf, p);
                funcTypes.push(t);
            }
        } else if (id === 10) {
            let n;
            [n, p] = uleb(buf, p);
            for (let i = 0; i < n; i++) {
                let bs;
                [bs, p] = uleb(buf, p);
                const bend = p + bs;
                let q = p;
                let groups;
                [groups, q] = uleb(buf, q);
                let locals = 0;
                for (let g = 0; g < groups; g++) {
                    let cnt;
                    [cnt, q] = uleb(buf, q);
                    q++;
                    locals += cnt;
                }
                bodies.push(locals);
                p = bend;
            }
        } else if (id === 0) {
            const nameLen = p;
            let np = nameLen;
            let len;
            [len, np] = uleb(buf, np);
            const secEnd = Math.min(np + len, end);
            let q = np;
            while (q < secEnd) {
                const sub = buf[q++];
                let ss;
                [ss, q] = uleb(buf, q);
                const send = q + ss;
                if (sub === 1) {
                    let n;
                    [n, q] = uleb(buf, q);
                    for (let i = 0; i < n; i++) {
                        let idx;
                        [idx, q] = uleb(buf, q);
                        let sl;
                        [sl, q] = uleb(buf, q);
                        names.set(idx, buf.toString('utf8', q, q + sl));
                        q += sl;
                    }
                }
                q = send;
            }
        }
        p = end;
    }
    return { types, funcTypes, bodies, names };
}

const file = process.argv[2];
if (!file) {
    console.error('aufruf: node wasm_frames.mjs <modul.wasm> [--top n]');
    process.exit(2);
}
const top = Number(process.argv[4] ?? 15);
const m = parse(readFileSync(file));
const rows = [];
for (let i = 0; i < m.bodies.length; i++) {
    const params = m.types[m.funcTypes[i]] ?? 0;
    rows.push({ i, total: params + m.bodies[i], params, locals: m.bodies[i], name: m.names.get(i) ?? ('fn' + i) });
}
rows.sort((a, b) => b.total - a.total);
for (const r of rows.slice(0, top)) {
    console.log(`${String(r.total).padStart(6)}  params=${r.params} locals=${r.locals}  ${r.name}`);
}
