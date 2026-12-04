mod config;
mod error;

pub use config::{
    BackendKind, BuildOptions, GlueMode, ManifestFile, Overrides, default_glue_name,
    manifest_from_toml, profile_debug_assertions, read_crate_name, read_crate_name_opt,
    read_target_name_opt,
};
pub use error::{Error, Result};
pub use zipio::Project;

pub struct CompileOutput {
    pub wasm: Vec<u8>,
    pub glue_js: String,
    pub types_ts: String,
    pub demo_html: String,
    pub extras: Vec<(String, String)>,
}

pub trait CompileBackend {
    fn build(&self, project: &Project, opts: &BuildOptions) -> Result<CompileOutput>;
}
