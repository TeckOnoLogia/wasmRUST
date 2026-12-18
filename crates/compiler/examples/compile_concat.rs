use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Counting;

static PROFILE: AtomicBool = AtomicBool::new(false);
static IN_CAP: AtomicBool = AtomicBool::new(false);
static SAMPLE_CTR: AtomicUsize = AtomicUsize::new(0);
static SAMPLES: OnceLock<Mutex<HashMap<String, (usize, usize)>>> = OnceLock::new();
static TINY: AtomicBool = AtomicBool::new(false);
static TINY_CTR: AtomicUsize = AtomicUsize::new(0);
static BIGPRINT: AtomicBool = AtomicBool::new(false);
static PRINTING: AtomicBool = AtomicBool::new(false);
static BIGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
static BUCKET: AtomicBool = AtomicBool::new(false);
static BCOUNT: AtomicUsize = AtomicUsize::new(0);
static BBYTES: AtomicUsize = AtomicUsize::new(0);
static TSAMPLES: OnceLock<Mutex<HashMap<String, (usize, usize)>>> = OnceLock::new();

fn note_alloc(size: usize) {
    if size >= 1024 && size < 1280 {
        BCOUNT.fetch_add(1, Ordering::Relaxed);
        BBYTES.fetch_add(size, Ordering::Relaxed);
    }
    if PRINTING.load(Ordering::Relaxed) {
        return;
    }
    if BUCKET.load(Ordering::Relaxed) && size >= 1280 {
        return;
    }
    if !PROFILE.load(Ordering::Relaxed) || size < 1024 {
        return;
    }
    if BIGPRINT.load(Ordering::Relaxed) && size >= 1_000_000 && !PRINTING.swap(true, Ordering::Relaxed) {
        let btb = std::backtrace::Backtrace::force_capture();
        let txt = format!("size={} bt={btb:?}", size);
        if let Some(m) = BIGS.get() {
            if let Ok(mut g) = m.lock() {
                g.push(txt);
            }
        }
        PRINTING.store(false, Ordering::Relaxed);
        return;
    }
    let n = SAMPLE_CTR.fetch_add(1, Ordering::Relaxed);
    if n % 64 != 0 {
        return;
    }
    if IN_CAP.swap(true, Ordering::Relaxed) {
        return;
    }
    let bt = std::backtrace::Backtrace::force_capture();
    let text = format!("{bt:?}");
    let mut key: String = String::from("<unbekannt>");
    let mut search: &str = &text;
    loop {
        let p = match search.find("fn: \"") {
            Some(p) => p + 5,
            None => break,
        };
        search = &search[p..];
        let q = match search.find('"') {
            Some(q) => q,
            None => break,
        };
        let name = &search[..q];
        let machinery = name.contains("RawVec")
            || name.contains("Vec<")
            || name.contains("spec_extend")
            || name.contains("to_vec")
            || name.contains("Clone>::clone");
        if name.contains("compiler::") && !name.contains("compile_concat") && !machinery {
            key = name.to_string();
            break;
        }
        search = &search[q..];
    }
    if let Some(m) = SAMPLES.get() {
        if let Ok(mut g) = m.lock() {
            let e = g.entry(key).or_insert((0, 0));
            e.0 += 1;
            e.1 += size;
        }
    }
    IN_CAP.store(false, Ordering::Relaxed);
}

