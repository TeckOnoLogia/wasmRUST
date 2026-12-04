use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use super::cache::InstalledTool;
use super::manifest::{host_key, ToolchainManifest};

pub const KNOWN_TARGETS: &[&str] = &[
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "x86_64-pc-windows-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    HostClang,
    Zig,
    Mingw,
    MuslGcc,
    Custom,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderKind::HostClang => "host-clang",
            ProviderKind::Zig => "zig",
            ProviderKind::Mingw => "mingw",
            ProviderKind::MuslGcc => "musl-gcc",
            ProviderKind::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderSource {
    ManagedCache,
    SystemPath,
    ExplicitPath,
    Plugin,
}

impl ProviderSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderSource::ManagedCache => "managed-cache",
            ProviderSource::SystemPath => "system-path",
            ProviderSource::ExplicitPath => "explicit-path",
            ProviderSource::Plugin => "plugin",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToolCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub rewrite_target: bool,
    pub drop_target: bool,
}

impl ToolCommand {
    pub fn new(program: impl Into<PathBuf>) -> ToolCommand {
        ToolCommand {
            program: program.into(),
            args: Vec::new(),
            rewrite_target: false,
            drop_target: false,
        }
    }

    pub fn with_args(program: impl Into<PathBuf>, args: Vec<String>) -> ToolCommand {
        ToolCommand {
            program: program.into(),
            args,
            rewrite_target: false,
            drop_target: false,
        }
    }

    pub fn zig(program: impl Into<PathBuf>, args: Vec<String>) -> ToolCommand {
        ToolCommand {
            program: program.into(),
            args,
            rewrite_target: true,
            drop_target: false,
        }
    }

    pub fn without_target(mut self) -> ToolCommand {
        self.drop_target = true;
        self.rewrite_target = false;
        self
    }

    pub fn display(&self) -> String {
        let mut s = self.program.to_string_lossy().to_string();
        for a in self.args.iter() {
            s.push(' ');
            s.push_str(a);
        }
        s
    }
}

#[derive(Debug, Clone)]
pub struct Provider {
    pub kind: ProviderKind,
    pub name: String,
    pub version: String,
    pub host: String,
    pub source: ProviderSource,
    pub root: Option<PathBuf>,
    pub cc: ToolCommand,
    pub ar: ToolCommand,
    pub zig: Option<ToolCommand>,
    pub targets: Vec<String>,
    pub license: String,
}

impl Provider {
    pub fn capabilities(&self) -> serde_json::Value {
        let host = host_triple();
        let shared_targets = if self.zig.is_some() {
            self.targets.clone()
        } else {
            vec![host.clone()]
        };
        serde_json::json!({
            "compile": true,
            "archive": true,
            "shared": self.zig.is_some(),
            "link": self.zig.is_some(),
            "targets": self.targets,
            "sharedTargets": shared_targets,
            "linkTargets": shared_targets,
            "host": self.host,
        })
    }

    pub fn summary_json(&self, installed: bool) -> serde_json::Value {
        serde_json::json!({
            "provider": self.name,
            "kind": self.kind.as_str(),
            "version": self.version,
            "host": self.host,
            "source": self.source.as_str(),
            "license": self.license,
            "managed": matches!(self.source, ProviderSource::ManagedCache),
            "installed": installed,
            "root": self.root.as_ref().map(|p| p.to_string_lossy().to_string()),
            "cc": self.cc.display(),
            "ar": self.ar.display(),
            "zig": self.zig.as_ref().map(|c| c.display()),
            "targets": self.targets,
            "capabilities": self.capabilities(),
        })
    }
}

pub fn host_triple() -> String {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        String::from("aarch64-apple-darwin")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        String::from("x86_64-apple-darwin")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        String::from("x86_64-unknown-linux-gnu")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        String::from("aarch64-unknown-linux-gnu")
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        String::from("x86_64-pc-windows-msvc")
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        String::from("aarch64-pc-windows-msvc")
    } else {
        String::from("unknown-host")
    }
}

fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = std::fs::metadata(path) {
            return (m.permissions().mode() & 0o111) != 0;
        }
    }
    true
}

pub fn find_program(names: &[&str]) -> Option<PathBuf> {
    for name in names {
        let p = Path::new(name);
        if p.components().count() > 1 || p.is_absolute() {
            if is_executable(p) {
                return Some(p.to_path_buf());
            }
            continue;
        }
        let path = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path) {
            let cand = dir.join(name);
            if is_executable(&cand) {
                return Some(cand);
            }
            #[cfg(windows)]
            {
                let exe = dir.join(format!("{name}.exe"));
                if is_executable(&exe) {
                    return Some(exe);
                }
            }
        }
    }
    None
}

