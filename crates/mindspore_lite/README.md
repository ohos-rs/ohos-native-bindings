# ohos-mindspore-lite-binding

Load models and run on-device inference with [MindSpore Lite](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-model-h) from Rust.

This crate wraps the native `mindspore/{context,data_type,format,model,status,tensor,types}.h` C API with RAII ownership, `EnumFrom`-derived enums, `Result`-based [`Status`] error mapping, and explicit `Send`/`Sync` thread-safety boundaries. The raw FFI bindings remain accessible via `ohos_mindspore_lite_binding::sys`.

## Install

```shell
cargo add ohos-mindspore-lite-binding
```

Enable the `api-N` Cargo feature matching your application's minimum OpenHarmony API level (for example `api-20` for `ModelBuilder::load_config`, or `api-23` for `DeviceInfo::priority`, `Model::predict_with_config`, `Model::predict_with_inputs_and_config`, and AIPP status codes).

## Usage

```rust,no_run
use ohos_mindspore_lite_binding::{
    nnrt_device_descs, Context, DeviceInfo, Model, ModelType, PerformanceMode, Priority,
    ThreadAffinityMode,
};

// Inspect available NNRT accelerators, if any.
let nnrt_devices = nnrt_device_descs();

// Configure runtime context and execution backends.
let mut ctx = Context::new()?;
ctx.set_thread_num(4);
ctx.set_thread_affinity_mode(ThreadAffinityMode::BigCoresFirst);

if let Some(first_nnrt) = nnrt_devices.first() {
    let mut nnrt = DeviceInfo::nnrt_by_name(&first_nnrt.name)?;
    nnrt.set_performance_mode(PerformanceMode::High);
    nnrt.set_priority(Priority::High);
    ctx.add_device_info(nnrt);
}

let mut cpu = DeviceInfo::cpu()?;
cpu.set_enable_fp16(true);
ctx.add_device_info(cpu);

// Load and compile a MindIR (.ms) model, populate inputs, and run inference.
// `Model::from_file` consumes `ctx` because MindSpore Lite takes ownership of it.
let mut model = Model::from_file(
    "/data/storage/el1/bundle/entry/resources/resfile/model.ms",
    ModelType::Mindir,
    ctx,
)?;

let input_bytes = vec![0u8; model.inputs().get(0).map_or(0, |t| t.data_size())];
if let Some(mut input) = model.inputs_mut().get_mut(0) {
    input.copy_from_slice(&input_bytes)?;
}

let outputs = model.predict()?;
if let Some(out) = outputs.get(0) {
    let _shape = out.shape();
    let _bytes = out.data();
}
# Ok::<(), ohos_mindspore_lite_binding::MindSporeError>(())
```

## Coverage

- **Context & DeviceInfo**: `Context` (`new`, `set_thread_num` / `thread_num`, `set_thread_affinity_mode` / `thread_affinity_mode`, `set_thread_affinity_core_list` / `thread_affinity_core_list`, `set_enable_parallel` / `is_parallel_enabled`, `add_device_info`), `DeviceInfo` (`cpu`, `gpu`, `kirin_npu`, `nnrt`, `nnrt_by_name`, `nnrt_by_type`, `set_enable_fp16`, `set_frequency`, `set_device_id`, `set_performance_mode`, `set_priority`, `api-23` `priority`, `add_extension`), and `NnrtDeviceDescs` / `nnrt_device_descs()`. Adding a `DeviceInfo` into a `Context` transfers native ownership so it is destroyed once with the context.
- **Model**: `Model::from_file`, `Model::from_buffer`, `Model::builder()` (`ModelBuilder::new`, `api-20` `load_config`, `build_from_file`, `build`), `resize`, `inputs`, `inputs_mut`, `outputs`, `input_by_name`, `input_by_name_mut`, `output_by_name`, `predict`, `predict_with_inputs`, `api-23` `predict_with_config`, and `api-23` `predict_with_inputs_and_config`.
- **Tensor**: Owned `Tensor` (`new`, `from_vec`, `try_clone`) and model-borrowed `TensorRef<'a>` / `TensorMut<'a>` / `TensorArray<'a>` / `TensorArrayMut<'a>` covering `name`, `data_type`, `shape`, `format`, `element_num`, `data_size`, `data`, `mutable_data`, `copy_from_slice`, and `set_user_data`. Buffers bound via `set_user_data` are retained by the owning `Tensor` or `Model` and released strictly after native destruction.
- **Status & Enums**: `Status`, `CompCode`, `MindSporeError` (`Error` alias), `Result<T>`, `DataType`, `Format`, `ModelType`, `DeviceType`, `NnrtDeviceType`, `PerformanceMode`, `Priority`, `OptimizationLevel`, `QuantizationType`, `ThreadAffinityMode`, and `NpuFrequency`.
- **Thread safety**: Owning handles (`Context`, `DeviceInfo`, `NnrtDeviceDescs`, `Model`, `Tensor`) implement `Send` and `!Sync` to allow worker-thread moves while preventing unsynchronized concurrent mutation/execution; borrowed `TensorRef<'a>` and `TensorArray<'a>` are `!Send + !Sync`.

## License

MIT OR Apache-2.0
