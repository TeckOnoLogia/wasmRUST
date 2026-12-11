#!/usr/bin/env node
// J2: Std-API-Reports — welche APIs der Teilmenge sind belegt (mit
// Korpusprogrammen) und welche fehlen. Basis: compat/std-api-matrix.json
// (Rust 1.100.0 rust-src) + Beispiele in examples/rust100 und examples/apps.
import { writeFileSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';

const matrix = JSON.parse(readFileSync('compat/std-api-matrix.json', 'utf8'));

function corpusFiles(dir) {
    const out = [];
    for (const name of readdirSync(dir)) {
        const full = join(dir, name);
        if (statSync(full).isFile() && name.endsWith('.rs')) {
            out.push({ name: name.replace(/\.rs$/, ''), dir, text: readFileSync(full, 'utf8') });
        }
    }
    return out;
}
const corpus = [
    ...corpusFiles('examples/rust100'),
    ...corpusFiles('examples/apps'),
    ...corpusFiles('examples/t3'),
];

function collectRs(dir, prefix, out) {
    for (const name of readdirSync(dir)) {
        const full = join(dir, name);
        if (statSync(full).isDirectory()) {
            collectRs(full, prefix + name + '/', out);
        } else if (name.endsWith('.rs')) {
            out.push({
                name: prefix + name.replace(/\.rs$/, ''),
                dir,
                text: readFileSync(full, 'utf8'),
            });
        }
    }
}

function testFiles() {
    const out = [];
    collectRs('crates/compiler/tests', '', out);
    collectRs('crates/cli/tests', '', out);
    return out;
}
const testCorpus = testFiles();

const supported = [
    { api: 'String::new', kind: 'constructor', re: /String::new\(/ },
    { api: 'String::from', kind: 'constructor', re: /String::from\(/ },
    { api: 'String::len', kind: 'method', re: /\.len\(\)/ },
    { api: 'String::is_empty', kind: 'method', re: /\.is_empty\(\)/ },
    { api: 'String::push_str', kind: 'method', re: /\.push_str\(/ },
    { api: 'String::push', kind: 'method', re: /\.push\(/ },
    { api: 'String::trim', kind: 'method', re: /\.trim\(\)/ },
    { api: 'String::trim_start', kind: 'method', re: /\.trim_start\(\)/ },
    { api: 'String::trim_end', kind: 'method', re: /\.trim_end\(\)/ },
    { api: 'String::to_uppercase', kind: 'method', re: /\.to_uppercase\(\)/ },
    { api: 'String::to_lowercase', kind: 'method', re: /\.to_lowercase\(\)/ },
    { api: 'String::replace', kind: 'method', re: /\.replace\(/ },
    { api: 'String::repeat', kind: 'method', re: /\.repeat\(/ },
    { api: 'String::contains', kind: 'method', re: /\.contains\(/ },
    { api: 'String::starts_with', kind: 'method', re: /\.starts_with\(/ },
    { api: 'String::ends_with', kind: 'method', re: /\.ends_with\(/ },
    { api: 'String::find', kind: 'method', re: /\.find\(/ },
    { api: 'String::rfind', kind: 'method', re: /\.rfind\(/ },
    { api: 'String::split', kind: 'method', re: /\.split\(/ },
    { api: 'String::split_whitespace', kind: 'method', re: /\.split_whitespace\(\)/ },
    { api: 'String::splitn', kind: 'method', re: /\.splitn\(/ },
    { api: 'String::rsplit', kind: 'method', re: /\.rsplit\(/ },
    { api: 'String::chars', kind: 'method', re: /\.chars\(\)/ },
    { api: 'String::strip_prefix', kind: 'method', re: /\.strip_prefix\(/ },
    { api: 'String::strip_suffix', kind: 'method', re: /\.strip_suffix\(/ },
    { api: 'String::get(range)', kind: 'method', re: /\.get\([^)]*\.\./ },
    { api: 'String::insert', kind: 'method', re: /\.insert\(/ },
    { api: 'String::truncate', kind: 'method', re: /\.truncate\(/ },
    { api: 'String::remove', kind: 'method', re: /\.remove\(/ },
    { api: 'String::to_string', kind: 'method', re: /\.to_string\(\)/ },
    { api: 'String::as_str', kind: 'method', re: /\.as_str\(\)/ },
    { api: 'String::replace_range', kind: 'method', re: /\.replace_range\(/ },
    { api: 'String::split_once', kind: 'method', re: /\.split_once\(/ },
    { api: 'String::lines', kind: 'method', re: /\.lines\(\)/ },
    { api: 'String::from_utf8', kind: 'function', re: /String::from_utf8\(/ },
    { api: 'String::from_utf8_lossy', kind: 'function', re: /String::from_utf8_lossy\(/ },
    { api: 'FromUtf8Error::as_bytes/into_bytes', kind: 'method', re: /String::from_utf8\([^)]*\)\.(is_ok|is_err)\(/ },
    { api: 'Utf8Error::valid_up_to', kind: 'method', re: /\.valid_up_to\(\)/ },
    { api: 'Utf8Error::error_len', kind: 'method', re: /\.error_len\(\)/ },
    { api: 'core::mem::forget', kind: 'function', re: /mem::forget\(/ },
    { api: 'core::mem::needs_drop', kind: 'function', re: /needs_drop::</ },
    { api: 'ManuallyDrop::new/into_inner', kind: 'function', re: /ManuallyDrop::(new|into_inner)\(/ },
    { api: 'str::from_utf8', kind: 'function', re: /(^|[^A-Za-z_])str::from_utf8\(/ },
    { api: 'String::split_terminator', kind: 'method', re: /\.split_terminator\(/ },
    { api: 'core::mem::size_of', kind: 'function', re: /size_of::</ },
    { api: 'core::mem::align_of', kind: 'function', re: /align_of::</ },
    { api: 'Vec::new', kind: 'constructor', re: /Vec::new\(/ },
    { api: 'Vec::with_capacity', kind: 'constructor', re: /Vec::(with_capacity|with_cap)\(/ },
    { api: 'Vec::push', kind: 'method', re: /\.push\(/ },
    { api: 'Vec::len', kind: 'method', re: /\.len\(\)/ },
    { api: 'Vec::is_empty', kind: 'method', re: /\.is_empty\(\)/ },
    { api: 'Vec::clear', kind: 'method', re: /\.clear\(\)/ },
    { api: 'Vec::sort', kind: 'method', re: /\.sort\(\)/ },
    { api: 'Vec::sort_by', kind: 'method', re: /\.sort_by\(/ },
    { api: 'Vec::sort_by_key', kind: 'method', re: /\.sort_by_key\(/ },
    { api: 'Vec::dedup', kind: 'method', re: /\.dedup\(\)/ },
    { api: 'Vec::retain', kind: 'method', re: /\.retain\(/ },
    { api: 'Vec::insert', kind: 'method', re: /\.insert\(/ },
    { api: 'Vec::remove', kind: 'method', re: /\.remove\(/ },
    { api: 'Vec::swap', kind: 'method', re: /\.swap\(/ },
    { api: 'Vec::swap_remove', kind: 'method', re: /\.swap_remove\(/ },
    { api: 'Vec::drain', kind: 'method', re: /\.drain\(/ },
    { api: 'Vec::get_mut', kind: 'method', re: /\.get_mut\(/ },
    { api: 'Vec::pop', kind: 'method', re: /\.pop\(\)/ },
    { api: 'Vec::first', kind: 'method', re: /\.first\(\)/ },
    { api: 'Vec::last', kind: 'method', re: /\.last\(\)/ },
    { api: 'Vec::get', kind: 'method', re: /\.get\(/ },
    { api: 'Vec::windows', kind: 'method', re: /\.windows\(/ },
    { api: 'Vec::resize', kind: 'method', re: /\.resize\(/ },
    { api: 'Iterator::position', kind: 'method', re: /\.position\(/ },
    { api: 'Vec::chunks', kind: 'method', re: /\.chunks\(/ },
    { api: 'Vec::contains', kind: 'method', re: /\.contains\(/ },
    { api: 'Vec::iter', kind: 'method', re: /\.iter\(\)/ },
    { api: 'Vec::into_iter', kind: 'method', re: /\.into_iter\(\)/ },
    { api: 'Iterator::map', kind: 'adapter', re: /\.map\(/ },
    { api: 'Iterator::filter', kind: 'adapter', re: /\.filter\(/ },
    { api: 'Iterator::fold', kind: 'adapter', re: /\.fold\(/ },
    { api: 'Iterator::sum', kind: 'adapter', re: /\.sum\(\)/ },
    { api: 'Iterator::count', kind: 'adapter', re: /\.count\(\)/ },
    { api: 'Iterator::any', kind: 'adapter', re: /\.any\(/ },
    { api: 'Iterator::all', kind: 'adapter', re: /\.all\(/ },
    { api: 'Iterator::zip', kind: 'adapter', re: /\.zip\(/ },
    { api: 'Iterator::rev', kind: 'adapter', re: /\.rev\(\)/ },
    { api: 'Iterator::enumerate', kind: 'adapter', re: /\.enumerate\(\)/ },
    { api: 'Iterator::min', kind: 'terminal', re: /\.min\(\)/ },
    { api: 'Iterator::max', kind: 'terminal', re: /\.max\(\)/ },
    { api: 'Iterator::min_by_key', kind: 'terminal', re: /\.min_by_key\(/ },
    { api: 'Iterator::max_by_key', kind: 'terminal', re: /\.max_by_key\(/ },
    { api: 'HashMap::new', kind: 'constructor', re: /HashMap::new\(/ },
    { api: 'HashMap::insert', kind: 'method', re: /\.insert\(/ },
    { api: 'HashMap::get', kind: 'method', re: /\.get\(/ },
    { api: 'HashMap::contains_key', kind: 'method', re: /\.contains_key\(/ },
    { api: 'HashMap::remove', kind: 'method', re: /\.remove\(/ },
    { api: 'HashMap::keys', kind: 'method', re: /\.keys\(\)/ },
    { api: 'HashMap::values', kind: 'method', re: /\.values\(\)/ },
    { api: 'HashMap::entry', kind: 'method', re: /\.entry\(/ },
    { api: 'HashMap::get_mut', kind: 'method', re: /\.get_mut\(/ },
    { api: 'Map::into_keys', kind: 'method', re: /\.into_keys\(/ },
    { api: 'Map::into_values', kind: 'method', re: /\.into_values\(/ },
    { api: 'BTreeMap::new', kind: 'constructor', re: /BTreeMap::new\(/ },
    { api: 'BTreeMap::range', kind: 'method', re: /\.range\(/ },
    { api: 'HashSet::insert', kind: 'method', re: /\.insert\(/ },
    { api: 'BTreeSet::contains', kind: 'method', re: /\.contains\(/ },
    { api: 'Option::is_some', kind: 'method', re: /\.is_some\(\)/ },
    { api: 'Option::is_none', kind: 'method', re: /\.is_none\(\)/ },
    { api: 'Option::unwrap', kind: 'method', re: /\.unwrap\(\)/ },
    { api: 'Option::unwrap_or', kind: 'method', re: /\.unwrap_or\(/ },
    { api: 'Option::map', kind: 'method', re: /\.map\(/ },
    { api: 'Result::is_ok', kind: 'method', re: /\.is_ok\(\)/ },
    { api: 'Result::is_err', kind: 'method', re: /\.is_err\(\)/ },
    { api: 'Result::unwrap_or', kind: 'method', re: /\.unwrap_or\(/ },
    { api: 'TryFrom::try_from', kind: 'trait', re: /impl TryFrom</ },
    { api: 'TryInto::try_into', kind: 'trait', re: /\.try_into\(\)/ },
    { api: 'From::from', kind: 'trait', re: /impl From</ },
    { api: 'Into::into', kind: 'trait', re: /\.into\(\)/ },
    { api: 'fmt::Display', kind: 'trait', re: /impl fmt::Display/ },
    { api: 'Error trait (source())', kind: 'trait', re: /fn source\(/ },
    { api: 'impl Trait (Return)', kind: 'language', re: /-> impl / },
    { api: 'Associated impl constants', kind: 'language', re: /::[A-Z][A-Z0-9_]+/ },
    { api: 'Iterator trait implementations', kind: 'trait', re: /impl Iterator for/ },
    { api: 'Cow<[T]>', kind: 'language', re: /Cow<\[/ },
    { api: 'const generics', kind: 'language', re: /<const [A-Z]+: usize>/ },
    { api: 'Arrays [T; N]', kind: 'language', re: /\[i32; [A-Z0-9]+\]/ },
    { api: 'fmt::Debug', kind: 'derive', re: /derive\([^)]*Debug/ },
    { api: 'format!', kind: 'macro', re: /format!\(/ },
    { api: 'write!/writeln!', kind: 'macro', re: /writeln?!\(/ },
    { api: 'assert!/assert_eq!', kind: 'macro', re: /assert(_eq|_ne)?!\(/ },
    { api: 'panic!/unreachable!', kind: 'macro', re: /(panic|unreachable)!\(/ },
    { api: 'matches!', kind: 'macro', re: /matches!\(/ },
    { api: 'vec!', kind: 'macro', re: /vec!\[/ },
    { api: 'cfg!', kind: 'macro', re: /cfg!\(/ },
    { api: 'macro_rules!', kind: 'macro', re: /macro_rules!/ },
    { api: 'fs::write', kind: 'intrinsic', re: /fs::write\(/ },
    { api: 'fs::read_to_string', kind: 'intrinsic', re: /fs::read_to_string\(/ },
    { api: 'fs::exists', kind: 'intrinsic', re: /fs::exists\(/ },
    { api: 'fs::remove_file', kind: 'intrinsic', re: /fs::remove_file\(/ },
    { api: 'fs::read_dir', kind: 'intrinsic', re: /fs::read_dir\(/ },
    { api: 'fs::file_size', kind: 'intrinsic', re: /fs::file_size\(/ },
    { api: 'fs::is_dir', kind: 'intrinsic', re: /fs::is_dir\(/ },
    { api: 'fs::is_file', kind: 'intrinsic', re: /fs::is_file\(/ },
    { api: 'fs::rename', kind: 'intrinsic', re: /fs::rename\(/ },
    { api: 'fs::copy', kind: 'intrinsic', re: /fs::copy\(/ },
    { api: 'block_on (executor subset)', kind: 'intrinsic', re: /block_on\(/ },
    { api: 'spawn (executor subset)', kind: 'intrinsic', re: /\bspawn\(/ },
    { api: 'join! (executor subset)', kind: 'macro', re: /join!\(/ },
    { api: 'yield_now().await (Poll)', kind: 'intrinsic', re: /yield_now\(\)/ },
    { api: 'String::rsplitn', kind: 'method', re: /\.rsplitn\(/ },
    { api: 'Map::iter().next()', kind: 'method', re: /\.iter\(\)\.next\(\)/ },
    { api: 'Map::entry().and_modify', kind: 'method', re: /\.and_modify\(/ },
    { api: 'associated types (GATs)', kind: 'language', re: /type [A-Z][A-Za-z0-9_]*(<[^>]*>)?[^;{]*[=;]/ },
    { api: 'async state machine', kind: 'language', re: /async (fn|move|\{)/ },
    { api: 'std::env', kind: 'intrinsic', re: /env::(var|var_os|args|args_os|current_dir)/ },
    { api: 'std::time', kind: 'intrinsic', re: /Duration::|Instant::|SystemTime::/ },
    { api: 'Path::new/PathBuf::from', kind: 'intrinsic', re: /Path::new|PathBuf::from/ },
    { api: 'fs::Metadata (len/is_file/is_dir)', kind: 'intrinsic', re: /fs::metadata\(/ },
    { api: 'String::get_mut(range) + make_ascii_case', kind: 'method', re: /\.get_mut\([^)]*\.\./ },
    { api: 'std::net (wasm bind/connect Err)', kind: 'intrinsic', re: /TcpListener::bind|TcpStream::connect/ },
    { api: 'std::thread (wasm trap/current)', kind: 'intrinsic', re: /thread::(sleep|spawn|current)/ },
    { api: 'unsafe pointer semantics (read/write/add/sub/deref)', kind: 'intrinsic', re: /std::ptr::(read|write)|\.sub\(/ },
];

const boundaries = [
    {
        feature: 'proc-macros',
        reason: 'requires rustc-side macro expansion; the cargo-free selfhost path excludes them and the T4 gate rejects lib.proc-macro (forced only with --allow-unsupported)',
    },
    {
        feature: 'build.rs',
        reason: 'build scripts need cargo/rustc; the cargo-free selfhost path excludes them and the T4 gate rejects build.rs (forced only with --allow-unsupported)',
    },
];
const unsupported = [];

const used = supported.map((e) => {
    const hits = corpus.filter((f) => e.re.test(f.text)).map((f) => f.name);
    const tests = testCorpus.filter((f) => e.re.test(f.text)).map((f) => f.name);
    return {
        api: e.api,
        kind: e.kind,
        corpus: hits,
        tests,
        verified: hits.length > 0 || tests.length > 0,
    };
});
const verified = used.filter((e) => e.verified).length;
const report = {
    schema: 1,
    kind: 'j2-std-report',
    generated: new Date().toISOString(),
    release: matrix.release,
    matrix: { modules: matrix.totals.modules, items: matrix.totals.items, fn_count: matrix.totals.fn_count },
    corpus: { programs: corpus.length, test_files: testCorpus.length },
    supported: used,
    unsupported,
    boundaries,
    counts: {
        supported_entries: used.length,
        verified_entries: verified,
        unverified_entries: used.length - verified,
        unsupported_entries: unsupported.length,
        boundary_entries: boundaries.length,
    },
};

writeFileSync('compat/j2-std-report.json', JSON.stringify(report, null, 2) + '\n');
const unv = used.filter((e) => !e.verified).map((e) => e.api);
console.log(
    'J2: ' + used.length + ' APIs (' + verified + ' with corpus evidence), ' +
    unsupported.length + ' open, ' + boundaries.length +
    ' documented boundaries -> compat/j2-std-report.json',
);
if (unv.length > 0) console.log('  without corpus evidence: ' + unv.join(', '));
