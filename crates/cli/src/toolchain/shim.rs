use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use super::provider::{Provider, ToolCommand};

const SHIM_ENV: &str = "WASMRUST_TOOLCHAIN_SHIM";
static SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Serialize, Deserialize)]
struct ShimConfig {
    schema: u32,
    commands: BTreeMap<String, ShimCommand>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ShimCommand {
    program: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    rewrite_target: bool,
    #[serde(default)]
    drop_target: bool,
}

pub struct ShimGuard {
    old_path: Option<std::ffi::OsString>,
    old_shim: Option<std::ffi::OsString>,
    dir: PathBuf,
}

impl Drop for ShimGuard {
    fn drop(&mut self) {
        unsafe {
            match self.old_shim.take() {
                Some(v) => std::env::set_var(SHIM_ENV, v),
                None => std::env::remove_var(SHIM_ENV),
            }
            match self.old_path.take() {
                Some(v) => std::env::set_var("PATH", v),
                None => std::env::remove_var("PATH"),
            }
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn posix_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn write_launcher(dir: &Path, name: &str, exe: &Path, enabled: bool) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        let body = if enabled {
            format!(
                "#!/bin/sh\nexec {} toolchain shim {} \"$@\"\n",
                posix_quote(&exe.to_string_lossy()),
                posix_quote(name)
            )
        } else {
            String::from("#!/bin/sh\nexit 127\n")
        };
        std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    #[cfg(windows)]
    {
        let path = dir.join(format!("{name}.cmd"));
        let body = if enabled {
            format!(
                "@echo off\r\n\"{}\" toolchain shim {} %*\r\n",
                exe.display(),
                name
            )
        } else {
            String::from("@exit /b 127\r\n")
        };
        std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn cmd_json(cmd: &ToolCommand) -> ShimCommand {
    ShimCommand {
        program: cmd.program.to_string_lossy().to_string(),
        args: cmd.args.clone(),
        rewrite_target: cmd.rewrite_target,
        drop_target: cmd.drop_target,
    }
}

pub fn activate(provider: &Provider) -> Result<ShimGuard, String> {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm-toolchain-{}-{}",
        std::process::id(),
        n
    ));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let mut commands: BTreeMap<String, ShimCommand> = BTreeMap::new();
    for name in ["clang", "cc", "gcc"] {
        commands.insert(name.to_string(), cmd_json(&provider.cc));
    }
    for name in ["ar", "llvm-ar"] {
        commands.insert(name.to_string(), cmd_json(&provider.ar));
    }
    let has_zig = provider.zig.is_some();
    if let Some(z) = provider.zig.as_ref() {
        commands.insert(String::from("zig"), cmd_json(z));
    }
    let config = ShimConfig {
        schema: 1,
        commands,
    };
    let cfg_path = dir.join("shims.json");
    std::fs::write(
        &cfg_path,
        serde_json::to_string_pretty(&config).map_err(|e| format!("shim json: {e}"))? + "\n",
    )
    .map_err(|e| format!("{}: {e}", cfg_path.display()))?;
    for name in ["clang", "cc", "gcc", "ar", "llvm-ar"] {
        write_launcher(&dir, name, &exe, true)?;
    }
    write_launcher(&dir, "zig", &exe, has_zig)?;

    let old_path = std::env::var_os("PATH");
    let old_shim = std::env::var_os(SHIM_ENV);
    let sep = if cfg!(windows) { ';' } else { ':' };
    let mut new_path = dir.to_string_lossy().to_string();
    if let Some(prev) = old_path.as_ref() {
        let s = prev.to_string_lossy();
        if !s.is_empty() {
            new_path.push(sep);
            new_path.push_str(&s);
        }
    }
    unsafe {
        std::env::set_var("PATH", new_path);
        std::env::set_var(SHIM_ENV, &cfg_path);
    }
    Ok(ShimGuard {
        old_path,
        old_shim,
        dir,
    })
}

fn translate_target(t: &str) -> String {
    match t {
        "x86_64-unknown-linux-gnu" => String::from("x86_64-linux-gnu"),
        "aarch64-unknown-linux-gnu" => String::from("aarch64-linux-gnu"),
        "x86_64-unknown-linux-musl" => String::from("x86_64-linux-musl"),
        "aarch64-unknown-linux-musl" => String::from("aarch64-linux-musl"),
        "x86_64-pc-windows-msvc" => String::from("x86_64-windows-msvc"),
        "aarch64-pc-windows-msvc" => String::from("aarch64-windows-msvc"),
        "x86_64-pc-windows-gnu" => String::from("x86_64-windows-gnu"),
        "aarch64-apple-darwin" => String::from("aarch64-macos"),
        "x86_64-apple-darwin" => String::from("x86_64-macos"),
        other => other.to_string(),
    }
}

pub(crate) fn run_shim(args: &[String]) -> Result<(), String> {
    let name = args.first().ok_or("toolchain shim: name fehlt")?;
    let rest = &args[1..];
    let cfg_path = std::env::var_os(SHIM_ENV)
        .ok_or_else(|| String::from("toolchain shim: WASMRUST_TOOLCHAIN_SHIM fehlt"))?;
    let text = std::fs::read_to_string(PathBuf::from(cfg_path))
        .map_err(|e| format!("toolchain shim config: {e}"))?;
    let cfg: ShimConfig =
        serde_json::from_str(&text).map_err(|e| format!("toolchain shim json: {e}"))?;
    if cfg.schema != 1 {
        return Err(String::from("toolchain shim: schema != 1"));
    }
    let cmd = cfg
        .commands
        .get(name)
        .ok_or_else(|| format!("toolchain shim: '{name}' nicht im provider"))?;
    let mut final_args: Vec<String> = cmd.args.clone();
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "-target" && i + 1 < rest.len() && (cmd.rewrite_target || cmd.drop_target) {
            if cmd.rewrite_target {
                final_args.push(String::from("-target"));
                final_args.push(translate_target(&rest[i + 1]));
            }
            i += 2;
            continue;
        }
        final_args.push(rest[i].clone());
        i += 1;
    }
    let out = std::process::Command::new(&cmd.program)
        .args(&final_args)
        .output()
        .map_err(|e| format!("{}: {e}", cmd.program))?;
    if !out.stdout.is_empty() {
        use std::io::Write;
        let _ = std::io::stdout().write_all(&out.stdout);
    }
    if !out.stderr.is_empty() {
        use std::io::Write;
        let _ = std::io::stderr().write_all(&out.stderr);
    }
    if !out.status.success() {
        return Err(format!(
            "{name} fehlgeschlagen ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}
