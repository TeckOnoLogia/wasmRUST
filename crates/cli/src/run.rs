use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use backend::{BuildOptions, CompileBackend, Overrides};

use crate::{build_options, gate_project, json_str, project_source};

const DEFAULT_TIMEOUT_MS: u64 = 10_000;

#[derive(Clone, Copy)]
enum ArgKind {
    I32,
    I64,
    F32,
    F64,
}

#[derive(Clone)]
struct ArgVal {
    text: String,
    kind: ArgKind,
}

struct RunError {
    code: String,
    msg: String,
}

impl RunError {
    fn new(code: &str, msg: impl Into<String>) -> RunError {
        RunError {
            code: code.to_string(),
            msg: msg.into(),
        }
    }
}

struct RunOpts {
    input: String,
    export: String,
    args: Vec<ArgVal>,
    json: bool,
    timeout_ms: u64,
    overrides: Overrides,
}

fn parse_arg(raw: &str) -> Result<ArgVal, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Err(String::from("leerer --arg wert"));
    }
    let lower = t.to_ascii_lowercase();
    if let Some(v) = lower.strip_suffix("i64") {
        let n = v
            .parse::<i64>()
            .map_err(|_| format!("--arg '{raw}': i64 erwartet"))?;
        return Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::I64,
        });
    }
    if let Some(v) = lower.strip_suffix("i32") {
        let n = v
            .parse::<i32>()
            .map_err(|_| format!("--arg '{raw}': i32 erwartet"))?;
        return Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::I32,
        });
    }
    if let Some(v) = lower.strip_suffix("f32") {
        let n = v
            .parse::<f32>()
            .map_err(|_| format!("--arg '{raw}': f32 erwartet"))?;
        return Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::F32,
        });
    }
    if let Some(v) = lower.strip_suffix("f64") {
        let n = v
            .parse::<f64>()
            .map_err(|_| format!("--arg '{raw}': f64 erwartet"))?;
        return Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::F64,
        });
    }
    if lower.contains('.') || lower.contains('e') {
        let n = t
            .parse::<f64>()
            .map_err(|_| format!("--arg '{raw}': zahl erwartet"))?;
        Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::F64,
        })
    } else {
        let n = t
            .parse::<i32>()
            .map_err(|_| format!("--arg '{raw}': i32 erwartet (suffix i64/f32/f64 möglich)"))?;
        Ok(ArgVal {
            text: n.to_string(),
            kind: ArgKind::I32,
        })
    }
}

fn parse_opts(args: &[String]) -> Result<RunOpts, String> {
    let mut input: Option<String> = None;
    let mut export = String::from("run");
    let mut vals: Vec<ArgVal> = Vec::new();
    let mut json = false;
    let mut timeout_ms = DEFAULT_TIMEOUT_MS;
    let mut overrides = Overrides::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--main" | "--export" => {
                export = args
                    .get(i + 1)
                    .ok_or("--main braucht einen export-namen")?
                    .to_string();
                i += 2;
            }
            "--arg" => {
                let raw = args.get(i + 1).ok_or("--arg braucht einen wert")?;
                vals.push(parse_arg(raw)?);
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
            "--dev" => {
                overrides.release = Some(false);
                i += 1;
            }
            "--features" => {
                let v = args.get(i + 1).ok_or("--features braucht wert")?;
                for part in v.split(',') {
                    let nm = part.trim();
                    if !nm.is_empty() {
                        overrides.features.push(nm.to_string());
                    }
                }
                i += 2;
            }
            "--name" => {
                overrides.name = Some(
                    args.get(i + 1)
                        .ok_or("--name braucht wert")?
                        .to_string(),
                );
                i += 2;
            }
            "--allow-unsupported" => {
                overrides.allow_unsupported = true;
                i += 1;
            }
            a if a.starts_with('-') => return Err(format!("unbekannte option: {a}")),
            a if input.is_none() => {
                input = Some(a.to_string());
                i += 1;
            }
            _ => return Err(crate::usage()),
        }
    }
    let input = input.ok_or_else(crate::usage)?;
    Ok(RunOpts {
        input,
        export,
        args: vals,
        json,
        timeout_ms,
        overrides,
    })
}

