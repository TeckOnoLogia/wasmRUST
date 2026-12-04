mod cache;
mod manifest;
mod provider;
mod sha256;
mod shim;

use std::path::{Path, PathBuf};

use cache::{Cache, InstallOptions, InstalledTool};
use manifest::{find_manifest, host_key, ToolchainManifest};
use provider::{host_triple, Provider, ResolveOptions};

const TOOLCHAIN_HELP: &str = "\
wasmrustwasm toolchain — verwaltete Cross-Toolchains

gebrauch:
  wasmrustwasm toolchain list [--json] [--cache-dir <dir>] [--manifest <datei>]
  wasmrustwasm toolchain install [zig[@0.13.0]] [--manifest <datei>]
                         [--cache-dir <dir>] [--offline] [--from-file <archiv>]
                         [--force] [--json]
  wasmrustwasm toolchain doctor [--manifest <datei>] [--cache-dir <dir>]
                         [--json] [--strict]
  wasmrustwasm toolchain verify <datei> [--json]

build-native:
  wasmrustwasm build-native <in.zip> --target <triple> [--shared] [--link]
      [--toolchain auto|host|zig|mingw|musl-gcc|path:<dir>|plugin:<name>]
      [--toolchain-dir <dir>] [--offline]

cache: ~/.cache/wasmrustwasm/toolchains (oder --cache-dir /
WASMRUST_TOOLCHAIN_CACHE). Downloads werden per SHA256 geprueft; --offline
nutzt nur Cache/--from-file. Keine Binaerdateien im Repo.
";

pub(crate) fn run_build_native(args: &[String]) -> Result<(), String> {
    let mut filtered: Vec<String> = Vec::new();
    let mut selector: Option<String> = None;
    let mut toolchain_dir: Option<PathBuf> = None;
    let mut cache_dir: Option<PathBuf> = None;
    let mut offline = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--toolchain" {
            selector = Some(
                args.get(i + 1)
                    .ok_or("--toolchain braucht wert")?
                    .to_string(),
            );
            i += 2;
        } else if let Some(v) = a.strip_prefix("--toolchain=") {
            selector = Some(v.to_string());
            i += 1;
        } else if a == "--toolchain-dir" {
            toolchain_dir = Some(PathBuf::from(
                args.get(i + 1).ok_or("--toolchain-dir braucht wert")?,
            ));
            i += 2;
        } else if let Some(v) = a.strip_prefix("--toolchain-dir=") {
            toolchain_dir = Some(PathBuf::from(v));
            i += 1;
        } else if a == "--cache-dir" {
            cache_dir = Some(PathBuf::from(
                args.get(i + 1).ok_or("--cache-dir braucht wert")?,
            ));
            i += 2;
        } else if let Some(v) = a.strip_prefix("--cache-dir=") {
            cache_dir = Some(PathBuf::from(v));
            i += 1;
        } else if a == "--offline" {
            offline = true;
            i += 1;
        } else {
            filtered.push(args[i].clone());
            i += 1;
        }
    }
    if selector.is_none() {
        if let Some(env) = std::env::var_os("WASMRUST_TOOLCHAIN") {
            if !env.is_empty() {
                selector = Some(env.to_string_lossy().to_string());
            }
        }
    }
    if selector.is_none() && toolchain_dir.is_none() {
        return crate::native::run_build_native(&filtered);
    }
    let selector = selector.unwrap_or_else(|| String::from("auto"));
    validate_selector(&selector)?;
    let manifest = ToolchainManifest::embedded_zig()?;
    let cache_root = match cache_dir {
        Some(p) => p,
        None => cache_root_from_args(&filtered)?,
    };
    let cache = Cache::new(cache_root);
    let installed = cache.list();
    let resolved = provider::resolve(&ResolveOptions {
        selector: selector.clone(),
        toolchain_dir: toolchain_dir.clone(),
        manifest: manifest.clone(),
        installed,
    })?;
    let provider = match resolved {
        Some(p) => p,
        None => {
            eprintln!("toolchain: auto ohne provider; PATH-fallback");
            return crate::native::run_build_native(&filtered);
        }
    };
    let _ = offline;
    let guard = shim::activate(&provider)?;
    let result = crate::native::run_build_native(&filtered);
    drop(guard);
    let post = postprocess_native_manifest(&filtered, &provider);
    if let Err(e) = post {
        if result.is_ok() {
            return Err(e);
        }
    }
    match result {
        Ok(()) => {
            println!(
                "toolchain: {} {} ({}, host {})",
                provider.name,
                provider.version,
                provider.source.as_str(),
                provider.host
            );
            Ok(())
        }
        Err(e) => {
            eprintln!(
                "toolchain: {} {} ({})",
                provider.name,
                provider.version,
                provider.source.as_str()
            );
            Err(e)
        }
    }
}

