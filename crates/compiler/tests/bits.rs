#[test]
fn float_bits_intrinsics() {
    let src = r#"
#[no_mangle]
pub extern "C" fn bits64() -> i64 {
    f64_bits(1.5)
}

#[no_mangle]
pub extern "C" fn bits32() -> i32 {
    f32_bits(-2.25)
}

#[no_mangle]
pub extern "C" fn roundtrip() -> f64 {
    let x: f64 = 3.25;
    let b: i64 = f64_bits(x);
    if b == 4614500768194494464 {
        x
    } else {
        0.0
    }
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_bits");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bits.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(String(e.bits64())+','+e.bits32()+','+e.roundtrip());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "4609434218613702656,-1072693248,3.25",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