fn walk_dir(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>, total: &mut usize) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{} lesen: {e}", dir.display()))?;
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if p.is_dir() {
            if name == "target" || name == ".git" || name == "node_modules" {
                continue;
            }
            walk_dir(base, &p, out, total)?;
            continue;
        }
        if !p.is_file() {
            continue;
        }
        let rel = p
            .strip_prefix(base)
            .map_err(|_| format!("pfad: {}", p.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = std::fs::read(&p).map_err(|e| format!("{} lesen: {e}", p.display()))?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err(format!("datei zu groß: {rel}"));
        }
        *total += bytes.len();
        if *total > 64 * 1024 * 1024 {
            return Err(String::from("projekt zu groß (> 64 MiB)"));
        }
        out.insert(rel, bytes);
    }
    Ok(())
}

fn read_dir_project(dir: &str) -> Result<zipio::Project, String> {
    let base = Path::new(dir);
    if !base.is_dir() {
        return Err(format!("{dir}: kein verzeichnis"));
    }
    let mut out: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut total: usize = 0;
    walk_dir(base, base, &mut out, &mut total)?;
    Ok(out)
}

fn read_project(input: &str) -> Result<zipio::Project, RunError> {
    let p = Path::new(input);
    if p.is_dir() {
        read_dir_project(input).map_err(|m| RunError::new("E_RUN_PROJECT", m))
    } else {
        crate::read_input_project(input).map_err(|m| RunError::new("E_RUN_PROJECT", m))
    }
}

fn build_wasm(input: &str, overrides: &Overrides) -> Result<(Vec<u8>, Vec<String>), RunError> {
    if input.ends_with(".rs") {
        let src = project_source(input).map_err(|d| RunError::new("E_RUN_BUILD", d.human()))?;
        return compiler::compile(&src).map(|w| (w, Vec::new())).map_err(|e| {
            RunError::new(
                crate::phase_code_of(compiler::phase_name(e.phase)),
                format!(
                    "{} (zeile {}, spalte {})",
                    e.msg, e.line, e.col
                ),
            )
        });
    }
    let project = read_project(input)?;
    let warnings = gate_project(&project, overrides.allow_unsupported)
        .map_err(|m| RunError::new("E_PROJECT", m))?;
    let opts: BuildOptions = build_options(&project, overrides)
        .map_err(|m| RunError::new("E_RUN_PROJECT", m))?;
    let result = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .map_err(|e| match e {
            backend::Error::Compiler {
                msg,
                line,
                col,
                phase,
                len: _,
            } => RunError::new(
                crate::phase_code_of(&phase),
                format!("{} (zeile {}, spalte {})", msg, line, col),
            ),
            other => RunError::new("E_RUN_BUILD", format!("{other}")),
        })?;
    Ok((result.wasm, warnings))
}

fn temp_dir(prefix: &str) -> Result<PathBuf, RunError> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_{prefix}_{}_{}",
        std::process::id(),
        nanos
    ));
    std::fs::create_dir_all(&dir)
        .map_err(|e| RunError::new("E_RUN_IO", format!("temp anlegen: {e}")))?;
    Ok(dir)
}

fn wait_child(mut child: std::process::Child, timeout_ms: u64) -> Result<std::process::Output, RunError> {
    let start = Instant::now();
    let limit = Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => {
                return child
                    .wait_with_output()
                    .map_err(|e| RunError::new("E_RUN_NODE", format!("node: {e}")));
            }
            Ok(None) => {
                if start.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(RunError::new(
                        "E_RUN_TIMEOUT",
                        format!("timeout nach {timeout_ms} ms"),
                    ));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                return Err(RunError::new("E_RUN_NODE", format!("node warten: {e}")));
            }
        }
    }
}

