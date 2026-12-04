use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::manifest::{host_key, ArchiveEntry, ToolchainManifest};
use super::sha256::sha256_file;

const MAX_ENTRIES: usize = 100_000;
const MAX_UNCOMPRESSED: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolchainMeta {
    pub schema: u32,
    pub kind: String,
    pub version: String,
    pub host: String,
    pub binary: String,
    pub license: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct InstalledTool {
    pub kind: String,
    pub version: String,
    pub host: String,
    pub root: PathBuf,
    pub binary: String,
    pub license: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone)]
pub struct Cache {
    pub root: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    pub from_file: Option<PathBuf>,
    pub offline: bool,
    pub force: bool,
}

impl Cache {
    pub fn new(root: PathBuf) -> Cache {
        Cache { root }
    }

    pub fn default_root() -> Result<PathBuf, String> {
        if let Some(v) = std::env::var_os("WASMRUST_TOOLCHAIN_CACHE") {
            if !v.is_empty() {
                return Ok(PathBuf::from(v));
            }
        }
        if let Some(v) = std::env::var_os("WASMRUST_TOOLCHAIN_DIR") {
            if !v.is_empty() {
                return Ok(PathBuf::from(v));
            }
        }
        let project = PathBuf::from(".wasmrust").join("toolchains");
        if project.is_dir() {
            return Ok(project);
        }
        if let Some(v) = std::env::var_os("XDG_CACHE_HOME") {
            return Ok(PathBuf::from(v).join("wasmrustwasm").join("toolchains"));
        }
        if let Some(v) = std::env::var_os("LOCALAPPDATA") {
            return Ok(PathBuf::from(v).join("wasmrustwasm").join("toolchains"));
        }
        if let Some(v) = std::env::var_os("HOME") {
            return Ok(PathBuf::from(v)
                .join(".cache")
                .join("wasmrustwasm")
                .join("toolchains"));
        }
        Err(String::from(
            "kein cache-verzeichnis (--cache-dir oder WASMRUST_TOOLCHAIN_CACHE setzen)",
        ))
    }

    pub fn install_dir(&self, kind: &str, version: &str, host: &str) -> PathBuf {
        self.root
            .join(format!("{kind}-{version}"))
            .join(host)
    }

    pub fn downloads_dir(&self) -> PathBuf {
        self.root.join("downloads")
    }

    pub fn meta_path(dir: &Path) -> PathBuf {
        dir.join(".wasmrust-toolchain.json")
    }

    pub fn list(&self) -> Vec<InstalledTool> {
        let mut out: Vec<InstalledTool> = Vec::new();
        let rd = match std::fs::read_dir(&self.root) {
            Ok(v) => v,
            Err(_) => return out,
        };
        for e in rd.flatten() {
            let base = e.path();
            if !base.is_dir() {
                continue;
            }
            let mut dirs: Vec<PathBuf> = Vec::new();
            if Cache::meta_path(&base).is_file() {
                dirs.push(base.clone());
            } else if let Ok(inner) = std::fs::read_dir(&base) {
                for h in inner.flatten() {
                    if h.path().is_dir() {
                        dirs.push(h.path());
                    }
                }
            }
            for dir in dirs {
                let meta_path = Cache::meta_path(&dir);
                let text = match std::fs::read_to_string(&meta_path) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                let meta: ToolchainMeta = match serde_json::from_str(&text) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if meta.schema != 1 {
                    continue;
                }
                let bin = dir.join(&meta.binary);
                if !bin.is_file() {
                    continue;
                }
                out.push(InstalledTool {
                    kind: meta.kind,
                    version: meta.version,
                    host: meta.host,
                    root: dir,
                    binary: meta.binary,
                    license: meta.license,
                    url: meta.url,
                    sha256: meta.sha256,
                    bytes: meta.bytes,
                });
            }
        }
        out.sort_by(|a, b| {
            (a.kind.as_str(), a.version.as_str(), a.host.as_str()).cmp(&(
                b.kind.as_str(),
                b.version.as_str(),
                b.host.as_str(),
            ))
        });
        out
    }

