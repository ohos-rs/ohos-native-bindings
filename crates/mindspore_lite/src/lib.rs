//! Safe Rust bindings for OpenHarmony **MindSpore Lite Kit**.
//!
//! This crate wraps the native `mindspore/*` inference C API (`libmindspore_lite_ndk.so`)
//! with RAII ownership, `Result`-based [`Status`] error mapping, and explicit
//! `Send`/`Sync` boundaries:
//!
//! - [`Context`] and [`DeviceInfo`] configure thread counts, CPU core affinity,
//!   and hardware accelerators (CPU, Kirin NPU, and NNRT). Adding a [`DeviceInfo`]
//!   transfers its native ownership into [`Context`], and compiling a [`Model`]
//!   consumes the [`Context`].
//! - [`NnrtDeviceDescs`] and [`nnrt_device_descs`] enumerate available NNRT devices.
//! - [`ModelBuilder`] and [`Model`] load MindIR models from files or memory buffers,
//!   resize inputs, and execute inference via [`Model::predict`].
//! - [`Tensor`], [`TensorRef`], and [`TensorMut`] inspect and populate tensor
//!   shapes, data types, formats, and data buffers (including zero-copy user data).
//!
//! The raw FFI bindings (including Lite Train and allocator symbols) remain
//! accessible via [`sys`].

pub use ohos_mindspore_lite_sys as sys;

mod context;
mod model;
mod status;
mod tensor;
mod types;

pub use context::{
    nnrt_device_descs, Context, DeviceInfo, NnrtDeviceDesc, NnrtDeviceDescRef, NnrtDeviceDescs,
};
pub use model::{Model, ModelBuilder};
pub use status::{CompCode, Error, MindSporeError, Result, Status};
pub use tensor::{Tensor, TensorArray, TensorArrayMut, TensorMut, TensorRef};
pub use types::{
    DataType, DeviceType, Format, ModelType, NnrtDeviceType, NpuFrequency, OptimizationLevel,
    PerformanceMode, Priority, QuantizationType, ThreadAffinityMode,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}
    fn assert_send_sync<T: Send + Sync>() {}

    // Compile-time check that `!Sync` types do not accidentally implement `Sync`.
    struct NotSyncCheck<T: ?Sized>(std::marker::PhantomData<T>);
    trait CheckDefault {
        const IS_NOT_SYNC: bool = true;
    }
    impl<T: ?Sized> CheckDefault for NotSyncCheck<T> {}
    #[allow(dead_code)]
    trait CheckSync {
        const IS_NOT_SYNC: bool = false;
    }
    impl<T: Sync + ?Sized> CheckSync for NotSyncCheck<T> {}

    struct NotSendCheck<T: ?Sized>(std::marker::PhantomData<T>);
    trait CheckSendDefault {
        const IS_NOT_SEND: bool = true;
    }
    impl<T: ?Sized> CheckSendDefault for NotSendCheck<T> {}
    #[allow(dead_code)]
    trait CheckSend {
        const IS_NOT_SEND: bool = false;
    }
    impl<T: Send + ?Sized> CheckSend for NotSendCheck<T> {}

    #[test]
    fn enforces_send_sync_boundaries() {
        assert_send::<Context>();
        assert_send::<DeviceInfo>();
        assert_send::<NnrtDeviceDescs>();
        assert_send::<ModelBuilder>();
        assert_send::<Model>();
        assert_send::<Tensor>();
        assert_send_sync::<Status>();
        assert_send_sync::<MindSporeError>();
        assert_send_sync::<NnrtDeviceDesc>();

        // These compile-time checks resolve unambiguously ONLY when the types are `!Sync` / `!Send`.
        const {
            assert!(NotSyncCheck::<Context>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<DeviceInfo>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<NnrtDeviceDescs>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<NnrtDeviceDescRef<'_>>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<ModelBuilder>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<Model>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<Tensor>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<TensorRef<'_>>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<TensorMut<'_>>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<TensorArray<'_>>::IS_NOT_SYNC);
            assert!(NotSyncCheck::<TensorArrayMut<'_>>::IS_NOT_SYNC);

            assert!(NotSendCheck::<NnrtDeviceDescRef<'_>>::IS_NOT_SEND);
            assert!(NotSendCheck::<TensorRef<'_>>::IS_NOT_SEND);
            assert!(NotSendCheck::<TensorMut<'_>>::IS_NOT_SEND);
            assert!(NotSendCheck::<TensorArray<'_>>::IS_NOT_SEND);
            assert!(NotSendCheck::<TensorArrayMut<'_>>::IS_NOT_SEND);
        }
    }
}
