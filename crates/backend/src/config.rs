use serde::Deserialize;

use crate::{Error, Result};

pub const DEFAULT_TARGET: &str = "wasm32-unknown-unknown";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    Native,
    #[serde(alias = "wasmrustwasm")]
    WasmRustWasm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GlueMode {
    Bindgen,
    Minimal,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestFile {
    pub glue: Option<GlueSection>,
    pub build: Option<BuildSection>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlueSection {
    pub mode: Option<GlueMode>,
    pub name: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildSection {
    pub target: Option<String>,
    pub release: Option<bool>,
    pub backend: Option<BackendKind>,
}

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub crate_name: String,
    pub target: String,
    pub release: bool,
    pub backend: BackendKind,
    pub glue_mode: GlueMode,
    pub glue_name: String,
    pub features: Vec<String>,
}

pub fn manifest_from_toml(src: &str) -> Result<ManifestFile> {
    toml::from_str(src).map_err(|e| Error::Manifest(format!("wasmrustwasm.toml: {e}")))
}

pub fn read_crate_name(cargo_toml: &str) -> Result<String> {
    read_crate_name_opt(cargo_toml)?
        .ok_or_else(|| Error::Manifest("Cargo.toml: package.name fehlt".to_string()))
}

pub fn read_crate_name_opt(cargo_toml: &str) -> Result<Option<String>> {
    let table: toml::Table =
        toml::from_str(cargo_toml).map_err(|e| Error::Manifest(format!("Cargo.toml: {e}")))?;
    Ok(table
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .map(str::to_string))
}

pub fn read_target_name_opt(cargo_toml: &str, has_lib: bool, has_main: bool) -> Result<Option<String>> {
    let table: toml::Table =
        toml::from_str(cargo_toml).map_err(|e| Error::Manifest(format!("Cargo.toml: {e}")))?;
    if has_lib {
        if let Some(n) = table
            .get("lib")
            .and_then(|l| l.get("name"))
            .and_then(|n| n.as_str())
        {
            return Ok(Some(n.to_string()));
        }
    }
    if has_main && !has_lib {
        if let Some(arr) = table.get("bin").and_then(|b| b.as_array()) {
            for it in arr.iter() {
                if let Some(n) = it.get("name").and_then(|n| n.as_str()) {
                    return Ok(Some(n.to_string()));
                }
            }
        }
    }
    Ok(None)
}

pub fn profile_debug_assertions(cargo_toml: &str, release: bool) -> Result<bool> {
    let table: toml::Table =
        toml::from_str(cargo_toml).map_err(|e| Error::Manifest(format!("Cargo.toml: {e}")))?;
    let prof: &str = if release { "release" } else { "dev" };
    let mut val: bool = !release;
    if let Some(v) = table
        .get("profile")
        .and_then(|p| p.get(prof))
        .and_then(|p| p.get("debug-assertions"))
        .and_then(|v| v.as_bool())
    {
        val = v;
    }
    Ok(val)
}

pub fn default_glue_name(crate_name: &str) -> String {
    crate_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn validate_glue_name(name: &str) -> Result<String> {
    if name.is_empty() {
        return Err(Error::Manifest("glue-name darf nicht leer sein".to_string()));
    }
    if name.len() > 128 {
        return Err(Error::Manifest(
            "glue-name ist zu lang (max. 128 zeichen)".to_string(),
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(Error::Manifest(format!(
            "glue-name '{name}' ist ungültig: nur A-Z, a-z, 0-9, '-' und '_' erlaubt (kein pfad)"
        )));
    }
    Ok(name.to_string())
}

impl BuildOptions {
    pub fn from_manifest(
        cargo_name: &str,
        manifest: &ManifestFile,
        overrides: &Overrides,
    ) -> Result<Self> {
        let glue = manifest.glue.clone().unwrap_or_default();
        let build = manifest.build.clone().unwrap_or_default();
        let target = overrides
            .target
            .clone()
            .or(build.target)
            .unwrap_or_else(|| DEFAULT_TARGET.to_string());
        let backend = overrides
            .backend
            .or(build.backend)
            .unwrap_or(BackendKind::WasmRustWasm);
        let glue_mode = match overrides.glue_mode.or(glue.mode) {
            Some(m) => m,
            None => {
                if backend == BackendKind::WasmRustWasm {
                    GlueMode::Minimal
                } else {
                    GlueMode::Bindgen
                }
            }
        };
        let release = overrides.release.unwrap_or(build.release.unwrap_or(true));
        let raw_glue_name = glue.name.unwrap_or_else(|| default_glue_name(cargo_name));
        let glue_name = validate_glue_name(&raw_glue_name)?;
        Ok(Self {
            crate_name: cargo_name.to_string(),
            target,
            release,
            backend,
            glue_mode,
            glue_name,
            features: overrides.features.clone(),
        })
    }
}

#[derive(Debug, Default, Clone)]
pub struct Overrides {
    pub glue_mode: Option<GlueMode>,
    pub target: Option<String>,
    pub release: Option<bool>,
    pub backend: Option<BackendKind>,
    pub features: Vec<String>,
    pub name: Option<String>,
    pub allow_unsupported: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_wasmrustwasm_minimal() {
        let opts = BuildOptions::from_manifest(
            "demo",
            &ManifestFile::default(),
            &Overrides::default(),
        )
        .expect("opts");
        assert_eq!(opts.backend, BackendKind::WasmRustWasm);
        assert_eq!(opts.glue_mode, GlueMode::Minimal);
    }

    #[test]
    fn native_defaults_to_bindgen() {
        let mut ov = Overrides::default();
        ov.backend = Some(BackendKind::Native);
        let opts = BuildOptions::from_manifest("demo", &ManifestFile::default(), &ov).expect("opts");
        assert_eq!(opts.backend, BackendKind::Native);
        assert_eq!(opts.glue_mode, GlueMode::Bindgen);
    }

    #[test]
    fn explicit_glue_mode_wins() {
        let mut ov = Overrides::default();
        ov.glue_mode = Some(GlueMode::Minimal);
        let opts = BuildOptions::from_manifest("demo", &ManifestFile::default(), &ov).expect("opts");
        assert_eq!(opts.backend, BackendKind::WasmRustWasm);
        assert_eq!(opts.glue_mode, GlueMode::Minimal);
    }

    #[test]
    fn glue_name_accepts_identifier() {
        let m = ManifestFile {
            glue: Some(GlueSection {
                mode: None,
                name: Some("demo-2_x".to_string()),
            }),
            build: None,
        };
        let opts =
            BuildOptions::from_manifest("demo", &m, &Overrides::default()).expect("opts");
        assert_eq!(opts.glue_name, "demo-2_x");
    }

    #[test]
    fn glue_name_rejects_path_and_injection() {
        for bad in ["../escape", "/abs/escape", "a/b", "safe\nalert(1)", "<script>"] {
            let m = ManifestFile {
                glue: Some(GlueSection {
                    mode: None,
                    name: Some(bad.to_string()),
                }),
                build: None,
            };
            let err = BuildOptions::from_manifest("demo", &m, &Overrides::default())
                .expect_err("glue-name muss abgelehnt werden");
            assert!(format!("{err}").contains("glue-name"));
        }
    }
}
