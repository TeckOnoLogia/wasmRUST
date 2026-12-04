use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const MANIFEST_SCHEMA: u32 = 1;
pub const MAX_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
pub struct ToolchainManifest {
    pub schema: u32,
    pub kind: String,
    pub version: String,
    pub license: String,
    pub homepage: Option<String>,
    pub upstream_index: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub urls: BTreeMap<String, ArchiveEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArchiveEntry {
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
    pub archive: String,
    #[serde(default)]
    pub strip_components: usize,
    pub root: Option<String>,
    pub binary: String,
}

impl ToolchainManifest {
    pub fn load_path(path: &Path) -> Result<ToolchainManifest, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("toolchain-manifest {}: {e}", path.display()))?;
        let m: ToolchainManifest =
            serde_json::from_str(&text).map_err(|e| format!("toolchain-manifest json: {e}"))?;
        m.validate()?;
        Ok(m)
    }

    pub fn embedded_zig() -> Result<ToolchainManifest, String> {
        let text = include_str!("../../../../toolchains/zig.json");
        let m: ToolchainManifest =
            serde_json::from_str(text).map_err(|e| format!("eingebettetes zig-manifest: {e}"))?;
        m.validate()?;
        Ok(m)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema != MANIFEST_SCHEMA {
            return Err(format!(
                "toolchain-manifest: schema {} nicht unterstuetzt (erwartet {MANIFEST_SCHEMA})",
                self.schema
            ));
        }
        if self.kind.is_empty() || self.version.is_empty() || self.license.is_empty() {
            return Err(String::from(
                "toolchain-manifest: kind/version/license duerfen nicht leer sein",
            ));
        }
        if !safe_token(&self.kind) || !safe_token(&self.version) {
            return Err(String::from(
                "toolchain-manifest: kind/version enthalten unsichere zeichen",
            ));
        }
        if self.urls.is_empty() {
            return Err(String::from("toolchain-manifest: keine host-eintraege"));
        }
        if self.targets.is_empty() {
            return Err(String::from("toolchain-manifest: keine ziel-triples"));
        }
        for (host, a) in self.urls.iter() {
            if host.is_empty() {
                return Err(String::from("toolchain-manifest: leerer host-key"));
            }
            if !a.url.starts_with("https://") && !a.url.starts_with("file://") {
                return Err(format!(
                    "toolchain-manifest: {host}: url muss https:// oder file:// sein"
                ));
            }
            if a.sha256.len() != 64 || !a.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("toolchain-manifest: {host}: sha256 ungueltig"));
            }
            if a.bytes == 0 || a.bytes > MAX_ARCHIVE_BYTES {
                return Err(format!(
                    "toolchain-manifest: {host}: bytes ausserhalb 1..={MAX_ARCHIVE_BYTES}"
                ));
            }
            if a.archive != "zip" && a.archive != "tar.xz" {
                return Err(format!(
                    "toolchain-manifest: {host}: archivtyp '{}' nicht unterstuetzt",
                    a.archive
                ));
            }
            if a.strip_components > 4 {
                return Err(format!(
                    "toolchain-manifest: {host}: strip_components zu gross ({})",
                    a.strip_components
                ));
            }
            if a.binary.is_empty()
                || a.binary.starts_with('/')
                || a.binary.contains('\\')
                || a.binary.split('/').any(|p| p == ".." || p.is_empty())
            {
                return Err(format!("toolchain-manifest: {host}: binary-pfad unsicher"));
            }
            if let Some(root) = a.root.as_ref() {
                if root.is_empty()
                    || root.starts_with('/')
                    || root.contains('\\')
                    || root.split('/').any(|p| p == ".." || p.is_empty())
                {
                    return Err(format!("toolchain-manifest: {host}: root-pfad unsicher"));
                }
            }
        }
        Ok(())
    }

    pub fn archive_for_host(&self, host: &str) -> Result<&ArchiveEntry, String> {
        self.urls.get(host).ok_or_else(|| {
            let mut hosts: Vec<&str> = self.urls.keys().map(|s| s.as_str()).collect();
            hosts.sort();
            format!(
                "toolchain '{}' {}: host '{}' nicht im manifest (verfuegbar: {})",
                self.kind,
                self.version,
                host,
                hosts.join(", ")
            )
        })
    }

    pub fn summary_json(&self, path: Option<&Path>) -> serde_json::Value {
        let hosts: serde_json::Map<String, serde_json::Value> = self
            .urls
            .iter()
            .map(|(h, a)| {
                (
                    h.clone(),
                    serde_json::json!({
                        "root": a.root,
                        "binary": a.binary,
                        "archive": a.archive,
                        "bytes": a.bytes,
                        "sha256": a.sha256,
                    }),
                )
            })
            .collect();
        serde_json::json!({
            "kind": self.kind,
            "version": self.version,
            "license": self.license,
            "schema": self.schema,
            "homepage": self.homepage,
            "upstreamIndex": self.upstream_index,
            "notes": self.notes,
            "path": path.map(|p| p.to_string_lossy().to_string()),
            "hosts": self.urls.keys().cloned().collect::<Vec<String>>(),
            "hostEntries": hosts,
            "targets": self.targets,
            "source": if path.is_some() { "file" } else { "embedded" },
        })
    }
}

fn safe_token(s: &str) -> bool {
    s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

pub fn host_key() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "darwin-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "darwin-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "windows-x86_64"
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        "windows-aarch64"
    } else {
        "unknown"
    }
}

pub fn find_manifest(kind: &str, explicit: Option<&str>, toolchain_dir: Option<&Path>) -> Result<(ToolchainManifest, Option<PathBuf>), String> {
    if let Some(p) = explicit {
        let path = PathBuf::from(p);
        return Ok((ToolchainManifest::load_path(&path)?, Some(path)));
    }
    if let Some(dir) = toolchain_dir {
        let p = dir.join(format!("{kind}.json"));
        if p.exists() {
            return Ok((ToolchainManifest::load_path(&p)?, Some(p)));
        }
    }
    if let Some(dir) = std::env::var_os("WASMRUST_TOOLCHAINS_DIR") {
        let p = PathBuf::from(dir).join(format!("{kind}.json"));
        if p.exists() {
            return Ok((ToolchainManifest::load_path(&p)?, Some(p)));
        }
    }
    let mut cur = std::env::current_dir().ok();
    let mut depth = 0;
    while let Some(dir) = cur {
        for rel in ["toolchains", ".wasmrust/toolchains"] {
            let p = dir.join(rel).join(format!("{kind}.json"));
            if p.exists() {
                return Ok((ToolchainManifest::load_path(&p)?, Some(p)));
            }
        }
        cur = dir.parent().map(|p| p.to_path_buf());
        depth += 1;
        if depth > 8 {
            break;
        }
    }
    if kind == "zig" {
        return Ok((ToolchainManifest::embedded_zig()?, None));
    }
    Err(format!(
        "toolchain-manifest fuer '{kind}' fehlt (--manifest <datei> oder toolchains/{kind}.json)"
    ))
}
