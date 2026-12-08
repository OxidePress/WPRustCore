use thiserror::Error;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("failed to read plugin {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("wasmtime error: {0}")]
    Wasmtime(#[from] wasmtime::Error),

    #[error("plugin `{name}` missing required export `{export}`")]
    MissingExport { name: String, export: &'static str },

    #[error("plugin `{name}` returned invalid utf-8")]
    InvalidUtf8 { name: String },

    #[error("plugin `{name}` pointer/length out of bounds")]
    MemoryBounds { name: String },

    #[error("plugin `{name}` execution failed: {message}")]
    Execution { name: String, message: String },
}
