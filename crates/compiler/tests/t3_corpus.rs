use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn t3_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("t3")
}

struct T3Case {
    src: String,
    expect: i32,
    mounts: Vec<(String, String)>,
    outs: Vec<(String, String)>,
}

fn parse_case(name: String, src: String) -> T3Case {
    let mut expect: i32 = -1;
    let mut mounts: Vec<(String, String)> = Vec::new();
    let mut outs: Vec<(String, String)> = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("// expect-run:") {
            expect = rest.trim().parse().expect("expect-run zahl");
        } else if let Some(rest) = t.strip_prefix("// mount:") {
            let body: &str = rest.trim();
            if let Some(eq) = body.find('=') {
                mounts.push((body[..eq].to_string(), body[eq + 1..].to_string()));
            }
        } else if let Some(rest) = t.strip_prefix("// out:") {
            let body: &str = rest.trim();
            if let Some(eq) = body.find('=') {
                outs.push((body[..eq].to_string(), body[eq + 1..].to_string()));
            }
        }
    }
    assert!(expect >= 0, "{name}: // expect-run: N fehlt");
    T3Case {
        src,
        expect,
        mounts,
        outs,
    }
}

fn write_nested(base: &Path, rel: &str, data: &[u8]) {
    let p = base.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("mount-verzeichnis");
    }
    fs::write(&p, data).expect("mount-datei");
}

#[test]
fn t3_korpus_vfs() {
    let dir = t3_dir();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("examples/t3 fehlt")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "keine T3-Programme gefunden");
    let out = std::env::temp_dir().join(format!("wasmrustwasm_t3_{}", std::process::id()));
    fs::create_dir_all(&out).expect("tmp");
    let driver = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("wasm_vfs.mjs");
    let mut fails = 0;
    for f in files.iter() {
        let name = f
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("name")
            .to_string();
        let src = fs::read_to_string(f).expect("quelle lesen");
        let case = parse_case(name.clone(), src);
        let cdir = out.join(&name);
        let mnt = cdir.join("mnt");
        let outd = cdir.join("out");
        fs::create_dir_all(&mnt).expect("mount");
        fs::create_dir_all(&outd).expect("out");
        for (rel, text) in case.mounts.iter() {
            write_nested(&mnt, rel, text.as_bytes());
        }
        let wasm = compiler::compile(&case.src).expect("compilen");
        let wp = cdir.join("mod.wasm");
        fs::write(&wp, &wasm).expect("wasm schreiben");
        let o = Command::new("node")
            .arg(driver.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .arg("--mount")
            .arg(mnt.to_str().unwrap())
            .arg("--out")
            .arg(outd.to_str().unwrap())
            .arg("--arg")
            .arg("0")
            .arg("--quiet")
            .output()
            .expect("node");
        let stdout = String::from_utf8_lossy(&o.stdout);
        let mut got: i32 = -1;
        for line in stdout.lines() {
            if let Some(rest) = line.trim().strip_prefix("RESULT ") {
                got = rest.trim().parse().unwrap_or(-1);
            }
        }
        let mut ok: bool = got == case.expect;
        let mut detail: String = format!("got {got} want {}", case.expect);
        for (rel, text) in case.outs.iter() {
            let p = outd.join(rel);
            let mut v: String = String::new();
            if p.exists() {
                v = fs::read_to_string(&p).unwrap_or_default();
            }
            if v != *text {
                ok = false;
                detail = format!("{detail}; out {rel}='{v}' want '{text}'");
            }
        }
        if ok {
            println!("{name}: PASS");
        } else {
            println!("{name}: FAIL ({detail})");
            eprintln!("{}", String::from_utf8_lossy(&o.stderr));
            fails += 1;
        }
    }
    assert_eq!(fails, 0, "T3-Korpus: {fails} fehlgeschlagen");
}