pub fn version_of(cmd: &ToolCommand) -> Result<String, String> {
    version_with(cmd, "version")
}

pub fn version_with(cmd: &ToolCommand, flag: &str) -> Result<String, String> {
    let out = Command::new(&cmd.program)
        .args(&cmd.args)
        .arg(flag)
        .output()
        .map_err(|e| format!("{} {flag}: {e}", cmd.program.display()))?;
    if !out.status.success() {
        return Err(format!(
            "{} version fehlgeschlagen: {}",
            cmd.program.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("unbekannt");
    Ok(line.trim().to_string())
}

fn system_ar() -> Option<ToolCommand> {
    find_program(&["ar", "llvm-ar"]).map(ToolCommand::new)
}

fn host_clang() -> Result<Provider, String> {
    let cc = find_program(&["clang", "cc", "gcc"])
        .ok_or_else(|| String::from("host-clang: kein clang/cc/gcc im PATH"))?;
    let ar = system_ar().ok_or_else(|| String::from("host-clang: kein ar/llvm-ar im PATH"))?;
    let cc_cmd = ToolCommand::new(&cc);
    let version = version_with(&cc_cmd, "--version").unwrap_or_else(|_| String::from("unbekannt"));
    Ok(Provider {
        kind: ProviderKind::HostClang,
        name: String::from("host-clang"),
        version,
        host: host_key().to_string(),
        source: ProviderSource::SystemPath,
        root: None,
        cc: cc_cmd,
        ar,
        zig: None,
        targets: vec![host_triple()],
        license: String::from("host"),
    })
}

fn zig_provider(
    zig: PathBuf,
    source: ProviderSource,
    targets: Vec<String>,
    license: String,
) -> Result<Provider, String> {
    let zig_cmd = ToolCommand::new(&zig);
    let version = version_of(&zig_cmd)?;
    let ar = system_ar().unwrap_or_else(|| ToolCommand::with_args(&zig, vec![String::from("ar")]));
    Ok(Provider {
        kind: ProviderKind::Zig,
        name: String::from("zig"),
        version,
        host: host_key().to_string(),
        source,
        root: zig.parent().map(|p| p.to_path_buf()),
        cc: ToolCommand::zig(&zig, vec![String::from("cc")]),
        ar,
        zig: Some(ToolCommand::zig(&zig, Vec::new())),
        targets,
        license,
    })
}

fn system_zig(targets: Vec<String>) -> Result<Provider, String> {
    let zig = find_program(&["zig"]).ok_or_else(|| String::from("zig fehlt im PATH"))?;
    zig_provider(zig, ProviderSource::SystemPath, targets, String::from("MIT"))
}

fn mingw() -> Result<Provider, String> {
    let cc = find_program(&["x86_64-w64-mingw32-gcc", "x86_64-w64-mingw32-clang"])
        .ok_or_else(|| String::from("mingw: kein x86_64-w64-mingw32-gcc im PATH"))?;
    let ar = find_program(&["x86_64-w64-mingw32-ar", "llvm-ar", "ar"])
        .map(ToolCommand::new)
        .ok_or_else(|| String::from("mingw: kein ar im PATH"))?;
    let cc_cmd = ToolCommand::new(&cc);
    let version = version_with(&cc_cmd, "--version").unwrap_or_else(|_| String::from("unbekannt"));
    Ok(Provider {
        kind: ProviderKind::Mingw,
        name: String::from("mingw"),
        version,
        host: host_key().to_string(),
        source: ProviderSource::SystemPath,
        root: None,
        cc: cc_cmd.without_target(),
        ar,
        zig: None,
        targets: vec![String::from("x86_64-pc-windows-gnu")],
        license: String::from("host"),
    })
}

fn musl_gcc() -> Result<Provider, String> {
    let cc = find_program(&["musl-gcc", "musl-clang"])
        .ok_or_else(|| String::from("musl-gcc: kein musl-gcc/musl-clang im PATH"))?;
    let ar = system_ar().ok_or_else(|| String::from("musl-gcc: kein ar im PATH"))?;
    let cc_cmd = ToolCommand::new(&cc);
    let version = version_with(&cc_cmd, "--version").unwrap_or_else(|_| String::from("unbekannt"));
    let compiler_arch_target = if cfg!(target_arch = "aarch64") {
        String::from("aarch64-unknown-linux-musl")
    } else {
        String::from("x86_64-unknown-linux-musl")
    };
    Ok(Provider {
        kind: ProviderKind::MuslGcc,
        name: String::from("musl-gcc"),
        version,
        host: host_key().to_string(),
        source: ProviderSource::SystemPath,
        root: None,
        cc: cc_cmd.without_target(),
        ar,
        zig: None,
        targets: vec![compiler_arch_target],
        license: String::from("host"),
    })
}

fn detect_explicit_dir(dir: &Path, targets: Vec<String>) -> Result<Provider, String> {
    if !dir.is_dir() {
        return Err(format!("toolchain-dir ist kein verzeichnis: {}", dir.display()));
    }
    let zig = ["zig", "zig.exe"]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| is_executable(p));
    if let Some(z) = zig {
        let mut p = zig_provider(z, ProviderSource::ExplicitPath, targets, String::from("MIT"))?;
        p.root = Some(dir.to_path_buf());
        return Ok(p);
    }
    let cc = ["clang", "clang.exe", "cc", "gcc"]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| is_executable(p))
        .ok_or_else(|| format!("toolchain-dir ohne zig/clang/cc: {}", dir.display()))?;
    let ar = ["ar", "llvm-ar", "ar.exe"]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| is_executable(p))
        .or_else(|| find_program(&["ar", "llvm-ar"]))
        .ok_or_else(|| String::from("toolchain-dir: kein ar"))?;
    let cc_cmd = ToolCommand::new(&cc);
    let version = version_with(&cc_cmd, "--version").unwrap_or_else(|_| String::from("unbekannt"));
    Ok(Provider {
        kind: ProviderKind::HostClang,
        name: String::from("path-clang"),
        version,
        host: host_key().to_string(),
        source: ProviderSource::ExplicitPath,
        root: Some(dir.to_path_buf()),
        cc: cc_cmd,
        ar: ToolCommand::new(ar),
        zig: None,
        targets: vec![host_triple()],
        license: String::from("host"),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selector {
    Auto,
    Host,
    Zig,
    Mingw,
    MuslGcc,
    Path,
    Plugin,
}

impl Selector {
    pub fn parse(s: &str) -> Selector {
        if s == "host" || s == "host-clang" {
            Selector::Host
        } else if s == "zig" {
            Selector::Zig
        } else if s == "mingw" {
            Selector::Mingw
        } else if s == "musl-gcc" || s == "musl" {
            Selector::MuslGcc
        } else if s.starts_with("path:") {
            Selector::Path
        } else if s.starts_with("plugin:") {
            Selector::Plugin
        } else {
            Selector::Auto
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolveOptions {
    pub selector: String,
    pub toolchain_dir: Option<PathBuf>,
    pub manifest: ToolchainManifest,
    pub installed: Vec<InstalledTool>,
}

pub fn resolve(opts: &ResolveOptions) -> Result<Option<Provider>, String> {
    let sel = Selector::parse(&opts.selector);
    if let Some(dir) = opts.toolchain_dir.as_ref() {
        if sel == Selector::Auto || sel == Selector::Path {
            return Ok(Some(detect_explicit_dir(dir, opts.manifest.targets.clone())?));
        }
    }
    if sel == Selector::Path {
        let raw = opts.selector.strip_prefix("path:").unwrap_or("");
        if raw.is_empty() {
            return Err(String::from("--toolchain path:<dir> braucht ein verzeichnis"));
        }
        return Ok(Some(detect_explicit_dir(
            Path::new(raw),
            opts.manifest.targets.clone(),
        )?));
    }
    if sel == Selector::Plugin {
        let name = opts.selector.strip_prefix("plugin:").unwrap_or("");
        if name.is_empty() {
            return Err(String::from("--toolchain plugin:<name> braucht einen namen"));
        }
        return Ok(Some(load_plugin(name, opts.toolchain_dir.as_deref())?));
    }
    if sel == Selector::Zig {
        if let Some(p) = installed_provider(&opts.installed, &opts.manifest) {
            return Ok(Some(p));
        }
        return Ok(Some(system_zig(opts.manifest.targets.clone())?));
    }
    if sel == Selector::Host {
        return Ok(Some(host_clang()?));
    }
    if sel == Selector::Mingw {
        return Ok(Some(mingw()?));
    }
    if sel == Selector::MuslGcc {
        return Ok(Some(musl_gcc()?));
    }
    // auto: managed cache zuerst, dann PATH-zig, dann host-clang.
    if let Some(p) = installed_provider(&opts.installed, &opts.manifest) {
        return Ok(Some(p));
    }
    if let Ok(p) = system_zig(opts.manifest.targets.clone()) {
        return Ok(Some(p));
    }
    match host_clang() {
        Ok(p) => Ok(Some(p)),
        Err(_) => Ok(None),
    }
}

fn installed_provider(installed: &[InstalledTool], manifest: &ToolchainManifest) -> Option<Provider> {
    let hit = installed
        .iter()
        .rev()
        .find(|t| t.kind == manifest.kind && t.version == manifest.version && t.host == host_key())?;
    let zig = hit.root.join(&hit.binary);
    let target_list = manifest.targets.clone();
    zig_provider(
        zig,
        ProviderSource::ManagedCache,
        target_list,
        hit.license.clone(),
    )
    .ok()
    .map(|mut p| {
        p.root = Some(hit.root.clone());
        p.version = hit.version.clone();
        p
    })
}

#[derive(Debug, Deserialize)]
struct CustomManifest {
    schema: u32,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    name: String,
    version: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    hosts: Vec<String>,
    #[serde(default)]
    targets: Vec<String>,
    cc: CmdSpec,
    ar: CmdSpec,
    zig: Option<CmdSpec>,
}

#[derive(Debug, Deserialize)]
struct CmdSpec {
    program: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    rewrite_target: bool,
    #[serde(default)]
    drop_target: bool,
}

fn find_plugin_file(name: &str, toolchain_dir: Option<&Path>) -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(dir) = toolchain_dir {
        cands.push(dir.join(format!("{name}.json")));
        cands.push(dir.join("toolchains").join(format!("{name}.json")));
        cands.push(dir.join(name).join("toolchain.json"));
    }
    if let Some(dir) = std::env::var_os("WASMRUST_TOOLCHAINS_DIR") {
        cands.push(PathBuf::from(dir).join(format!("{name}.json")));
    }
    if let Ok(cwd) = std::env::current_dir() {
        cands.push(cwd.join("toolchains").join(format!("{name}.json")));
        cands.push(cwd.join(name).join("toolchain.json"));
    }
    cands.into_iter().find(|p| p.is_file())
}

fn resolve_custom_cmd(spec: &CmdSpec, base: &Path) -> Result<ToolCommand, String> {
    let raw = Path::new(&spec.program);
    let program = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        base.join(raw)
    };
    if !is_executable(&program) {
        return Err(format!(
            "custom-provider: program nicht ausfuehrbar: {}",
            program.display()
        ));
    }
    let mut cmd = ToolCommand::with_args(program, spec.args.clone());
    cmd.rewrite_target = spec.rewrite_target;
    cmd.drop_target = spec.drop_target;
    Ok(cmd)
}

fn load_plugin(name: &str, toolchain_dir: Option<&Path>) -> Result<Provider, String> {
    let path = find_plugin_file(name, toolchain_dir)
        .ok_or_else(|| format!("plugin '{name}': manifest nicht gefunden"))?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let m: CustomManifest =
        serde_json::from_str(&text).map_err(|e| format!("plugin '{name}' json: {e}"))?;
    if m.schema != 1 {
        return Err(format!("plugin '{name}': schema {} nicht unterstuetzt", m.schema));
    }
    if !m.kind.is_empty() && m.kind != "custom" {
        return Err(format!(
            "plugin '{name}': kind '{}' nicht unterstuetzt (erwartet custom)",
            m.kind
        ));
    }
    if !m.hosts.is_empty() && !m.hosts.iter().any(|h| h == host_key()) {
        return Err(format!(
            "plugin '{name}': host '{}' nicht freigegeben (hosts: {})",
            host_key(),
            m.hosts.join(", ")
        ));
    }
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let cc = resolve_custom_cmd(&m.cc, base)?;
    let ar = resolve_custom_cmd(&m.ar, base)?;
    let zig = match &m.zig {
        Some(z) => Some(resolve_custom_cmd(z, base)?),
        None => None,
    };
    let targets = if m.targets.is_empty() {
        KNOWN_TARGETS.iter().map(|s| s.to_string()).collect()
    } else {
        m.targets
    };
    Ok(Provider {
        kind: ProviderKind::Custom,
        name: if m.name.is_empty() {
            name.to_string()
        } else {
            m.name
        },
        version: m.version,
        host: host_key().to_string(),
        source: ProviderSource::Plugin,
        root: Some(base.to_path_buf()),
        cc,
        ar,
        zig,
        targets,
        license: if m.license.is_empty() {
            String::from("custom")
        } else {
            m.license
        },
    })
}

pub fn target_supported(p: &Provider, target: &str) -> bool {
    p.targets.iter().any(|t| t == target)
}
