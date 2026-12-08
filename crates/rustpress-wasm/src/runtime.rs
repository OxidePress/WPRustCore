use std::path::{Path, PathBuf};
use std::sync::Arc;

use tracing::{info, warn};
use wasmtime::{Engine, Instance, Linker, Module, Store, TypedFunc};

use crate::abi;
use crate::error::PluginError;

#[derive(Debug, Clone)]
pub struct PluginManifest {
    pub name: String,
    pub path: PathBuf,
}

struct HostState;

pub struct WasmPlugin {
    pub name: String,
    store: Store<HostState>,
    instance: Instance,
    alloc: TypedFunc<i32, i32>,
    on_filter: TypedFunc<(i32, i32), i64>,
}

impl WasmPlugin {
    pub fn load(engine: &Engine, path: impl AsRef<Path>) -> Result<Self, PluginError> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| PluginError::Io {
            path: path.display().to_string(),
            source,
        })?;
        Self::load_bytes(engine, &bytes, &path.display().to_string())
    }

    pub fn load_bytes(engine: &Engine, bytes: &[u8], name_hint: &str) -> Result<Self, PluginError> {
        let module = Module::new(engine, bytes)?;
        let linker = Linker::<HostState>::new(engine);
        let mut store = Store::new(engine, HostState);
        let instance = linker.instantiate(&mut store, &module)?;

        let _memory = instance
            .get_memory(&mut store, abi::EXPORT_MEMORY)
            .ok_or_else(|| PluginError::MissingExport {
                name: name_hint.to_string(),
                export: abi::EXPORT_MEMORY,
            })?;

        let alloc = instance
            .get_typed_func::<i32, i32>(&mut store, abi::EXPORT_ALLOC)
            .map_err(|_| PluginError::MissingExport {
                name: name_hint.to_string(),
                export: abi::EXPORT_ALLOC,
            })?;
        let on_filter = instance
            .get_typed_func::<(i32, i32), i64>(&mut store, abi::EXPORT_ON_FILTER)
            .map_err(|_| PluginError::MissingExport {
                name: name_hint.to_string(),
                export: abi::EXPORT_ON_FILTER,
            })?;

        let name = read_plugin_name(&mut store, &instance, name_hint)
            .unwrap_or_else(|_| name_hint.to_string());

        info!(plugin = %name, "wasm plugin loaded");
        Ok(Self {
            name,
            store,
            instance,
            alloc,
            on_filter,
        })
    }

    pub fn apply_filter(&mut self, hook: &str, input: &str) -> Result<String, PluginError> {
        let _ = hook;
        let bytes = input.as_bytes();
        let len = i32::try_from(bytes.len()).map_err(|_| PluginError::Execution {
            name: self.name.clone(),
            message: "input too large".to_string(),
        })?;

        let ptr = self
            .alloc
            .call(&mut self.store, len)
            .map_err(|e| PluginError::Execution {
                name: self.name.clone(),
                message: e.to_string(),
            })?;
        let memory =
            self.instance
                .get_memory(&mut self.store, abi::EXPORT_MEMORY)
                .ok_or_else(|| PluginError::MissingExport {
                    name: self.name.clone(),
                    export: abi::EXPORT_MEMORY,
                })?;
        memory
            .write(&mut self.store, ptr as usize, bytes)
            .map_err(|_| PluginError::MemoryBounds {
                name: self.name.clone(),
            })?;

        let packed = self
            .on_filter
            .call(&mut self.store, (ptr, len))
            .map_err(|e| PluginError::Execution {
                name: self.name.clone(),
                message: e.to_string(),
            })?;
        let (out_ptr, out_len) = abi::unpack_ptr_len(packed);
        if out_ptr < 0 || out_len < 0 {
            return Err(PluginError::MemoryBounds {
                name: self.name.clone(),
            });
        }
        let mut out = vec![0u8; out_len as usize];
        memory
            .read(&self.store, out_ptr as usize, &mut out)
            .map_err(|_| PluginError::MemoryBounds {
                name: self.name.clone(),
            })?;

        // Best-effort dealloc. Avoid double-free when plugin returns the same buffer.
        if let Ok(dealloc) = self
            .instance
            .get_typed_func::<(i32, i32), ()>(&mut self.store, abi::EXPORT_DEALLOC)
        {
            let _ = dealloc.call(&mut self.store, (ptr, len));
            if out_ptr != ptr || out_len != len {
                let _ = dealloc.call(&mut self.store, (out_ptr, out_len));
            }
        }

        String::from_utf8(out).map_err(|_| PluginError::InvalidUtf8 {
            name: self.name.clone(),
        })
    }
}

