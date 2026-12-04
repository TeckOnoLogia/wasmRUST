import { orderProjectSources } from './selfhost_build.mjs';

function project(files) {
    return new Map(Object.entries(files).map(([k, v]) => [k, Buffer.from(v, 'utf8')]));
}

const p = project({
    'Cargo.toml': '[package]\nname = "app"\n[dependencies]\nutil = { path = "crates/util" }\n',
    'src/lib.rs': '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { util::triple(n) + 1 }\n',
    'crates/util/Cargo.toml': '[package]\nname = "util"\n',
    'crates/util/src/lib.rs': 'mod inner;\npub fn triple(n: i32) -> i32 { inner::scale(n) * 3 }\n',
    'crates/util/src/inner.rs': 'pub fn scale(n: i32) -> i32 { n }\n',
});
const order = orderProjectSources(p);
const pos = (needle) => order.findIndex((f) => p.get(f).toString('utf8').includes(needle));
if (pos('fn triple') >= pos('fn run')) throw new Error('dep not before root: ' + JSON.stringify(order));
if (pos('fn scale') < 0) throw new Error('dep module missing');
if (order[0] !== 'crates/util/src/lib.rs') throw new Error('dep first: ' + JSON.stringify(order));

const ws = project({
    'Cargo.toml': '[workspace]\nmembers = ["crates/a", "crates/b"]\n',
    'crates/a/Cargo.toml': '[package]\nname = "a"\n[dependencies]\nb = { path = "../b" }\n',
    'crates/a/src/lib.rs': '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { b::value() + n }\n',
    'crates/b/Cargo.toml': '[package]\nname = "b"\n',
    'crates/b/src/lib.rs': 'pub fn value() -> i32 { 40 }\n',
});
const wsOrder = orderProjectSources(ws);
const wpos = (needle) => wsOrder.findIndex((f) => ws.get(f).toString('utf8').includes(needle));
if (wpos('fn value') >= wpos('fn run')) throw new Error('workspace dep not before member: ' + JSON.stringify(wsOrder));

const cyc = project({
    'Cargo.toml': '[package]\nname = "a"\n[dependencies]\nb = { path = "b" }\n',
    'src/lib.rs': 'pub fn a_marker() -> i32 { 1 }\n',
    'b/Cargo.toml': '[package]\nname = "b"\n[dependencies]\na = { path = ".." }\n',
    'b/src/lib.rs': 'pub fn b_marker() -> i32 { 2 }\n',
});
let rejected = false;
try {
    orderProjectSources(cyc);
} catch (e) {
    rejected = String(e.message).includes('cyclic');
}
if (!rejected) throw new Error('cycle not rejected');

console.log('pathdeps=ok order=' + order.join(','));

const pm = project({
    'Cargo.toml': '[package]\nname = "pm"\n',
    'src/lib.rs': '#[path = "alt/impl.rs"]\nmod util;\n#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { util::f(n) }\n',
    'src/alt/impl.rs': 'pub mod sub;\npub fn f(n: i32) -> i32 { sub::g(n) + 1 }\n',
    'src/alt/sub.rs': 'pub fn g(n: i32) -> i32 { n + 2 }\n',
});
const pmOrder = orderProjectSources(pm);
if (!pmOrder.includes('src/alt/impl.rs')) throw new Error('path module missing: ' + JSON.stringify(pmOrder));
if (!pmOrder.includes('src/alt/sub.rs')) throw new Error('path child module missing: ' + JSON.stringify(pmOrder));
if (pmOrder.includes('src/util.rs')) throw new Error('wrong default path: ' + JSON.stringify(pmOrder));
console.log('pathattr=ok');

const caCargo = '[package]\nname = "ca"\n\n[features]\ndefault = ["alt"]\nalt = []\n';
const caLib = '#[cfg_attr(feature = "alt", path = "alt/impl.rs")]\nmod util;\n#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { util::f(n) }\n';
const ca = project({
    'Cargo.toml': caCargo,
    'src/lib.rs': caLib,
    'src/util.rs': 'pub fn f(n: i32) -> i32 { n + 1 }\n',
    'src/alt/impl.rs': 'pub fn f(n: i32) -> i32 { n * 10 }\n',
});
const caOrder = orderProjectSources(ca);
if (!caOrder.includes('src/alt/impl.rs')) throw new Error('cfg_attr alt missing: ' + JSON.stringify(caOrder));
if (caOrder.includes('src/util.rs')) throw new Error('cfg_attr default duplicated: ' + JSON.stringify(caOrder));

const cb = project({
    'Cargo.toml': '[package]\nname = "cb"\n\n[features]\nalt = []\n',
    'src/lib.rs': caLib,
    'src/util.rs': 'pub fn f(n: i32) -> i32 { n + 1 }\n',
    'src/alt/impl.rs': 'pub fn f(n: i32) -> i32 { n * 10 }\n',
});
const cbOrder = orderProjectSources(cb);
if (!cbOrder.includes('src/util.rs')) throw new Error('cfg_attr inactive: default missing: ' + JSON.stringify(cbOrder));
if (cbOrder.includes('src/alt/impl.rs')) throw new Error('cfg_attr inactive: alt present: ' + JSON.stringify(cbOrder));

const ccOrder = orderProjectSources(cb, ['alt']);
if (!ccOrder.includes('src/alt/impl.rs')) throw new Error('cfg_attr --features alt missing: ' + JSON.stringify(ccOrder));
if (ccOrder.includes('src/util.rs')) throw new Error('cfg_attr --features alt: default present: ' + JSON.stringify(ccOrder));

const cd = project({
    'Cargo.toml': '[package]\nname = "cd"\n',
    'src/lib.rs': '#[cfg_attr(not(feature = "off"), path = "alt/impl.rs")]\nmod util;\n#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { util::f(n) }\n',
    'src/util.rs': 'pub fn f(n: i32) -> i32 { n + 1 }\n',
    'src/alt/impl.rs': 'pub fn f(n: i32) -> i32 { n * 10 }\n',
});
const cdOrder = orderProjectSources(cd);
if (!cdOrder.includes('src/alt/impl.rs')) throw new Error('cfg_attr not(feature) missing: ' + JSON.stringify(cdOrder));

let ceBad = false;
try {
    const ce = project({
        'Cargo.toml': '[package]\nname = "ce"\n',
        'src/lib.rs': '#[cfg_attr(target_os = "linux", path = "alt/impl.rs")]\nmod util;\n#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { util::f(n) }\n',
        'src/util.rs': 'pub fn f(n: i32) -> i32 { n + 1 }\n',
        'src/alt/impl.rs': 'pub fn f(n: i32) -> i32 { n * 10 }\n',
    });
    orderProjectSources(ce);
} catch (e) {
    ceBad = String(e.message).includes('not supported');
}
if (!ceBad) throw new Error('cfg_attr unknown predicate not rejected');
console.log('cfgattr=ok');
