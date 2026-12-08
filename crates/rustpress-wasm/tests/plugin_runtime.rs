use rustpress_wasm::{PluginRuntime, WasmPlugin};

fn make_uppercase_plugin_wat() -> String {
    r#"
    (module
      (memory (export "memory") 1)
      (global $heap (mut i32) (i32.const 1024))
      (data (i32.const 0) "upper")

      (func (export "plugin_name") (result i32)
        i32.const 0)
      (func (export "plugin_name_len") (result i32)
        i32.const 5)

      (func (export "alloc") (param $len i32) (result i32)
        (local $ptr i32)
        global.get $heap
        local.set $ptr
        global.get $heap
        local.get $len
        i32.add
        global.set $heap
        local.get $ptr)

      (func (export "dealloc") (param i32 i32))

      (func (export "on_filter") (param $ptr i32) (param $len i32) (result i64)
        (local $i i32)
        (local $c i32)
        (local $out i32)
        local.get $ptr
        call $copy_or_alloc
        local.set $out

        (block $break
          (loop $loop
            local.get $i
            local.get $len
            i32.ge_u
            br_if $break

            local.get $out
            local.get $i
            i32.add
            local.get $ptr
            local.get $i
            i32.add
            i32.load8_u
            local.set $c

            ;; uppercase a-z
            local.get $c
            i32.const 97
            i32.ge_u
            local.get $c
            i32.const 122
            i32.le_u
            i32.and
            (if
              (then
                local.get $out
                local.get $i
                i32.add
                local.get $c
                i32.const 32
                i32.sub
                i32.store8)
              (else
                local.get $out
                local.get $i
                i32.add
                local.get $c
                i32.store8))

            local.get $i
            i32.const 1
            i32.add
            local.set $i
            br $loop))

        ;; return (ptr<<32 | len)
        local.get $out
        i64.extend_i32_u
        i64.const 32
        i64.shl
        local.get $len
        i64.extend_i32_u
        i64.or)

      (func $copy_or_alloc (param $ptr i32) (result i32)
        ;; allocate a new output buffer same as input ptr location already provided;
        ;; simple strategy: use alloc(len) by passing len stored in global not available,
        ;; so we just reuse input ptr (in-place) for this demo plugin.
        local.get $ptr)
    )
    "#.to_string()
}

#[test]
fn loads_and_runs_wasm_filter_plugin() {
    let wat = make_uppercase_plugin_wat();
    let bytes = wat::parse_str(&wat).expect("wat compiles");
    let runtime = PluginRuntime::new().expect("runtime");
    let mut plugin = WasmPlugin::load_bytes(runtime.engine(), &bytes, "upper.wasm").expect("plugin loads");

    let out = plugin.apply_filter("the_title", "Hello wp").expect("runs");
    assert_eq!(out, "HELLO WP");
    assert_eq!(plugin.name, "upper");
}

#[test]
fn runtime_chain_keeps_value_on_empty_runtime() {
    let runtime = PluginRuntime::new().expect("runtime");
    let out = runtime.apply_filter_chain("the_title", "hello".to_string());
    assert_eq!(out, "hello");
}