fn read_plugin_name(
    store: &mut Store<HostState>,
    instance: &Instance,
    name_hint: &str,
) -> Result<String, PluginError> {
    let memory = instance
        .get_memory(&mut *store, abi::EXPORT_MEMORY)
        .ok_or_else(|| PluginError::MissingExport {
            name: name_hint.to_string(),
            export: abi::EXPORT_MEMORY,
        })?;
    let name_ptr_fn = instance
        .get_typed_func::<(), i32>(&mut *store, abi::EXPORT_PLUGIN_NAME)
        .map_err(|_| PluginError::MissingExport {
            name: name_hint.to_string(),
            export: abi::EXPORT_PLUGIN_NAME,
        })?;
    let name_len_fn = instance
        .get_typed_func::<(), i32>(&mut *store, abi::EXPORT_PLUGIN_NAME_LEN)
        .map_err(|_| PluginError::MissingExport {
            name: name_hint.to_string(),
            export: abi::EXPORT_PLUGIN_NAME_LEN,
        })?;
    let ptr = name_ptr_fn
        .call(&mut *store, ())
        .map_err(wasmtime::Error::from)?;
    let len = name_len_fn
        .call(&mut *store, ())
        .map_err(wasmtime::Error::from)?;
    if ptr < 0 || len < 0 {
        return Err(PluginError::MemoryBounds {
            name: name_hint.to_string(),
        });
    }
    let mut buf = vec![0u8; len as usize];
    memory.read(&*store, ptr as usize, &mut buf).map_err(|_| {
        PluginError::MemoryBounds {
            name: name_hint.to_string(),
        }
    })?;
    String::from_utf8(buf).map_err(|_| PluginError::InvalidUtf8 {
        name: name_hint.to_string(),
    })
}

#[derive(Clone)]
pub struct PluginRuntime {
    engine: Engine,
    plugins: Arc<Vec<std::sync::Mutex<WasmPlugin>>>,
}

impl PluginRuntime {
    pub fn new() -> Result<Self, PluginError> {
        let mut config = wasmtime::Config::new();
        config.cranelift_opt_level(wasmtime::OptLevel::Speed);
        let engine = Engine::new(&config)?;
        Ok(Self {
            engine,
            plugins: Arc::new(Vec::new()),
        })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, PluginError> {
        let mut runtime = Self::new()?;
        let dir = dir.as_ref();
        if !dir.exists() {
            return Ok(runtime);
        }
        let mut plugins = Vec::new();
        for entry in std::fs::read_dir(dir).map_err(|source| PluginError::Io {
            path: dir.display().to_string(),
            source,
        })? {
            let entry = entry.map_err(|source| PluginError::Io {
                path: dir.display().to_string(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("wasm") {
                match WasmPlugin::load(&runtime.engine, &path) {
                    Ok(plugin) => plugins.push(std::sync::Mutex::new(plugin)),
                    Err(err) => {
                        warn!(path = %path.display(), error = %err, "skipping invalid wasm plugin")
                    }
                }
            }
        }
        runtime.plugins = Arc::new(plugins);
        Ok(runtime)
    }

    pub fn plugin_names(&self) -> Vec<String> {
        self.plugins
            .iter()
            .filter_map(|p| p.lock().ok().map(|g| g.name.clone()))
            .collect()
    }

    /// Applies all loaded plugins as a filter pipeline over the input string.
    /// Plugin failures are isolated: the previous value is kept.
    pub fn apply_filter_chain(&self, hook: &str, mut value: String) -> String {
        for plugin in self.plugins.iter() {
            let mut guard = match plugin.lock() {
                Ok(g) => g,
                Err(_) => continue,
            };
            match guard.apply_filter(hook, &value) {
                Ok(next) => value = next,
                Err(err) => {
                    warn!(hook = hook, plugin = %guard.name, error = %err, "plugin filter failed; keeping previous value")
                }
            }
        }
        value
    }

    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_round_trip() {
        let packed = abi::pack_ptr_len(1024, 55);
        let (ptr, len) = abi::unpack_ptr_len(packed);
        assert_eq!(ptr, 1024);
        assert_eq!(len, 55);
    }
}