fn note_tiny(size: usize) {
    if PRINTING.load(Ordering::Relaxed) {
        return;
    }
    if !TINY.load(Ordering::Relaxed) || size >= 64 {
        return;
    }
    let n = TINY_CTR.fetch_add(1, Ordering::Relaxed);
    if n % 128 != 0 {
        return;
    }
    if IN_CAP.swap(true, Ordering::Relaxed) {
        return;
    }
    let bt = std::backtrace::Backtrace::force_capture();
    let text = format!("{bt:?}");
    let mut key: String = String::from("<unbekannt>");
    let mut search: &str = &text;
    loop {
        let p = match search.find("fn: \"") {
            Some(p) => p + 5,
            None => break,
        };
        search = &search[p..];
        let q = match search.find('"') {
            Some(q) => q,
            None => break,
        };
        let name = &search[..q];
        if name.contains("compiler::") && !name.contains("compile_concat") {
            key = name.to_string();
            break;
        }
        search = &search[q..];
    }
    if let Some(m) = TSAMPLES.get() {
        if let Ok(mut g) = m.lock() {
            let e = g.entry(key).or_insert((0, 0));
            e.0 += 1;
            e.1 += size;
        }
    }
    IN_CAP.store(false, Ordering::Relaxed);
}

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static BCNT: [AtomicUsize; 8] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];
static BSUM: [AtomicUsize; 8] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

static HCNT: [AtomicUsize; 40] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];
static HSUM: [AtomicUsize; 40] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

fn log_bucket(n: usize) -> usize {
    let mut v: usize = n;
    let mut b: usize = 0;
    while v > 1 && b < 39 {
        v /= 2;
        b += 1;
    }
    b
}

