#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("werkzeug fehlgeschlagen: {command} ({code})\n{stderr}")]
    Tool {
        command: String,
        code: String,
        stderr: String,
    },
    #[error("manifest: {0}")]
    Manifest(String),
    #[error("compiler: {msg} (zeile {}, spalte {}, phase {phase})", .line, .col)]
    Compiler {
        msg: String,
        line: usize,
        col: usize,
        phase: String,
        len: usize,
    },
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;