fn validate_selector(s: &str) -> Result<(), String> {
    if s == "auto"
        || s == "host"
        || s == "host-clang"
        || s == "zig"
        || s == "mingw"
        || s == "musl"
        || s == "musl-gcc"
        || s.starts_with("path:")
        || s.starts_with("plugin:")
    {
        Ok(())
    } else {
        Err(format!(
            "unbekannte toolchain '{s}' (auto|host|zig|mingw|musl-gcc|path:<dir>|plugin:<name>)"
        ))
    }
}

fn cache_root_from_args(args: &[String]) -> Result<PathBuf, String> {
    if let Some(i) = args.iter().position(|a| a == "--cache-dir") {
        if let Some(v) = args.get(i + 1) {
            return Ok(PathBuf::from(v));
        }
    }
    for a in args {
        if let Some(v) = a.strip_prefix("--cache-dir=") {
            return Ok(PathBuf::from(v));
        }
    }
    Cache::default_root()
}

struct NativeArgs {
    out_dir: PathBuf,
    target: String,
}

fn parse_native_args(args: &[String]) -> Result<NativeArgs, String> {
    let mut input: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut target = String::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-o" | "--output" => {
                out_dir = args.get(i + 1).cloned();
                i += 2;
            }
            "--target" => {
                target = args.get(i + 1).cloned().unwrap_or_default();
                i += 2;
            }
            "--binary" | "--run" | "--cc" => i += 2,
            "--app" | "--link" | "--shared" | "--offline" => i += 1,
            x if x.starts_with('-') => return Err(format!("unbekannte option: {x}")),
            _ => {
                if input.is_none() {
                    input = Some(args[i].clone());
                }
                i += 1;
            }
        }
    }
    let input = input.ok_or_else(crate::usage)?;
    let out = out_dir.unwrap_or_else(|| crate::native::default_native_dir(&input));
    Ok(NativeArgs {
        out_dir: PathBuf::from(out),
        target,
    })
}

fn postprocess_native_manifest(args: &[String], provider: &Provider) -> Result<(), String> {
    let parsed = parse_native_args(args)?;
    let key = if parsed.target.is_empty() {
        host_triple()
    } else {
        parsed.target.clone()
    };
    let mut candidates: Vec<(std::time::SystemTime, PathBuf, serde_json::Value)> = Vec::new();
    let rd = match std::fs::read_dir(&parsed.out_dir) {
        Ok(v) => v,
        Err(e) => {
            return Err(format!("{}: {e}", parsed.out_dir.display()));
        }
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.ends_with(".native.json"))
            .unwrap_or(false)
        {
            continue;
        }
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let v: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{} json: {e}", p.display()))?;
        let mtarget = v.get("target").and_then(|t| t.as_str()).unwrap_or("");
        if !parsed.target.is_empty() && mtarget != parsed.target {
            continue;
        }
        let modified = e
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        candidates.push((modified, p, v));
    }
    candidates.sort_by_key(|c| c.0);
    let (_, path, mut v) = match candidates.pop() {
        Some(c) => c,
        None => return Ok(()),
    };
    let info = serde_json::json!({
        "schema": 1,
        "provider": provider.name,
        "kind": provider.kind.as_str(),
        "version": provider.version,
        "host": provider.host,
        "source": provider.source.as_str(),
        "license": provider.license,
        "managed": matches!(provider.source, provider::ProviderSource::ManagedCache),
        "targetSupported": provider::target_supported(provider, &key),
        "targets": provider.targets,
    });
    if let Some(obj) = v.as_object_mut() {
        obj.insert(String::from("toolchain"), info);
    }
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&v).map_err(|e| format!("manifest json: {e}"))? + "\n",
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(())
}