fn bucket(n: usize) -> usize {
    if n <= 32 {
        0
    } else if n <= 64 {
        1
    } else if n <= 128 {
        2
    } else if n <= 256 {
        3
    } else if n <= 512 {
        4
    } else if n <= 1024 {
        5
    } else if n <= 4096 {
        6
    } else {
        7
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(l.size(), Ordering::Relaxed);
        let live = LIVE.fetch_add(l.size(), Ordering::Relaxed) + l.size();
        PEAK.fetch_max(live, Ordering::Relaxed);
        note_alloc(l.size());
        note_tiny(l.size());
        let b = bucket(l.size());
        BCNT[b].fetch_add(1, Ordering::Relaxed);
        BSUM[b].fetch_add(l.size(), Ordering::Relaxed);
        let lb = log_bucket(l.size());
        HCNT[lb].fetch_add(1, Ordering::Relaxed);
        HSUM[lb].fetch_add(l.size(), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(new, Ordering::Relaxed);
        let live = LIVE.fetch_sub(l.size(), Ordering::Relaxed) + new;
        let live2 = LIVE.fetch_add(new, Ordering::Relaxed) + new;
        PEAK.fetch_max(live.max(live2), Ordering::Relaxed);
        note_alloc(new);
        note_tiny(new);
        let b = bucket(new);
        BCNT[b].fetch_add(1, Ordering::Relaxed);
        BSUM[b].fetch_add(new, Ordering::Relaxed);
        let lb = log_bucket(new);
        HCNT[lb].fetch_add(1, Ordering::Relaxed);
        HSUM[lb].fetch_add(new, Ordering::Relaxed);
        unsafe { System.realloc(p, l, new) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn dump_stats() {
    if let Some(m) = BIGS.get() {
        if let Ok(g) = m.lock() {
            for e in g.iter() {
                println!("BIG {e}");
            }
        }
    }
    println!(
        "bucket1024_1280: count={} bytes={}",
        BCOUNT.load(Ordering::Relaxed),
        BBYTES.load(Ordering::Relaxed)
    );
    println!(
        "allocs={} alloc-bytes={} peak-live={}",
        ALLOCS.load(Ordering::Relaxed),
        BYTES.load(Ordering::Relaxed),
        PEAK.load(Ordering::Relaxed)
    );
    let mut bi: usize = 0;
    while bi < 8 {
        println!(
            "bucket{bi}: count={} bytes={}",
            BCNT[bi].load(Ordering::Relaxed),
            BSUM[bi].load(Ordering::Relaxed)
        );
        bi += 1;
    }
    let mut li: usize = 0;
    while li < 40 {
        let cnt = HCNT[li].load(Ordering::Relaxed);
        if cnt > 0 {
            println!(
                "log{li} (bis {} B): count={} bytes={}",
                1usize << (li + 1),
                cnt,
                HSUM[li].load(Ordering::Relaxed)
            );
        }
        li += 1;
    }
}

fn main() {
    let parts: [&str; 9] = [
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let argv: Vec<String> = std::env::args().collect();
    let src_path = argv.iter().position(|a| a == "--src").map(|i| argv[i + 1].clone());
    let out_path = argv.iter().position(|a| a == "--out").map(|i| argv[i + 1].clone());
    let stage = argv
        .iter()
        .position(|a| a == "--stage")
        .map(|i| argv[i + 1].clone())
        .unwrap_or_default();
    let node_stats: bool = argv.iter().any(|a| a == "--node-stats");
    let mut src = String::new();
    if let Some(path) = &src_path {
        src = std::fs::read_to_string(path).expect("quelle lesen");
    } else {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for p in parts {
            src.push_str(&std::fs::read_to_string(root.join(p)).expect("quelle lesen"));
            src.push('\n');
        }
    }
    if argv.iter().any(|a| a == "--profile-allocs") {
        let _ = SAMPLES.set(Mutex::new(HashMap::new()));
        PROFILE.store(true, Ordering::Relaxed);
    }
    if argv.iter().any(|a| a == "--profile-bucket") {
        BUCKET.store(true, Ordering::Relaxed);
        let _ = SAMPLES.set(Mutex::new(HashMap::new()));
        PROFILE.store(true, Ordering::Relaxed);
    }
    if argv.iter().any(|a| a == "--profile-big") {
        BIGPRINT.store(true, Ordering::Relaxed);
        let _ = BIGS.set(Mutex::new(Vec::new()));
        let _ = SAMPLES.set(Mutex::new(HashMap::new()));
        PROFILE.store(true, Ordering::Relaxed);
    }
    if argv.iter().any(|a| a == "--profile-tiny") {
        let _ = TSAMPLES.set(Mutex::new(HashMap::new()));
        TINY.store(true, Ordering::Relaxed);
    }
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || {
            if stage == "compile" {
                let tc0 = Instant::now();
                match compiler::compile(&src) {
                    Ok(b) => {
                        println!("compile={:?} bytes={}", tc0.elapsed(), b.len());
                        if let Some(op) = &out_path {
                            std::fs::write(op, &b).expect("wasm schreiben");
                        }
                    }
                    Err(e) => {
                        println!("compile-err {}", e.msg);
                    }
                }
                dump_stats();
                return;
            }
            let t0 = Instant::now();
            let pr = if stage == "parse" {
                compiler::parser::parse(&src)
            } else {
                compiler::prepare(&src)
            };
            let prog = match pr {
                Ok(p) => p,
                Err(e) => {
                    println!("parse-err {}:{} {}", e.line, e.col, e.msg);
                    return;
                }
            };
            let t1 = Instant::now();
            if stage == "parse" {
                println!("parse={:?}", t1 - t0);
                dump_stats();
                return;
            }
            let checked = match compiler::typecheck::check(prog) {
                Ok(p) => p,
                Err(e) => {
                    println!("check-err {}", e.msg);
                    return;
                }
            };
            if std::env::args().any(|a| a == "--frames") {
                let mut rows: Vec<(usize, String)> = Vec::new();
                for f in checked.funcs.iter() {
                    rows.push((f.params.len() + f.locals.len(), f.name.clone()));
                }
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                let all = std::env::args().any(|a| a == "--all-frames");
                for (n, name) in rows.iter().take(if all { rows.len() } else { 15 }) {
                    println!("frame {n:>6} {name}");
                }
            }
            let t2 = Instant::now();
            if node_stats {
                let mut ne: usize = 0;
                let mut ns: usize = 0;
                for f in checked.funcs.iter() {
                    let ir = compiler::ir::lower_fn(&f.name, &f.body);
                    ne += ir.exprs.len();
                    ns += ir.stmts.len();
                }
                let te: usize = ne * std::mem::size_of::<compiler::typecheck::TExpr>();
                let ts: usize = ns * std::mem::size_of::<compiler::typecheck::TStmt>();
                let ie: usize = ne * std::mem::size_of::<compiler::ir::IrExpr>();
                let is_: usize = ns * std::mem::size_of::<compiler::ir::IrStmt>();
                let mut texpr_slots: usize = 0;
                let mut tstmt_slots: usize = 0;
                for en in checked.enums.iter() {
                    if en.name == "TExpr" {
                        texpr_slots = en.slots.len();
                    }
                    if en.name == "TStmt" {
                        tstmt_slots = en.slots.len();
                    }
                }
                println!(
                    "guest-slots: texpr={} tstmt={}",
                    texpr_slots,
                    tstmt_slots
                );
                let names_chk: [&str; 8] = [
                    "StructInfo",
                    "EnumInfo",
                    "TFn",
                    "FuncDecl",
                    "Param",
                    "MutSlot",
                    "Stmt",
                    "Expr",
                ];
                for nm in names_chk.iter() {
                    for sd in checked.structs.iter() {
                        if sd.name == *nm {
                            println!("guest-struct-slots {}={}", nm, sd.slots.len());
                        }
                    }
                }
                for sd in checked.structs.iter() {
                    if sd.slots.len() > 60 {
                        println!("guest-struct-big {}={}", sd.name, sd.slots.len());
                    }
                }
                for en in checked.enums.iter() {
                    if en.slots.len() > 60 {
                        println!("guest-enum-big {}={}", en.name, en.slots.len());
                    }
                }
                for en in checked.enums.iter() {
                    if en.name == "TExpr" {
                        let mut vi: usize = 0;
                        while vi < en.variant_name_flat.len() {
                            let p0: u32 = en.variant_ptys_off[vi];
                            let p1: u32 = en.variant_ptys_off[vi + 1];
                            println!(
                                "texpr-variant {} pbase={} width={}",
                                en.variant_name_flat[vi],
                                en.pbase[vi],
                                p1 - p0
                            );
                            vi += 1;
                        }
                    }
                }
                println!(
                    "nodes: exprs={} stmts={} size_texpr={} size_tstmt={} texpr_bytes={} tstmt_bytes={} irexpr_bytes={} irstmt_bytes={}",
                    ne,
                    ns,
                    std::mem::size_of::<compiler::typecheck::TExpr>(),
                    std::mem::size_of::<compiler::typecheck::TStmt>(),
                    te,
                    ts,
                    ie,
                    is_
                );
            }
            if stage == "check" {
                println!("parse={:?} check={:?}", t1 - t0, t2 - t1);
                dump_stats();
                return;
            }
            let wasm = match compiler::irmit::emit_streamed(&checked) {
                Ok(w) => w,
                Err(e) => {
                    println!("emit-err {}", e.msg);
                    return;
                }
            };
            let t3 = Instant::now();
            println!(
                "parse={:?} check={:?} emit={:?} bytes={}",
                t1 - t0,
                t2 - t1,
                t3 - t2,
                wasm.len()
            );
            dump_stats();
            if let Some(path) = &out_path {
                std::fs::write(path, &wasm).expect("out schreiben");
            }
        })
        .expect("thread");
    handle.join().expect("join");
    if let Some(m) = SAMPLES.get() {
        PROFILE.store(false, Ordering::Relaxed);
        let g = m.lock().expect("samples");
        let mut rows: Vec<(&String, &(usize, usize))> = g.iter().collect();
        rows.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
        println!("== top alloc-stacks ==");
        for (site, (count, bytes)) in rows.iter().take(20) {
            println!("bytes={bytes} count={count} {site}");
        }
    }
    if let Some(m) = TSAMPLES.get() {
        TINY.store(false, Ordering::Relaxed);
        let g = m.lock().expect("tiny samples");
        let mut rows: Vec<(&String, &(usize, usize))> = g.iter().collect();
        rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
        println!("== top tiny-alloc-sites (count) ==");
        for (site, (count, bytes)) in rows.iter().take(20) {
            println!("count={count} bytes={bytes} {site}");
        }
    }
}
