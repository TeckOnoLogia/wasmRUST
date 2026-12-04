use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::json_str;

const DEFAULT_TIMEOUT_MS: u64 = 10_000;

struct TestFile {
    label: String,
    src: String,
}

struct ResultRow {
    file: String,
    name: String,
    ok: bool,
    value: Option<i64>,
    message: String,
}

fn read_file(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{} lesen: {e}", path.display()))
}

fn discover_dir(input: &str, only: Option<&str>) -> Result<Vec<TestFile>, String> {
    if let Some(sel) = only {
        let p = Path::new(sel);
        let path = if p.is_absolute() || p.exists() {
            p.to_path_buf()
        } else {
            let direct = Path::new(input).join(sel);
            let in_tests = Path::new(input).join("tests").join(sel);
            if direct.exists() {
                direct
            } else {
                in_tests
            }
        };
        let src = read_file(&path)?;
        return Ok(vec![TestFile {
            label: sel.to_string(),
            src,
        }]);
    }
    let dir = Path::new(input).join("tests");
    let rd = match std::fs::read_dir(&dir) {
        Ok(v) => v,
        Err(_) => return Ok(Vec::new()),
    };
    let mut paths: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().map(|e| e == "rs").unwrap_or(false))
        .collect();
    paths.sort();
    let mut out: Vec<TestFile> = Vec::new();
    for p in paths {
        let label = p
            .strip_prefix(input)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        out.push(TestFile {
            label,
            src: read_file(&p)?,
        });
    }
    Ok(out)
}

fn discover_zip(input: &str, only: Option<&str>) -> Result<Vec<TestFile>, String> {
    let project = crate::read_input_project(input)?;
    if let Some(sel) = only {
        let key = if project.contains_key(sel) {
            sel.to_string()
        } else {
            format!("tests/{sel}")
        };
        match project.get(&key) {
            Some(b) => Ok(vec![TestFile {
                label: key,
                src: String::from_utf8_lossy(b).to_string(),
            }]),
            None => Err(format!("{key}: testdatei nicht im zip")),
        }
    } else {
        let mut out: Vec<TestFile> = Vec::new();
        for (name, bytes) in project.iter() {
            if name.starts_with("tests/") && name.ends_with(".rs") {
                out.push(TestFile {
                    label: name.clone(),
                    src: String::from_utf8_lossy(bytes).to_string(),
                });
            }
        }
        out.sort_by(|a, b| a.label.cmp(&b.label));
        Ok(out)
    }
}

fn discover(input: &str, only: Option<&str>) -> Result<Vec<TestFile>, String> {
    let p = Path::new(input);
    if p.is_dir() {
        discover_dir(input, only)
    } else if input.ends_with(".rs") {
        Ok(vec![TestFile {
            label: input.to_string(),
            src: read_file(p)?,
        }])
    } else {
        discover_zip(input, only)
    }
}

fn temp_dir() -> Result<PathBuf, String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_test_{}_{}",
        std::process::id(),
        nanos
    ));
    std::fs::create_dir_all(&dir).map_err(|e| format!("temp anlegen: {e}"))?;
    Ok(dir)
}

fn wait_child(mut child: std::process::Child, timeout_ms: u64) -> Result<std::process::Output, String> {
    let start = Instant::now();
    let limit = Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => {
                return child.wait_with_output().map_err(|e| format!("node: {e}"));
            }
            Ok(None) => {
                if start.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("timeout nach {timeout_ms} ms"));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(format!("node warten: {e}")),
        }
    }
}

const NODE_TEST: &str = r#"
const fs = require('fs');
(async () => {
  const bytes = fs.readFileSync(process.argv[1]);
  const names = JSON.parse(process.argv[2] || '[]');
  const inst = await WebAssembly.instantiate(bytes, { env: new Proxy({}, { get: () => () => 0 }) });
  const out = [];
  for (const name of names) {
    const f = inst.instance.exports[name];
    if (typeof f !== 'function') {
      out.push({ name: name, ok: false, message: 'export fehlt' });
      continue;
    }
    try {
      const v = f();
      out.push({ name: name, ok: true, value: typeof v === 'bigint' ? v.toString() : v });
    } catch (e) {
      out.push({ name: name, ok: false, message: String(e && e.message || e) });
    }
  }
  console.log(JSON.stringify(out));
})().catch((e) => {
  console.log(JSON.stringify([{ name: '(instantiate)', ok: false, message: String(e && e.message || e) }]));
  process.exit(1);
});
"#;

