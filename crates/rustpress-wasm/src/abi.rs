/// WASM plugin ABI (v1)
///
/// A plugin module must export:
/// - `memory`
/// - `alloc(len: i32) -> i32`                      : allocates guest buffer
/// - `dealloc(ptr: i32, len: i32)`                 : frees guest buffer (optional but recommended)
/// - `plugin_name() -> i32`                        : ptr to utf8 name (len-prefixed not required; see below)
/// - `plugin_name_len() -> i32`                    : name length
/// - `on_filter(ptr: i32, len: i32) -> i64`         : returns (ptr<<32 | len) of output string
///
/// The host passes UTF-8 input and expects UTF-8 output. Memory is sandboxed by Wasmtime.
/// No WASI required for this minimal ABI; WASI can be enabled per-plugin later.
pub const EXPORT_MEMORY: &str = "memory";
pub const EXPORT_ALLOC: &str = "alloc";
pub const EXPORT_DEALLOC: &str = "dealloc";
pub const EXPORT_PLUGIN_NAME: &str = "plugin_name";
pub const EXPORT_PLUGIN_NAME_LEN: &str = "plugin_name_len";
pub const EXPORT_ON_FILTER: &str = "on_filter";

pub fn pack_ptr_len(ptr: i32, len: i32) -> i64 {
    ((ptr as i64) << 32) | ((len as i64) & 0xffff_ffff)
}

pub fn unpack_ptr_len(v: i64) -> (i32, i32) {
    let ptr = (v >> 32) as i32;
    let len = (v & 0xffff_ffff) as i32;
    (ptr, len)
}
