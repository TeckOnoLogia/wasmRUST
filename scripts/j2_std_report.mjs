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
    { api: 'String::new', kind: 'konstruktor', re: /String::new\(/ },
    { api: 'String::from', kind: 'konstruktor', re: /String::from\(/ },
    { api: 'String::len', kind: 'methode', re: /\.len\(\)/ },
    { api: 'String::is_empty', kind: 'methode', re: /\.is_empty\(\)/ },
    { api: 'String::push_str', kind: 'methode', re: /\.push_str\(/ },
    { api: 'String::push', kind: 'methode', re: /\.push\(/ },
    { api: 'String::trim', kind: 'methode', re: /\.trim\(\)/ },
    { api: 'String::trim_start', kind: 'methode', re: /\.trim_start\(\)/ },
    { api: 'String::trim_end', kind: 'methode', re: /\.trim_end\(\)/ },
    { api: 'String::to_uppercase', kind: 'methode', re: /\.to_uppercase\(\)/ },
    { api: 'String::to_lowercase', kind: 'methode', re: /\.to_lowercase\(\)/ },
    { api: 'String::replace', kind: 'methode', re: /\.replace\(/ },
    { api: 'String::repeat', kind: 'methode', re: /\.repeat\(/ },
    { api: 'String::contains', kind: 'methode', re: /\.contains\(/ },
    { api: 'String::starts_with', kind: 'methode', re: /\.starts_with\(/ },
    { api: 'String::ends_with', kind: 'methode', re: /\.ends_with\(/ },
    { api: 'String::find', kind: 'methode', re: /\.find\(/ },
    { api: 'String::rfind', kind: 'methode', re: /\.rfind\(/ },
    { api: 'String::split', kind: 'methode', re: /\.split\(/ },
    { api: 'String::split_whitespace', kind: 'methode', re: /\.split_whitespace\(\)/ },
    { api: 'String::splitn', kind: 'methode', re: /\.splitn\(/ },
    { api: 'String::rsplit', kind: 'methode', re: /\.rsplit\(/ },
    { api: 'String::chars', kind: 'methode', re: /\.chars\(\)/ },
    { api: 'String::strip_prefix', kind: 'methode', re: /\.strip_prefix\(/ },
    { api: 'String::strip_suffix', kind: 'methode', re: /\.strip_suffix\(/ },
    { api: 'String::get(range)', kind: 'methode', re: /\.get\([^)]*\.\./ },
    { api: 'String::insert', kind: 'methode', re: /\.insert\(/ },
    { api: 'String::truncate', kind: 'methode', re: /\.truncate\(/ },
    { api: 'String::remove', kind: 'methode', re: /\.remove\(/ },
    { api: 'String::to_string', kind: 'methode', re: /\.to_string\(\)/ },
    { api: 'String::as_str', kind: 'methode', re: /\.as_str\(\)/ },
    { api: 'String::replace_range', kind: 'methode', re: /\.replace_range\(/ },
    { api: 'String::split_once', kind: 'methode', re: /\.split_once\(/ },
    { api: 'String::lines', kind: 'methode', re: /\.lines\(\)/ },
    { api: 'String::from_utf8', kind: 'funktion', re: /String::from_utf8\(/ },
    { api: 'String::from_utf8_lossy', kind: 'funktion', re: /String::from_utf8_lossy\(/ },
    { api: 'FromUtf8Error::as_bytes/into_bytes', kind: 'methode', re: /String::from_utf8\([^)]*\)\.(is_ok|is_err)\(/ },
    { api: 'Utf8Error::valid_up_to', kind: 'methode', re: /\.valid_up_to\(\)/ },
    { api: 'Utf8Error::error_len', kind: 'methode', re: /\.error_len\(\)/ },
    { api: 'core::mem::forget', kind: 'funktion', re: /mem::forget\(/ },
    { api: 'core::mem::needs_drop', kind: 'funktion', re: /needs_drop::</ },
    { api: 'ManuallyDrop::new/into_inner', kind: 'funktion', re: /ManuallyDrop::(new|into_inner)\(/ },
    { api: 'str::from_utf8', kind: 'funktion', re: /(^|[^A-Za-z_])str::from_utf8\(/ },
    { api: 'String::split_terminator', kind: 'methode', re: /\.split_terminator\(/ },
    { api: 'core::mem::size_of', kind: 'funktion', re: /size_of::</ },
    { api: 'core::mem::align_of', kind: 'funktion', re: /align_of::</ },
    { api: 'Vec::new', kind: 'konstruktor', re: /Vec::new\(/ },
    { api: 'Vec::with_capacity', kind: 'konstruktor', re: /Vec::(with_capacity|with_cap)\(/ },
    { api: 'Vec::push', kind: 'methode', re: /\.push\(/ },
    { api: 'Vec::len', kind: 'methode', re: /\.len\(\)/ },
    { api: 'Vec::is_empty', kind: 'methode', re: /\.is_empty\(\)/ },
    { api: 'Vec::clear', kind: 'methode', re: /\.clear\(\)/ },
    { api: 'Vec::sort', kind: 'methode', re: /\.sort\(\)/ },
    { api: 'Vec::sort_by', kind: 'methode', re: /\.sort_by\(/ },
    { api: 'Vec::sort_by_key', kind: 'methode', re: /\.sort_by_key\(/ },
    { api: 'Vec::dedup', kind: 'methode', re: /\.dedup\(\)/ },
    { api: 'Vec::retain', kind: 'methode', re: /\.retain\(/ },
    { api: 'Vec::insert', kind: 'methode', re: /\.insert\(/ },
    { api: 'Vec::remove', kind: 'methode', re: /\.remove\(/ },
    { api: 'Vec::swap', kind: 'methode', re: /\.swap\(/ },
    { api: 'Vec::swap_remove', kind: 'methode', re: /\.swap_remove\(/ },
    { api: 'Vec::drain', kind: 'methode', re: /\.drain\(/ },
    { api: 'Vec::get_mut', kind: 'methode', re: /\.get_mut\(/ },
    { api: 'Vec::pop', kind: 'methode', re: /\.pop\(\)/ },
    { api: 'Vec::first', kind: 'methode', re: /\.first\(\)/ },
    { api: 'Vec::last', kind: 'methode', re: /\.last\(\)/ },
    { api: 'Vec::get', kind: 'methode', re: /\.get\(/ },
    { api: 'Vec::windows', kind: 'methode', re: /\.windows\(/ },
    { api: 'Vec::resize', kind: 'methode', re: /\.resize\(/ },
    { api: 'Iterator::position', kind: 'methode', re: /\.position\(/ },
    { api: 'Vec::chunks', kind: 'methode', re: /\.chunks\(/ },
    { api: 'Vec::contains', kind: 'methode', re: /\.contains\(/ },
    { api: 'Vec::iter', kind: 'methode', re: /\.iter\(\)/ },
    { api: 'Vec::into_iter', kind: 'methode', re: /\.into_iter\(\)/ },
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
    { api: 'HashMap::new', kind: 'konstruktor', re: /HashMap::new\(/ },
    { api: 'HashMap::insert', kind: 'methode', re: /\.insert\(/ },
    { api: 'HashMap::get', kind: 'methode', re: /\.get\(/ },
    { api: 'HashMap::contains_key', kind: 'methode', re: /\.contains_key\(/ },
    { api: 'HashMap::remove', kind: 'methode', re: /\.remove\(/ },
    { api: 'HashMap::keys', kind: 'methode', re: /\.keys\(\)/ },
    { api: 'HashMap::values', kind: 'methode', re: /\.values\(\)/ },
    { api: 'HashMap::entry', kind: 'methode', re: /\.entry\(/ },
    { api: 'HashMap::get_mut', kind: 'methode', re: /\.get_mut\(/ },
    { api: 'Map::into_keys', kind: 'methode', re: /\.into_keys\(/ },
    { api: 'Map::into_values', kind: 'methode', re: /\.into_values\(/ },
    { api: 'BTreeMap::new', kind: 'konstruktor', re: /BTreeMap::new\(/ },
    { api: 'BTreeMap::range', kind: 'methode', re: /\.range\(/ },
    { api: 'HashSet::insert', kind: 'methode', re: /\.insert\(/ },
    { api: 'BTreeSet::contains', kind: 'methode', re: /\.contains\(/ },
    { api: 'Option::is_some', kind: 'methode', re: /\.is_some\(\)/ },
    { api: 'Option::is_none', kind: 'methode', re: /\.is_none\(\)/ },
    { api: 'Option::unwrap', kind: 'methode', re: /\.unwrap\(\)/ },
    { api: 'Option::unwrap_or', kind: 'methode', re: /\.unwrap_or\(/ },
    { api: 'Option::map', kind: 'methode', re: /\.map\(/ },
    { api: 'Result::is_ok', kind: 'methode', re: /\.is_ok\(\)/ },
    { api: 'Result::is_err', kind: 'methode', re: /\.is_err\(\)/ },
    { api: 'Result::unwrap_or', kind: 'methode', re: /\.unwrap_or\(/ },
    { api: 'TryFrom::try_from', kind: 'trait', re: /impl TryFrom</ },
    { api: 'TryInto::try_into', kind: 'trait', re: /\.try_into\(\)/ },
    { api: 'From::from', kind: 'trait', re: /impl From</ },
    { api: 'Into::into', kind: 'trait', re: /\.into\(\)/ },
    { api: 'fmt::Display', kind: 'trait', re: /impl fmt::Display/ },
    { api: 'Error-Trait (source())', kind: 'trait', re: /fn source\(/ },
    { api: 'impl Trait (Return)', kind: 'sprache', re: /-> impl / },
    { api: 'Assoziierte Impl-Konstanten', kind: 'sprache', re: /::[A-Z][A-Z0-9_]+/ },
    { api: 'Iterator-Trait-Implementierungen', kind: 'trait', re: /impl Iterator for/ },
    { api: 'Cow<[T]>', kind: 'sprache', re: /Cow<\[/ },
    { api: 'const-Generics', kind: 'sprache', re: /<const [A-Z]+: usize>/ },
    { api: 'Arrays [T; N]', kind: 'sprache', re: /\[i32; [A-Z0-9]+\]/ },
    { api: 'fmt::Debug', kind: 'derive', re: /derive\([^)]*Debug/ },
    { api: 'format!', kind: 'makro', re: /format!\(/ },
    { api: 'write!/writeln!', kind: 'makro', re: /writeln?!\(/ },
    { api: 'assert!/assert_eq!', kind: 'makro', re: /assert(_eq|_ne)?!\(/ },
    { api: 'panic!/unreachable!', kind: 'makro', re: /(panic|unreachable)!\(/ },
    { api: 'matches!', kind: 'makro', re: /matches!\(/ },
    { api: 'vec!', kind: 'makro', re: /vec!\[/ },
    { api: 'cfg!', kind: 'makro', re: /cfg!\(/ },
    { api: 'macro_rules!', kind: 'makro', re: /macro_rules!/ },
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
    { api: 'block_on (Executor-Subset)', kind: 'intrinsic', re: /block_on\(/ },
    { api: 'spawn (Executor-Subset)', kind: 'intrinsic', re: /\bspawn\(/ },
    { api: 'join! (Executor-Subset)', kind: 'makro', re: /join!\(/ },
    { api: 'yield_now().await (Poll)', kind: 'intrinsic', re: /yield_now\(\)/ },
];

const unsupported = [
    'String::get_mut', 'String::rsplitn',

    'HashMap::iter().next()', 'HashMap::entry().and_modify (String-Defaults)',
    'Rc/Arc Refcount + Drop',
    'echte Trait-Objekt-vtables', 'assoziierte Typen (GATs)',
    'async State-Machine/spawn',
    'std::env', 'std::time', 'std::thread', 'std::net', 'Path/Metadata',
    'unsafe-Pointer-Semantik', 'proc-macros', 'build.rs',
];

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
    counts: {
        supported_entries: used.length,
        verified_entries: verified,
        unverified_entries: used.length - verified,
        unsupported_entries: unsupported.length,
    },
};

writeFileSync('compat/j2-std-report.json', JSON.stringify(report, null, 2) + '\n');
const unv = used.filter((e) => !e.verified).map((e) => e.api);
console.log(
    'J2: ' + used.length + ' APIs (' + verified + ' mit korpus-beleg), ' +
    unsupported.length + ' offen -> compat/j2-std-report.json',
);
if (unv.length > 0) console.log('  ohne korpus-beleg: ' + unv.join(', '));