    pub fn installed(&self, kind: &str, version: &str, host: &str) -> Option<InstalledTool> {
        self.list()
            .into_iter()
            .find(|t| t.kind == kind && t.version == version && t.host == host)
    }

    pub fn install(
        &self,
        manifest: &ToolchainManifest,
        archive: &ArchiveEntry,
        options: &InstallOptions,
    ) -> Result<InstalledTool, String> {
        let host = host_key();
        if host == "unknown" {
            return Err(String::from("host-plattform nicht unterstuetzt"));
        }
        let final_dir = self.install_dir(&manifest.kind, &manifest.version, host);
        if final_dir.join(&archive.binary).is_file() && !options.force {
            return self
                .installed(&manifest.kind, &manifest.version, host)
                .ok_or_else(|| String::from("installation vorhanden, aber metadaten defekt (--force)"));
        }
        std::fs::create_dir_all(&self.root)
            .map_err(|e| format!("{}: {e}", self.root.display()))?;
        let archive_path = self.ensure_archive(manifest, archive, options)?;
        verify_archive(&archive_path, archive)?;
        let tmp = self
            .root
            .join(format!(".tmp-{}-{}-{}", manifest.kind, manifest.version, std::process::id()));
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        }
        std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let extracted = if archive.archive == "zip" {
            extract_zip(&archive_path, &tmp, archive.strip_components)
        } else {
            extract_tar_xz(&archive_path, &tmp, archive.strip_components)
        };
        if let Err(e) = extracted {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
        if let Err(e) = validate_tree(&tmp, archive.bytes) {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
        let bin = tmp.join(&archive.binary);
        if !bin.is_file() {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(format!(
                "toolchain-archiv enthaelt '{}' nicht (binary im manifest falsch?)",
                archive.binary
            ));
        }
        if final_dir.exists() {
            std::fs::remove_dir_all(&final_dir)
                .map_err(|e| format!("{}: {e}", final_dir.display()))?;
        }
        if let Some(parent) = final_dir.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::rename(&tmp, &final_dir).map_err(|e| {
            format!(
                "installation verschieben {} -> {}: {e}",
                tmp.display(),
                final_dir.display()
            )
        })?;
        let meta = ToolchainMeta {
            schema: 1,
            kind: manifest.kind.clone(),
            version: manifest.version.clone(),
            host: host.to_string(),
            binary: archive.binary.clone(),
            license: manifest.license.clone(),
            url: archive.url.clone(),
            sha256: archive.sha256.to_lowercase(),
            bytes: archive.bytes,
            source: if options.from_file.is_some() {
                String::from("from-file")
            } else {
                String::from("download")
            },
        };
        let meta_path = Cache::meta_path(&final_dir);
        std::fs::write(
            &meta_path,
            serde_json::to_string_pretty(&meta).map_err(|e| format!("meta json: {e}"))? + "\n",
        )
        .map_err(|e| format!("{}: {e}", meta_path.display()))?;
        Ok(InstalledTool {
            kind: meta.kind,
            version: meta.version,
            host: meta.host,
            root: final_dir,
            binary: meta.binary,
            license: meta.license,
            url: meta.url,
            sha256: meta.sha256,
            bytes: meta.bytes,
        })
    }

    fn ensure_archive(
        &self,
        manifest: &ToolchainManifest,
        archive: &ArchiveEntry,
        options: &InstallOptions,
    ) -> Result<PathBuf, String> {
        if let Some(src) = options.from_file.as_ref() {
            if !src.is_file() {
                return Err(format!("--from-file: {} fehlt", src.display()));
            }
            return Ok(src.clone());
        }
        std::fs::create_dir_all(self.downloads_dir())
            .map_err(|e| format!("{}: {e}", self.downloads_dir().display()))?;
        let ext = if archive.archive == "zip" { "zip" } else { "tar.xz" };
        let cached = self
            .downloads_dir()
            .join(format!("{}.{}", archive.sha256.to_lowercase(), ext));
        if cached.is_file() {
            return Ok(cached);
        }
        if options.offline {
            return Err(format!(
                "offline: archiv fuer {} {} ({}) fehlt im cache ({})",
                manifest.kind,
                manifest.version,
                host_key(),
                cached.display()
            ));
        }
        let part = cached.with_extension("part");
        let _ = std::fs::remove_file(&part);
        if let Some(local) = archive.url.strip_prefix("file://") {
            std::fs::copy(local, &part).map_err(|e| format!("file-url {}: {e}", archive.url))?;
        } else if archive.url.starts_with("https://") {
            let curl = super::provider::find_program(&["curl", "curl.exe"])
                .ok_or_else(|| String::from("download braucht curl im PATH (oder --from-file/--offline)"))?;
            let out = std::process::Command::new(curl)
                .arg("--fail")
                .arg("--location")
                .arg("--silent")
                .arg("--show-error")
                .arg("--retry")
                .arg("2")
                .arg("--connect-timeout")
                .arg("20")
                .arg("--max-time")
                .arg("900")
                .arg("--max-filesize")
                .arg("536870912")
                .arg("--output")
                .arg(&part)
                .arg(&archive.url)
                .output()
                .map_err(|e| format!("curl starten: {e}"))?;
            if !out.status.success() {
                let _ = std::fs::remove_file(&part);
                return Err(format!(
                    "download {}: {}",
                    archive.url,
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
        } else {
            return Err(format!("download-url nicht unterstuetzt: {}", archive.url));
        }
        verify_archive(&part, archive)?;
        std::fs::rename(&part, &cached).map_err(|e| format!("{}: {e}", cached.display()))?;
        Ok(cached)
    }
}

pub fn verify_archive(path: &Path, entry: &ArchiveEntry) -> Result<(), String> {
    let (sha, bytes) = sha256_file(path)?;
    if bytes != entry.bytes {
        return Err(format!(
            "archiv-groesse falsch: {} bytes, manifest erwartet {} ({})",
            bytes,
            entry.bytes,
            path.display()
        ));
    }
    if sha != entry.sha256.to_lowercase() {
        return Err(format!(
            "sha256 falsch fuer {}: erhalten {}, manifest {}",
            path.display(),
            sha,
            entry.sha256.to_lowercase()
        ));
    }
    Ok(())
}

fn components(name: &str) -> Result<Vec<String>, String> {
    if name.contains('\u{0}') || name.contains('\\') || name.starts_with('/') {
        return Err(format!("archiv-name ungueltig: {name}"));
    }
    let mut out: Vec<String> = Vec::new();
    for part in name.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(format!("archiv-name mit '..' abgelehnt: {name}"));
        }
        if part.contains(':') {
            return Err(format!("archiv-name mit laufwerkspfad abgelehnt: {name}"));
        }
        out.push(part.to_string());
    }
    Ok(out)
}

fn strip_components(name: &str, strip: usize) -> Result<Option<PathBuf>, String> {
    let parts = components(name)?;
    if parts.len() <= strip {
        return Ok(None);
    }
    let mut p = PathBuf::new();
    for part in parts.iter().skip(strip) {
        p.push(part);
    }
    Ok(Some(p))
}

fn safe_target(root: &Path, rel: &Path) -> Result<PathBuf, String> {
    let target = root.join(rel);
    if target.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(format!("archiv-ziel unsicher: {}", rel.display()));
    }
    Ok(target)
}

fn extract_zip(path: &Path, dest: &Path, strip: usize) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("zip {}: {e}", path.display()))?;
    if archive.len() > MAX_ENTRIES {
        return Err(format!("zip: zu viele eintraege ({})", archive.len()));
    }
    let mut total: u64 = 0;
    for i in 0..archive.len() {
        let mut ent = archive
            .by_index(i)
            .map_err(|e| format!("zip eintrag {i}: {e}"))?;
        let name = ent
            .name()
            .map_err(|e| format!("zip eintrag {i}: name: {e}"))?
            .to_string();
        let rel = match strip_components(&name, strip)? {
            Some(p) => p,
            None => continue,
        };
        if let Some(mode) = ent.unix_mode() {
            if mode & 0o170000 == 0o120000 {
                return Err(format!("zip: symlink abgelehnt: {name}"));
            }
        }
        total = total.saturating_add(ent.size());
        if total > MAX_UNCOMPRESSED {
            return Err(String::from("zip: entpackte groesse zu gross"));
        }
        let target = safe_target(dest, &rel)?;
        if ent.is_dir() || name.ends_with('/') {
            std::fs::create_dir_all(&target)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut out =
            std::fs::File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        std::io::copy(&mut ent, &mut out)
            .map_err(|e| format!("{} schreiben: {e}", target.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = ent.unix_mode() {
                let _ = std::fs::set_permissions(
                    &target,
                    std::fs::Permissions::from_mode(mode & 0o777),
                );
            }
        }
    }
    Ok(())
}

fn extract_tar_xz(path: &Path, dest: &Path, strip: usize) -> Result<(), String> {
    let tar = super::provider::find_program(&["tar", "tar.exe"])
        .ok_or_else(|| String::from("tar.xz-entpacken braucht tar im PATH"))?;
    let list = std::process::Command::new(&tar)
        .arg("-tJf")
        .arg(path)
        .output()
        .map_err(|e| format!("tar listen: {e}"))?;
    if !list.status.success() {
        return Err(format!(
            "tar.listen fehlgeschlagen: {}",
            String::from_utf8_lossy(&list.stderr).trim()
        ));
    }
    let mut entries = 0usize;
    for line in String::from_utf8_lossy(&list.stdout).lines() {
        if line.trim().is_empty() {
            continue;
        }
        entries += 1;
        if entries > MAX_ENTRIES {
            return Err(String::from("tar: zu viele eintraege"));
        }
        if strip_components(line.trim(), strip)?.is_none() && strip > 0 {
            continue;
        }
    }
    let out = std::process::Command::new(&tar)
        .arg("-xJf")
        .arg(path)
        .arg("-C")
        .arg(dest)
        .arg("--strip-components")
        .arg(strip.to_string())
        .output()
        .map_err(|e| format!("tar entpacken: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "tar.entpacken fehlgeschlagen: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn validate_tree(root: &Path, archive_bytes: u64) -> Result<(), String> {
    let mut stack = vec![root.to_path_buf()];
    let mut total: u64 = 0;
    let mut count = 0usize;
    while let Some(dir) = stack.pop() {
        let rd = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for e in rd.flatten() {
            count += 1;
            if count > MAX_ENTRIES {
                return Err(String::from("entpackter baum zu gross"));
            }
            let p = e.path();
            let md = std::fs::symlink_metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            if md.file_type().is_symlink() {
                return Err(format!("symlink im archiv abgelehnt: {}", p.display()));
            }
            if md.is_dir() {
                stack.push(p);
            } else if md.is_file() {
                total = total.saturating_add(md.len());
                let cap = archive_bytes.saturating_mul(4).saturating_add(64 * 1024 * 1024);
                if total > cap.max(MAX_UNCOMPRESSED / 4) {
                    return Err(String::from("entpackte groesse unplausibel"));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archiv_namen_werden_geprueft() {
        assert!(components("a/b").unwrap().len() == 2);
        assert!(components("../evil").is_err());
        assert!(components("/abs").is_err());
        assert!(components("c:\\evil").is_err());
        assert!(strip_components("root/zig", 1).unwrap().unwrap() == PathBuf::from("zig"));
        assert!(strip_components("root", 1).unwrap().is_none());
    }
}