pub(crate) fn run_toolchain(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = if args.is_empty() { &args[..] } else { &args[1..] };
    match sub {
        "list" => run_list(rest),
        "install" => run_install(rest),
        "doctor" => run_doctor(rest),
        "verify" => run_verify(rest),
        "shim" => shim::run_shim(rest),
        "help" | "--help" | "-h" => {
            print!("{TOOLCHAIN_HELP}");
            Ok(())
        }
        other => Err(format!(
            "unbekannter toolchain-befehl '{other}'\n\n{TOOLCHAIN_HELP}"
        )),
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn positional(args: &[String], skip_values: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if skip_values.contains(&a) {
            i += 2;
            continue;
        }
        if a.starts_with('-') {
            i += 1;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    out
}

fn cache_from_args(args: &[String]) -> Result<Cache, String> {
    let root = if let Some(v) = arg_value(args, "--cache-dir") {
        PathBuf::from(v)
    } else if let Some(v) = args.iter().find_map(|a| a.strip_prefix("--cache-dir=")) {
        PathBuf::from(v)
    } else {
        Cache::default_root()?
    };
    Ok(Cache::new(root))
}

fn manifest_from_args(args: &[String], kind: &str) -> Result<(ToolchainManifest, Option<PathBuf>), String> {
    let explicit = arg_value(args, "--manifest");
    let tdir = arg_value(args, "--toolchain-dir").map(PathBuf::from);
    find_manifest(kind, explicit.as_deref(), tdir.as_deref())
}

fn run_list(args: &[String]) -> Result<(), String> {
    let cache = cache_from_args(args)?;
    let (manifest, mpath) = manifest_from_args(args, "zig")?;
    let installed = cache.list();
    let mut providers: Vec<serde_json::Value> = Vec::new();
    if let Ok(p) = provider::resolve(&ResolveOptions {
        selector: String::from("host"),
        toolchain_dir: None,
        manifest: manifest.clone(),
        installed: installed.clone(),
    }) {
        if let Some(p) = p {
            providers.push(p.summary_json(false));
        }
    }
    if let Ok(p) = provider::resolve(&ResolveOptions {
        selector: String::from("zig"),
        toolchain_dir: None,
        manifest: manifest.clone(),
        installed: installed.clone(),
    }) {
        if let Some(p) = p {
            providers.push(p.summary_json(false));
        }
    }
    for name in ["mingw", "musl-gcc"] {
        if let Ok(p) = provider::resolve(&ResolveOptions {
            selector: name.to_string(),
            toolchain_dir: None,
            manifest: manifest.clone(),
            installed: installed.clone(),
        }) {
            if let Some(p) = p {
                providers.push(p.summary_json(false));
            }
        }
    }
    let report = serde_json::json!({
        "schema": 1,
        "kind": "toolchain-list",
        "host": host_key(),
        "cache": cache.root,
        "manifest": manifest.summary_json(mpath.as_deref()),
        "installed": installed.iter().map(|t| serde_json::json!({
            "kind": t.kind,
            "version": t.version,
            "host": t.host,
            "path": t.root,
            "binary": t.binary,
            "license": t.license,
            "url": t.url,
            "sha256": t.sha256,
        })).collect::<Vec<serde_json::Value>>(),
        "providers": providers,
    });
    if has_flag(args, "--json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| format!("json: {e}"))?
        );
    } else {
        println!("host: {}", host_key());
        println!("cache: {}", cache.root.display());
        println!(
            "manifest: {} {} ({})",
            manifest.kind,
            manifest.version,
            mpath
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| String::from("embedded"))
        );
        for p in providers.iter() {
            println!(
                "provider: {} {} [{}]",
                p.get("provider").and_then(|v| v.as_str()).unwrap_or("?"),
                p.get("version").and_then(|v| v.as_str()).unwrap_or("?"),
                p.get("source").and_then(|v| v.as_str()).unwrap_or("?")
            );
        }
        if installed.is_empty() {
            println!("installed: keine");
        } else {
            for t in installed.iter() {
                println!(
                    "installed: {} {} {} -> {}",
                    t.kind,
                    t.version,
                    t.host,
                    t.root.display()
                );
            }
        }
    }
    Ok(())
}

fn run_install(args: &[String]) -> Result<(), String> {
    let json = has_flag(args, "--json");
    let cache = cache_from_args(args)?;
    let positional = positional(
        args,
        &[
            "--manifest",
            "--cache-dir",
            "--from-file",
            "--toolchain-dir",
        ],
    );
    let spec = positional.first().cloned().unwrap_or_else(|| String::from("zig"));
    let (kind, version) = match spec.split_once('@') {
        Some((k, v)) => (k.to_string(), Some(v.to_string())),
        None => (spec, None),
    };
    if kind.is_empty() {
        return Err(String::from("toolchain install: leerer name"));
    }
    let (manifest, _mpath) = manifest_from_args(args, &kind)?;
    if let Some(v) = version {
        if v != manifest.version {
            return Err(format!(
                "toolchain install: manifest hat {} {}, angefragt {}",
                manifest.kind, manifest.version, v
            ));
        }
    }
    let host = host_key();
    if host == "unknown" {
        return Err(String::from("toolchain install: host nicht unterstuetzt"));
    }
    let entry = manifest.archive_for_host(host)?.clone();
    let opts = InstallOptions {
        from_file: arg_value(args, "--from-file").map(PathBuf::from),
        offline: has_flag(args, "--offline"),
        force: has_flag(args, "--force"),
    };
    let installed = cache.install(&manifest, &entry, &opts)?;
    let report = serde_json::json!({
        "ok": true,
        "kind": installed.kind,
        "version": installed.version,
        "host": installed.host,
        "path": installed.root,
        "binary": installed.binary,
        "license": installed.license,
        "sha256": installed.sha256,
        "bytes": installed.bytes,
        "source": if opts.from_file.is_some() { "from-file" } else { "download-or-cache" },
    });
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| format!("json: {e}"))?
        );
    } else {
        println!(
            "ok: {} {} ({}) -> {}",
            installed.kind,
            installed.version,
            installed.host,
            installed.root.display()
        );
    }
    Ok(())
}