const NODE_RUN: &str = r#"
const fs = require('fs');
(async () => {
  const bytes = fs.readFileSync(process.argv[1]);
  const inst = await WebAssembly.instantiate(bytes, { env: new Proxy({}, { get: () => () => 0 }) });
  const name = process.argv[2];
  const f = inst.instance.exports[name];
  if (typeof f !== 'function') {
    console.log(JSON.stringify({ ok: false, code: 'E_RUN_EXPORT', message: 'export fehlt' }));
    process.exit(1);
  }
  const spec = JSON.parse(process.argv[3] || '[]');
  const args = spec.map((a) => (a.t === 'i64' ? BigInt(a.v) : a.v));
  try {
    const v = f(...args);
    const norm = (x) => (typeof x === 'bigint' ? x.toString() : x);
    let result = v;
    if (Array.isArray(v)) result = v.map(norm);
    else result = norm(v);
    console.log(JSON.stringify({ ok: true, result: result }));
  } catch (e) {
    console.log(JSON.stringify({ ok: false, code: 'E_RUN_TRAP', message: String(e && e.message || e) }));
    process.exit(1);
  }
})().catch((e) => {
  console.log(JSON.stringify({ ok: false, code: 'E_RUN_NODE', message: String(e && e.message || e) }));
  process.exit(1);
});
"#;

fn arg_to_json(a: &ArgVal) -> String {
    let t = match a.kind {
        ArgKind::I32 => "i32",
        ArgKind::I64 => "i64",
        ArgKind::F32 => "f32",
        ArgKind::F64 => "f64",
    };
    let v = a
        .text
        .trim_end_matches("i64")
        .trim_end_matches("i32")
        .trim_end_matches("f32")
        .trim_end_matches("f64");
    format!("{{\"t\":\"{t}\",\"v\":{}}}", json_number_for(a.kind, v))
}

fn json_number_for(kind: ArgKind, raw: &str) -> String {
    match kind {
        ArgKind::I64 => format!("\"{}\"", raw),
        ArgKind::F32 | ArgKind::F64 => {
            if raw == "inf" {
                String::from("1e9999")
            } else if raw == "-inf" {
                String::from("-1e9999")
            } else {
                raw.to_string()
            }
        }
        _ => raw.to_string(),
    }
}

fn args_json(args: &[ArgVal]) -> String {
    let parts: Vec<String> = args.iter().map(arg_to_json).collect();
    format!("[{}]", parts.join(","))
}

fn check_and_convert_args(
    sig: Option<&compiler::wasmmeta::ExportFunc>,
    args: &[ArgVal],
) -> Result<Vec<ArgVal>, RunError> {
    let params = match sig {
        Some(s) => s.params.clone(),
        None => return Ok(args.to_vec()),
    };
    if params.len() != args.len() {
        return Err(RunError::new(
            "E_RUN_ARGS",
            format!(
                "export braucht {} argument(e), {} angegeben",
                params.len(),
                args.len()
            ),
        ));
    }
    let mut out: Vec<ArgVal> = Vec::new();
    for (idx, (p, a)) in params.iter().zip(args.iter()).enumerate() {
        let ok: bool = match *p {
            0x7F => matches!(a.kind, ArgKind::I32),
            0x7E => matches!(a.kind, ArgKind::I32 | ArgKind::I64),
            0x7D => matches!(a.kind, ArgKind::F32 | ArgKind::F64),
            0x7C => matches!(a.kind, ArgKind::F64),
            _ => true,
        };
        if !ok {
            let t = match *p {
                0x7F => "i32",
                0x7E => "i64",
                0x7D => "f32",
                0x7C => "f64",
                _ => "?",
            };
            return Err(RunError::new(
                "E_RUN_ARGS",
                format!("argument {}: export erwartet {t}, angegeben {}", idx + 1, a.text),
            ));
        }
        let mut b = a.clone();
        if *p == 0x7E && matches!(a.kind, ArgKind::I32) {
            b.kind = ArgKind::I64;
        }
        out.push(b);
    }
    Ok(out)
}

fn display_value(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::from("()"),
        other => other.to_string(),
    }
}

