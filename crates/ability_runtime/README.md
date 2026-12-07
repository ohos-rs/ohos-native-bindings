# ohos-ability-runtime-binding

Safe Rust bindings for OpenHarmony **AbilityRuntime** `ApplicationContext` (`libability_runtime.so`).

This crate wraps `AbilityKit/ability_runtime/application_context.h` and `AbilityKit/ability_runtime/ability_runtime_common.h` with automatic output-buffer sizing/retry, interior-NUL validation, and `Result`-based `AbilityRuntime_ErrorCode` mapping. The raw FFI bindings remain accessible via `ohos_ability_runtime_binding::sys`.

## Install

```shell
cargo add ohos-ability-runtime-binding --features api-20
```

> **Note**: `ApplicationContext` native C APIs were introduced in OpenHarmony **API 13**, so `ApplicationContext` and its methods are gated behind `api-13` (and higher `api-N` features such as `api-16`, `api-20`, `api-21`, `api-22`, `api-23`). Building with default features (API 12 baseline) compiles cleanly without referencing API 13+ symbols.

## Usage

```rust,no_run
#[cfg(feature = "api-20")]
fn read_paths() -> ohos_ability_runtime_binding::Result<()> {
    use ohos_ability_runtime_binding::ApplicationContext;

    let bundle_name = ApplicationContext::bundle_name()?;
    let cache_dir = ApplicationContext::cache_dir()?;
    let bundle_code_dir = ApplicationContext::bundle_code_dir()?;
    let resource_dir = ApplicationContext::resource_dir("entry")?;
    let area_mode = ApplicationContext::area_mode()?;

    println!(
        "bundle={bundle_name}, area={area_mode:?}, cache={cache_dir}, code={bundle_code_dir}, res={resource_dir}"
    );
    Ok(())
}
```

## Coverage

| Rust API (`ApplicationContext::*`) | Native API | Min feature |
| --- | --- | --- |
| `cache_dir` | `OH_AbilityRuntime_ApplicationContextGetCacheDir` | `api-13` |
| `bundle_name` | `OH_AbilityRuntime_ApplicationContextGetBundleName` | `api-13` |
| `area_mode` | `OH_AbilityRuntime_ApplicationContextGetAreaMode` | `api-13` |
| `temp_dir` | `OH_AbilityRuntime_ApplicationContextGetTempDir` | `api-16` |
| `files_dir` | `OH_AbilityRuntime_ApplicationContextGetFilesDir` | `api-16` |
| `database_dir` | `OH_AbilityRuntime_ApplicationContextGetDatabaseDir` | `api-16` |
| `preferences_dir` | `OH_AbilityRuntime_ApplicationContextGetPreferencesDir` | `api-16` |
| `bundle_code_dir` | `OH_AbilityRuntime_ApplicationContextGetBundleCodeDir` | `api-16` |
| `distributed_files_dir` | `OH_AbilityRuntime_ApplicationContextGetDistributedFilesDir` | `api-16` |
| `cloud_file_dir` | `OH_AbilityRuntime_ApplicationContextGetCloudFileDir` | `api-16` |
| `resource_dir(module_name)` | `OH_AbilityRuntime_ApplicationContextGetResourceDir` | `api-20` |
| `launch_parameter` | `OH_AbilityRuntime_ApplicationContextGetLaunchParameter` | `api-21` |
| `latest_parameter` | `OH_AbilityRuntime_ApplicationContextGetLatestParameter` | `api-21` |
| `version_code` | `OH_AbilityRuntime_ApplicationContextGetVersionCode` | `api-21` |
| `log_file_dir` | `OH_AbilityRuntime_ApplicationContextGetLogFileDir` | `api-22` |
| `notify_page_changed` | `OH_AbilityRuntime_ApplicationContextNotifyPageChanged` | `api-23` |

Top-level convenience functions (`cache_dir`, `bundle_name`, `area_mode`, `temp_dir`, `files_dir`, `database_dir`, `preferences_dir`, `bundle_code_dir`, `distributed_files_dir`, `cloud_file_dir`, `resource_dir`, `log_file_dir`) are also re-exported at the crate root.

- **Buffer handling**: String getters automatically start at 256 bytes and retry up to 64 KiB on buffer-size errors (`ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID` / `BUFFER_TOO_SMALL`), returning `AbilityRuntimeError` on genuine parameter or missing-context errors.
- **Types & errors**: `AreaMode` (`El1`..`El5`), `ErrorCode` (`EnumFrom` for `AbilityRuntime_ErrorCode`), `AbilityRuntimeError` (`Error` alias), and `Result<T>`.

## Host tests

Run the host mock regression suite without an OpenHarmony device:

```shell
cargo test --offline --manifest-path crates/ability_runtime/tests/host/Cargo.toml --all-features
```

## License

MIT OR Apache-2.0