fn tool_present(names: &[&str]) -> bool {
    provider::find_program(names).is_some()
}

fn run_doctor(args: &[String]) -> Result<(), String> {
    let json = has_flag(args, "--json");
    let strict = has_flag(args, "--strict");
    let cache = cache_from_args(args)?;
    let (manifest, mpath) = manifest_from_args(args, "zig")?;
    let host = host_key();
    let entry = manifest.urls.get(host);
    let installed = cache.installed(&manifest.kind, &manifest.version, host);
    let mut checks: Vec<serde_json::Value> = Vec::new();
    let mut push = |name: &str, ok: bool, detail: String| {
        checks.push(serde_json::json!({"name": name, "ok": ok, "detail": detail}));
    };
    push("schema", manifest.schema == 1, format!("schema={}", manifest.schema));
    push(
        "license",
        !manifest.license.is_empty(),
        manifest.license.clone(),
    );
    push(
        "host-entry",
        entry.is_some(),
        entry
            .map(|e| format!("{} ({})", e.url, e.sha256))
            .unwrap_or_else(|| format!("host '{host}' fehlt")),
    );
    if let Some(e) = entry {
        push(
            "checksum",
            e.sha256.len() == 64,
            format!("{} bytes, sha256 {}", e.bytes, e.sha256),
        );
        push(
            "archive-type",
            e.archive == "zip" || e.archive == "tar.xz",
            e.archive.clone(),
        );
    }
    push(
        "cache-dir",
        cache.root.exists() || std::fs::create_dir_all(&cache.root).is_ok(),
        cache.root.display().to_string(),
    );
    let installed_ok = installed.is_some();
    push(
        "installed",
        installed_ok,
        installed
            .as_ref()
            .map(|t| t.root.display().to_string())
            .unwrap_or_else(|| String::from("nicht installiert (toolchain install)")),
    );
    push(
        "system-zig",
        tool_present(&["zig"]),
        String::from("PATH"),
    );
    push(
        "system-clang",
        tool_present(&["clang", "cc"]),
        String::from("PATH"),
    );
    push("curl", tool_present(&["curl"]), String::from("download"));
    push("tar", tool_present(&["tar"]), String::from("tar.xz"));
    let required_ok = checks
        .iter()
        .filter(|c| {
            let n = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
            n != "installed" && n != "system-zig" && n != "curl"
        })
        .all(|c| c.get("ok").and_then(|v| v.as_bool()).unwrap_or(false));
    let report = serde_json::json!({
        "schema": 1,
        "kind": "toolchain-doctor",
        "ok": required_ok,
        "strict": strict,
        "host": host,
        "cache": cache.root,
        "manifest": manifest.summary_json(mpath.as_deref()),
        "installed": installed_ok,
        "checks": checks,
        "providers": {
            "host": host_triple(),
            "systemZig": tool_present(&["zig"]),
            "systemClang": tool_present(&["clang", "cc"]),
            "managed": installed.as_ref().map(|t| serde_json::json!({
                "kind": t.kind,
                "version": t.version,
                "host": t.host,
                "path": t.root,
                "license": t.license,
            })),
        }
    });
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| format!("json: {e}"))?
        );
    } else {
        println!("toolchain doctor: host={host}");
        for c in report.get("checks").and_then(|v| v.as_array()).into_iter().flatten() {
            println!(
                "{} {}: {}",
                if c.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
                    "ok  "
                } else {
                    "WARN"
                },
                c.get("name").and_then(|v| v.as_str()).unwrap_or("?"),
                c.get("detail").and_then(|v| v.as_str()).unwrap_or("")
            );
        }
    }
    if strict && (!required_ok || !installed_ok) {
        return Err(String::from("toolchain doctor --strict: nicht alle checks ok"));
    }
    Ok(())
}

fn run_verify(args: &[String]) -> Result<(), String> {
    let json = has_flag(args, "--json");
    let path = positional(args, &[]).into_iter().next().ok_or_else(|| {
        String::from("gebrauch: wasmrustwasm toolchain verify <datei> [--json]")
    })?;
    let p = Path::new(&path);
    let (sha, bytes) = sha256::sha256_file(p)?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": true,
                "path": p,
                "bytes": bytes,
                "sha256": sha,
            }))
            .map_err(|e| format!("json: {e}"))?
        );
    } else {
        println!("{sha}  {bytes}  {path}");
    }
    Ok(())
}

#[allow(dead_code)]
fn _installed_summary(t: &InstalledTool) -> serde_json::Value {
    serde_json::json!({"kind": t.kind, "version": t.version, "host": t.host})
}