fn execute(
    wasm: &[u8],
    export: &str,
    args: &[ArgVal],
    timeout_ms: u64,
) -> Result<serde_json::Value, RunError> {
    let info = compiler::wasmmeta::exports(wasm)
        .map_err(|e| RunError::new("E_RUN_WASM", format!("wasm-exporte: {e}")))?;
    let sig = info.sigs.iter().find(|s| s.name == export);
    if sig.is_none() && !info.func_names().iter().any(|n| n == export) {
        let mut names: Vec<String> = info
            .func_names()
            .iter()
            .filter(|n| *n != "alloc" && *n != "memory")
            .cloned()
            .collect();
        names.sort();
        return Err(RunError::new(
            "E_RUN_EXPORT",
            format!(
                "export '{export}' fehlt (vorhanden: {})",
                if names.is_empty() {
                    String::from("keine")
                } else {
                    names.join(", ")
                }
            ),
        ));
    }
    if let Some(s) = sig {
        if !s.params.is_empty() && args.is_empty() {
            return Err(RunError::new(
                "E_RUN_ARGS",
                format!(
                    "export '{export}' braucht {} argument(e) (--arg)",
                    s.params.len()
                ),
            ));
        }
    }
    let args = check_and_convert_args(sig, args)?;
    let dir = temp_dir("run")?;
    let wp = dir.join("run.wasm");
    std::fs::write(&wp, wasm).map_err(|e| RunError::new("E_RUN_IO", format!("wasm schreiben: {e}")))?;
    let result = (|| {
        let child = Command::new("node")
            .arg("-e")
            .arg(NODE_RUN)
            .arg(wp.to_string_lossy().to_string())
            .arg(export)
            .arg(args_json(&args))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| RunError::new("E_RUN_NODE", format!("node starten: {e}")))?;
        let out = wait_child(child, timeout_ms)?;
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let value: serde_json::Value = serde_json::from_str(if stdout.is_empty() {
            "{}"
        } else {
            &stdout
        })
        .map_err(|e| {
            RunError::new(
                "E_RUN_NODE",
                format!("node-ausgabe: {e} (stdout: {stdout})"),
            )
        })?;
        if !value.get("ok").and_then(|b| b.as_bool()).unwrap_or(false) {
            let code = value
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("E_RUN_NODE")
                .to_string();
            let msg = value
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("node-ausführung fehlgeschlagen")
                .to_string();
            return Err(RunError::new(&code, msg));
        }
        Ok(value.get("result").cloned().unwrap_or(serde_json::Value::Null))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn json_error(e: &RunError) -> String {
    format!(
        "{{\"ok\":false,\"code\":{},\"message\":{},\"data\":{{}}}}",
        json_str(&e.code),
        json_str(&e.msg)
    )
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let opts = match parse_opts(args) {
        Ok(o) => o,
        Err(m) => return Err(m),
    };
    let (wasm, warnings) = match build_wasm(&opts.input, &opts.overrides) {
        Ok(v) => v,
        Err(e) => {
            if opts.json {
                println!("{}", json_error(&e));
                return Err(String::new());
            }
            return Err(e.msg);
        }
    };
    let result = match execute(&wasm, &opts.export, &opts.args, opts.timeout_ms) {
        Ok(v) => v,
        Err(e) => {
            if opts.json {
                println!("{}", json_error(&e));
                return Err(String::new());
            }
            return Err(e.msg);
        }
    };
    if opts.json {
        let warnings_json: Vec<String> = warnings.iter().map(|w| json_str(w)).collect();
        println!(
            "{{\"ok\":true,\"code\":\"OK\",\"message\":\"\",\"data\":{{\"export\":{},\"args\":{},\"result\":{},\"wasm_bytes\":{},\"warnings\":[{}]}}}}",
            json_str(&opts.export),
            args_json(&opts.args),
            result,
            wasm.len(),
            warnings_json.join(",")
        );
    } else {
        for w in warnings.iter() {
            eprintln!("warn: {w}");
        }
        let args_text: Vec<String> = opts.args.iter().map(|a| a.text.clone()).collect();
        println!(
            "{}({}) = {}",
            opts.export,
            args_text.join(", "),
            display_value(&result)
        );
    }
    Ok(())
}
