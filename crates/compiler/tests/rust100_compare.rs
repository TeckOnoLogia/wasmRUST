use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("rust100")
}

fn apps_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("apps")
}

fn inc_walk(
    dir: &Path,
    base: &Path,
    names: &mut Vec<String>,
    datas: &mut Vec<u8>,
    offs: &mut Vec<u32>,
    lens: &mut Vec<u32>,
    budget: &mut usize,
) {
    if names.len() >= 400 || *budget >= 8 * 1024 * 1024 {
        return;
    }
    let rd = match fs::read_dir(dir) {
        Ok(v) => v,
        Err(_) => return,
    };
    for ent in rd.flatten() {
        let pth = ent.path();
        if pth.is_dir() {
            inc_walk(&pth, base, names, datas, offs, lens, budget);
            continue;
        }
        let rel = match pth.strip_prefix(base) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let rtxt = match rel.to_str() {
            Some(t) => t.to_string(),
            None => continue,
        };
        let bytes = match fs::read(&pth) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if bytes.len() > 4 * 1024 * 1024 {
            continue;
        }
        *budget += bytes.len();
        names.push(rtxt);
        offs.push(datas.len() as u32);
        lens.push(bytes.len() as u32);
        for b in bytes.iter() {
            datas.push(*b);
        }
        if names.len() >= 400 || *budget >= 8 * 1024 * 1024 {
            return;
        }
    }
}

fn includes_for(dir: &Path) -> compiler::IncFiles {
    let mut names: Vec<String> = Vec::new();
    let mut datas: Vec<u8> = Vec::new();
    let mut offs: Vec<u32> = Vec::new();
    let mut lens: Vec<u32> = Vec::new();
    let mut budget: usize = 0;
    inc_walk(dir, dir, &mut names, &mut datas, &mut offs, &mut lens, &mut budget);
    compiler::IncFiles {
        names,
        datas,
        offs,
        lens,
    }
}

fn rustc_toolchain() -> Vec<String> {
    let probe = Command::new("rustc").arg("+1.100.0").arg("--version").output();
    match probe {
        Ok(o) if o.status.success() => {
            let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
            println!("vergleich: {v}");
            vec![String::from("+1.100.0")]
        }
        _ => {
            let o = Command::new("rustc")
                .arg("--version")
                .output()
                .expect("rustc fehlt");
            let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
            println!("hinweis: rustc 1.100.0 nicht installiert, nutze '{v}'");
            Vec::new()
        }
    }
}

const ASYNC_PRELUDE: &str = r#"#![allow(dead_code, unused_imports)]
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut fut = std::pin::pin!(f);
    loop {
        match fut.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(v) => return v,
            std::task::Poll::Pending => {}
        }
    }
}

fn spawn<F: std::future::Future>(f: F) -> F {
    f
}

async fn yield_now() {}

macro_rules! join {
    ($a:expr, $b:expr) => {
        (block_on($a), block_on($b))
    };
}
"#;

fn node_script() -> String {
    String::from(
        "const fs=require('fs');\n\
         const names=process.argv.slice(2);\n\
         const inputs=[-5,-1,0,1,2,3,5,7,10,42];\n\
         (async()=>{\n\
           let bad=0;\n\
           for (const n of names) {\n\
             let A,B;\n\
             try { A=(await WebAssembly.instantiate(fs.readFileSync(n+'_ours.wasm'),{})).instance.exports; }\n\
             catch(e){ console.log(n+': FAIL (ours '+e.message+')'); bad++; continue; }\n\
             try { B=(await WebAssembly.instantiate(fs.readFileSync(n+'_ref.wasm'),{})).instance.exports; }\n\
             catch(e){ console.log(n+': FAIL (ref '+e.message+')'); bad++; continue; }\n\
             let ok=true; const rows=[];\n\
             for (const x of inputs) {\n\
               let a,b,ea=null,eb=null;\n\
               try { a=A.run(x); } catch(e){ ea=e.message; }\n\
               try { b=B.run(x); } catch(e){ eb=e.message; }\n\
               if (ea && eb) continue;\n\
               if (!ea && !eb && Object.is(a,b)) continue;\n\
               ok=false; rows.push(x+': ours='+(ea?'ERR':a)+' ref='+(eb?'ERR':b));\n\
             }\n\
             console.log(n+': '+(ok?'PASS':'FAIL'));\n\
             if(!ok){ bad++; for(const r of rows.slice(0,6)) console.log('   '+r); }\n\
           }\n\
           process.exit(bad?1:0);\n\
         })();",
    )
}

#[test]
#[ignore]
fn rust100_examples_vs_rustc() {
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(rust100_examples_vs_rustc_inner)
        .expect("rust100 thread");
    handle.join().expect("rust100 join");
}

fn rust100_examples_vs_rustc_inner() {
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in [examples_dir(), apps_dir()] {
        let mut part: Vec<PathBuf> = fs::read_dir(&dir)
            .expect("beispiel-verzeichnis fehlt")
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
            .collect();
        files.append(&mut part);
    }
    files.sort();
    assert!(!files.is_empty(), "keine Rust-1.100-Beispiele gefunden");
    let extra = rustc_toolchain();
    let out_dir = std::env::temp_dir().join("wasmrustwasm_rust100");
    fs::create_dir_all(&out_dir).expect("tmp");
    let mut names: Vec<String> = Vec::new();
    for f in files.iter() {
        let name = f
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("name")
            .to_string();
        let src = fs::read_to_string(f).expect("quelle lesen");
        let mut our_src: String = src.clone();
        if src.contains("include_str!")
            || src.contains("include_bytes!")
            || src.contains("include!(")
        {
            let dir = f.parent().unwrap_or_else(|| Path::new("."));
            let incs = includes_for(dir);
            our_src = compiler::expand_includes(&our_src, "", &incs, &name)
                .expect("include-expansion");
        }
        let ours = compiler::compile(&our_src).expect("unser compile");
        let ours_p = out_dir.join(format!("{name}_ours.wasm"));
        fs::write(&ours_p, &ours).expect("ours schreiben");
        let ref_p = out_dir.join(format!("{name}_ref.wasm"));
        let mut ref_arg: PathBuf = f.clone();
        if src.contains("block_on(") || src.contains("join!(") || src.contains("spawn(") {
            let patched = out_dir.join(format!("{name}_ref.rs"));
            fs::write(&patched, format!("{ASYNC_PRELUDE}{src}")).expect("ref quelle");
            ref_arg = patched;
        }
        let mut cmd = Command::new("rustc");
        for a in extra.iter() {
            cmd.arg(a);
        }
        cmd.arg("--target")
            .arg("wasm32-unknown-unknown")
            .arg("--crate-type")
            .arg("cdylib")
            .arg("--edition")
            .arg("2021")
            .arg("-C")
            .arg("panic=abort")
            .arg("-C")
            .arg("opt-level=s")
            .arg("-o")
            .arg(&ref_p)
            .arg(&ref_arg);
        let out = cmd.output().expect("rustc");
        assert!(
            out.status.success(),
            "rustc fehlgeschlagen für {name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        names.push(name);
    }
    let js = out_dir.join("compare.cjs");
    fs::write(&js, node_script()).expect("js");
    let mut node = Command::new("node");
    node.arg(js.to_str().unwrap());
    for n in names.iter() {
        node.arg(format!("{}/{n}", out_dir.to_str().unwrap()));
    }
    let out = node.current_dir(&out_dir).output().expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "vergleich fehlgeschlagen: {stdout}\n{stderr}");
    println!("{stdout}");
}