fn run_file(
    file: &TestFile,
    names: &[String],
    timeout_ms: u64,
) -> Result<Vec<ResultRow>, String> {
    let wasm = compiler::compile(&file.src).map_err(|e| {
        let mut msg = format!("{} (zeile {}, spalte {})", e.msg, e.line, e.col);
        if file.src.contains("#[test]") {
            msg.push_str(" -- #[test] wird nicht unterstützt; nutze pub extern \"C\" fn test_*() -> i32");
        }
        msg
    })?;
    let info = compiler::wasmmeta::exports(&wasm).map_err(|e| format!("wasm-exporte: {e}"))?;
    let mut rows: Vec<ResultRow> = Vec::new();
    let mut runnable: Vec<String> = Vec::new();
    for name in names.iter() {
        match info.sigs.iter().find(|s| &s.name == name) {
            Some(sig) if !sig.params.is_empty() => rows.push(ResultRow {
                file: file.label.clone(),
                name: name.clone(),
                ok: false,
                value: None,
                message: format!("test_* darf keine parameter haben ({} gefunden)", sig.params.len()),
            }),
            _ => runnable.push(name.clone()),
        }
    }
    if runnable.is_empty() {
        return Ok(rows);
    }
    let dir = temp_dir()?;
    let wp = dir.join("test.wasm");
    std::fs::write(&wp, &wasm).map_err(|e| format!("wasm schreiben: {e}"))?;
    let names_json = format!(
        "[{}]",
        runnable
            .iter()
            .map(|n| json_str(n))
            .collect::<Vec<String>>()
            .join(",")
    );
    let child = Command::new("node")
        .arg("-e")
        .arg(NODE_TEST)
        .arg(wp.to_string_lossy().to_string())
        .arg(names_json)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("node starten: {e}"))?;
    let out = wait_child(child, timeout_ms)?;
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() && stdout.is_empty() {
        return Err(format!(
            "node fehlgeschlagen ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let value: serde_json::Value = serde_json::from_str(if stdout.is_empty() {
        "[]"
    } else {
        &stdout
    })
    .map_err(|e| format!("node-ausgabe: {e} (stdout: {stdout})"))?;
    let arr = value
        .as_array()
        .ok_or_else(|| String::from("node-ausgabe: array erwartet"))?;
    for it in arr.iter() {
        let name = it
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("(unbekannt)")
            .to_string();
        let ok = it.get("ok").and_then(|b| b.as_bool()).unwrap_or(false);
        let val = it.get("value").and_then(|v| {
            if let Some(n) = v.as_i64() {
                Some(n)
            } else {
                v.as_str().and_then(|s| s.parse::<i64>().ok())
            }
        });
        let message = it
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        rows.push(ResultRow {
            file: file.label.clone(),
            name,
            ok: ok && val.unwrap_or(1) == 0,
            value: val,
            message,
        });
    }
    Ok(rows)
}

fn json_rows(rows: &[ResultRow]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for r in rows.iter() {
        let value = match r.value {
            Some(v) => v.to_string(),
            None => String::from("null"),
        };
        parts.push(format!(
            "{{\"file\":{},\"name\":{},\"status\":{},\"value\":{},\"message\":{}}}",
            json_str(&r.file),
            json_str(&r.name),
            json_str(if r.ok { "pass" } else { "fail" }),
            value,
            json_str(&r.message)
        ));
    }
    format!("[{}]", parts.join(","))
}

