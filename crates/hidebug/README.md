# ohos-hidebug-binding

Use [HiDebug](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-hidebug) to inspect CPU usage, memory consumption and other runtime diagnostics from Rust.

This crate wraps `hidebug/hidebug.h` and `hidebug/hidebug_type.h` with `Result`-based error mapping, zeroed-telemetry failure checks, and RAII cleanup for native linked-list results. The raw FFI bindings remain accessible via `ohos_hidebug_binding::sys`.

## Install

```shell
cargo add ohos-hidebug-binding
```

Enable the `api-N` Cargo feature matching your application's minimum OpenHarmony API level (for example `api-14` for `graphics_memory`, `api-20` for `app_native_mem_info_with_cache`, or `api-21` for `graphics_memory_summary`).

The `api-26` alias enables `api-26.0.0`. Enable `api-26.0.1` only with SDK and runtime 26.0.1 or newer.

## Usage

```rust,no_run
use ohos_hidebug_binding::{
    app_memory_limit, app_native_mem_info, app_thread_cpu_usage, system_cpu_usage,
    system_mem_info,
};

let sys_mem = system_mem_info()?;
println!(
    "system total={} KiB, free={} KiB, available={} KiB",
    sys_mem.total_mem, sys_mem.free_mem, sys_mem.available_mem
);

let proc_mem = app_native_mem_info()?;
let limit = app_memory_limit()?;
let sys_cpu = system_cpu_usage()?;
let threads = app_thread_cpu_usage();
println!(
    "pss={} KiB, rss_limit={} KiB, sys_cpu={}, threads={}",
    proc_mem.pss,
    limit.rss_limit,
    sys_cpu,
    threads.len()
);
# Ok::<(), ohos_hidebug_binding::HiDebugError>(())
```

## Coverage

- **System & process memory (KiB)**:
  - `system_mem_info()` (`OH_HiDebug_GetSystemMemInfo`) -> `SystemMemInfo { total_mem, free_mem, available_mem }`; returns `Err(HiDebugError::SystemUnavailable(_))` when `total_mem == 0`.
  - `app_native_mem_info()` (`OH_HiDebug_GetAppNativeMemInfo`) and `#[cfg(feature = "api-20")] app_native_mem_info_with_cache(force_refresh)` (`OH_HiDebug_GetAppNativeMemInfoWithCache`) -> `NativeMemInfo`.
  - `app_memory_limit()` (`OH_HiDebug_GetAppMemoryLimit`) -> `MemoryLimit { rss_limit, vss_limit }`.
  - `#[cfg(feature = "api-14")] graphics_memory()` (`OH_HiDebug_GetGraphicsMemory`) and `#[cfg(feature = "api-21")] graphics_memory_summary(interval_secs)` (`OH_HiDebug_GetGraphicsMemorySummary`).
- **CPU diagnostics**:
  - `system_cpu_usage()` (`OH_HiDebug_GetSystemCpuUsage`), `app_cpu_usage()` (`OH_HiDebug_GetAppCpuUsage`), and `app_thread_cpu_usage()` (`OH_HiDebug_GetAppThreadCpuUsage` with automatic RAII release via `OH_HiDebug_FreeThreadCpuUsage`).
- **Errors**: `HiDebugError` (`Native(u32)` / `SystemUnavailable(&'static str)`) and `Result<T>` (raw `HiDebug_ErrorCode_*` constants are available under `sys`).

## License

MIT OR Apache-2.0
