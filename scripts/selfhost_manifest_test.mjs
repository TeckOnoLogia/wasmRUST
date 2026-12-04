import { targetName, profileDebugAssertions } from './selfhost_build.mjs';

function project(files) {
    const m = new Map();
    for (const [k, v] of Object.entries(files)) m.set(k, Buffer.from(v, 'utf8'));
    return m;
}

const libProj = project({
    'Cargo.toml': '[package]\nname = "pkg"\nversion = "0.1.0"\n\n[lib]\nname = "mylib"\n',
    'src/lib.rs': 'pub fn f() -> i32 { 1 }\n',
});
if (targetName(libProj) !== 'mylib') throw new Error('lib-name: ' + targetName(libProj));

const binProj = project({
    'Cargo.toml': '[package]\nname = "pkg"\nversion = "0.1.0"\n\n[[bin]]\nname = "tool"\npath = "src/main.rs"\n',
    'src/main.rs': 'fn main() {}\n',
});
if (targetName(binProj) !== 'tool') throw new Error('bin-name: ' + targetName(binProj));

const plain = project({
    'Cargo.toml': '[package]\nname = "plain"\nversion = "0.1.0"\n',
    'src/lib.rs': 'pub fn f() -> i32 { 1 }\n',
});
if (targetName(plain) !== 'plain') throw new Error('pkg-name: ' + targetName(plain));

const noBinName = project({
    'Cargo.toml': '[package]\nname = "pkg2"\nversion = "0.1.0"\n',
    'src/main.rs': 'fn main() {}\n',
});
if (targetName(noBinName) !== 'pkg2') throw new Error('bin-default: ' + targetName(noBinName));

const rel = '[package]\nname = "p"\n\n[profile.release]\ndebug-assertions = true\n';
const dev = '[package]\nname = "p"\n\n[profile.dev]\ndebug-assertions = false\n';
if (profileDebugAssertions(rel, true) !== true) throw new Error('profile.release=true');
if (profileDebugAssertions(dev, false) !== false) throw new Error('profile.dev=false');
if (profileDebugAssertions('[package]\nname = "p"\n', true) !== false) throw new Error('release default');
if (profileDebugAssertions('[package]\nname = "p"\n', false) !== true) throw new Error('dev default');

console.log('selfhost-manifest: ok');