fn error_json(code: &str, msg: &str) -> String {
    format!(
        "{{\"ok\":false,\"code\":{},\"message\":{},\"data\":{{\"passed\":0,\"failed\":0,\"tests\":[]}}}}",
        json_str(code),
        json_str(msg)
    )
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut only: Option<String> = None;
    let mut filter: Option<String> = None;
    let mut json = false;
    let mut timeout_ms = DEFAULT_TIMEOUT_MS;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--test" => {
                only = Some(args.get(i + 1).ok_or("--test braucht eine datei")?.to_string());
                i += 2;
            }
            "--filter" => {
                filter = Some(args.get(i + 1).ok_or("--filter braucht wert")?.to_string());
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--timeout-ms" => {
                let v = args.get(i + 1).ok_or("--timeout-ms braucht wert")?;
                timeout_ms = v
                    .parse::<u64>()
                    .map_err(|_| format!("--timeout-ms: zahl erwartet ({v})"))?;
                i += 2;
            }
            "-h" | "--help" => {
                println!(
                    "gebrauch: wasmrustwasm test [dir|zip|datei.rs] [--test <datei>] [--filter <substr>] [--json] [--timeout-ms <n>]"
                );
                return Ok(());
            }
            a if a.starts_with('-') => return Err(format!("unbekannte option: {a}")),
            a if input.is_none() => {
                input = Some(a.to_string());
                i += 1;
            }
            _ => return Err(crate::usage()),
        }
    }
    let input = input.unwrap_or_else(|| String::from("."));
    let files = match discover(&input, only.as_deref()) {
        Ok(v) => v,
        Err(m) => {
            if json {
                println!("{}", error_json("E_TEST_DISCOVER", &m));
                return Err(String::new());
            }
            return Err(m);
        }
    };
    if files.is_empty() {
        let msg = format!("{input}: keine tests/*.rs gefunden");
        if json {
            println!("{}", error_json("E_TEST_EMPTY", &msg));
            return Err(String::new());
        }
        return Err(msg);
    }

    let mut rows: Vec<ResultRow> = Vec::new();
    for file in files.iter() {
        let wasm = match compiler::compile(&file.src) {
            Ok(w) => w,
            Err(e) => {
                let mut msg = format!("{} (zeile {}, spalte {})", e.msg, e.line, e.col);
                if file.src.contains("#[test]") {
                    msg.push_str(" -- #[test] wird nicht unterstützt; nutze pub extern \"C\" fn test_*() -> i32");
                }
                rows.push(ResultRow {
                    file: file.label.clone(),
                    name: String::from("(compile)"),
                    ok: false,
                    value: None,
                    message: msg,
                });
                continue;
            }
        };
        let info = match compiler::wasmmeta::exports(&wasm) {
            Ok(i) => i,
            Err(e) => {
                rows.push(ResultRow {
                    file: file.label.clone(),
                    name: String::from("(exports)"),
                    ok: false,
                    value: None,
                    message: format!("wasm-exporte: {e}"),
                });
                continue;
            }
        };
        let mut names: Vec<String> = info
            .func_names()
            .iter()
            .filter(|n| n.starts_with("test_"))
            .cloned()
            .collect();
        names.sort();
        if let Some(f) = filter.as_ref() {
            names.retain(|n| n.contains(f));
        }
        if names.is_empty() {
            if filter.is_none() {
                rows.push(ResultRow {
                    file: file.label.clone(),
                    name: String::from("(keine test_* exporte)"),
                    ok: false,
                    value: None,
                    message: String::from(
                        "nutze pub extern \"C\" fn test_*() -> i32 (0 = PASS)",
                    ),
                });
            }
            continue;
        }
        match run_file(file, &names, timeout_ms) {
            Ok(mut rs) => rows.append(&mut rs),
            Err(e) => rows.push(ResultRow {
                file: file.label.clone(),
                name: String::from("(run)"),
                ok: false,
                value: None,
                message: e,
            }),
        }
    }

    let passed = rows.iter().filter(|r| r.ok).count();
    let failed = rows.len().saturating_sub(passed);
    if json {
        println!(
            "{{\"ok\":{},\"code\":{},\"message\":{},\"data\":{{\"passed\":{},\"failed\":{},\"tests\":{}}}}}",
            failed == 0,
            json_str(if failed == 0 { "OK" } else { "E_TEST_FAILED" }),
            json_str(if failed == 0 {
                "alle tests bestanden"
            } else {
                "tests fehlgeschlagen"
            }),
            passed,
            failed,
            json_rows(&rows)
        );
    } else {
        for r in rows.iter() {
            if r.ok {
                println!("test {}::{} ... ok", r.file, r.name);
            } else if r.value.is_some() {
                println!(
                    "test {}::{} ... FAIL ({}) {}",
                    r.file,
                    r.name,
                    r.value.unwrap_or(-1),
                    r.message
                );
            } else {
                println!("test {}::{} ... FAIL {}", r.file, r.name, r.message);
            }
        }
        println!("test result: {passed} passed; {failed} failed");
    }
    if failed > 0 {
        return Err(String::new());
    }
    Ok(())
}
