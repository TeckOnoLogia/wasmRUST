use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;

fn zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, data) in files {
        map.insert((*name).to_string(), data.to_vec());
    }
    let mut buf = Vec::new();
    zipio::write_zip_store(&map, Cursor::new(&mut buf)).expect("zip schreiben");
    buf
}

fn t3_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("t3")
}

fn expect_run(src: &str) -> i32 {
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("// expect-run:") {
            return rest.trim().parse().expect("expect-run zahl");
        }
    }
    panic!("// expect-run: N fehlt");
}

#[test]
fn t3_native_korpus() {
    let clang = Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        println!("clang fehlt (skip)");
        return;
    }
    let dir = t3_dir();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("examples/t3 fehlt")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            p.extension().map(|e| e == "rs").unwrap_or(false)
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("native_"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "keine nativen T3-Programme gefunden");
    let out_root = std::env::temp_dir().join(format!("wasmrustwasm_t3nat_{}", std::process::id()));
    fs::create_dir_all(&out_root).expect("tmp");
    let mut fails = 0;
    for f in files.iter() {
        let name = f
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("name")
            .to_string();
        let src = fs::read_to_string(f).expect("quelle lesen");
        let want = expect_run(&src);
        let cargo = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
        );
        let input = zip_bytes(&[
            ("Cargo.toml", cargo.as_bytes()),
            ("src/lib.rs", src.as_bytes()),
        ]);
        let zdir = out_root.join(&name);
        fs::create_dir_all(&zdir).expect("zdir");
        let zip = zdir.join("projekt.zip");
        fs::write(&zip, input).expect("zip");
        let outdir = zdir.join("out");
        let out = Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
            .arg("build-native")
            .arg(&zip)
            .arg("-o")
            .arg(&outdir)
            .arg("--binary")
            .arg("run")
            .arg("--run")
            .arg("0")
            .output()
            .expect("cli");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let mut got: i32 = -1;
        if let Some(pos) = stdout.rfind("wert=") {
            let rest: &str = &stdout[pos + 5..];
            let rb = rest.as_bytes();
            let mut end: usize = 0;
            while end < rb.len() && (rb[end] == b'-' || (rb[end] >= b'0' && rb[end] <= b'9')) {
                end += 1;
            }
            got = rest[..end].parse().unwrap_or(-1);
        }
        if out.status.success() && got == want {
            println!("{name}: PASS");
        } else {
            println!("{name}: FAIL (got {got} want {want})");
            eprintln!("{stderr}");
            fails += 1;
        }
    }
    assert_eq!(fails, 0, "native T3-Korpus: {fails} fehlgeschlagen");
}
