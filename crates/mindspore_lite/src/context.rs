use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;

use ohos_mindspore_lite_sys as sys;

use crate::status::{check_status, to_cstring, MindSporeError, Result};
use crate::types::{
    DeviceType, NnrtDeviceType, NpuFrequency, PerformanceMode, Priority, ThreadAffinityMode,
};

unsafe fn optional_cstr<'a>(ptr: *const std::os::raw::c_char) -> Option<&'a str> {
    if ptr.is_null() {
        None
    } else {
        // SAFETY: caller ensures `ptr` is NUL-terminated and valid for lifetime `'a`.
        unsafe { CStr::from_ptr(ptr) }.to_str().ok()
    }
}

/// Runtime execution context for MindSpore Lite (`OH_AI_ContextHandle`).
///
/// Owns its native handle and any [`DeviceInfo`] instances added via
/// [`Context::add_device_info`]. Moving across threads is safe (`Send`), while
/// concurrent shared mutation/query across threads is prevented (`!Sync`).
pub struct Context {
    raw: NonNull<c_void>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `Context` can be moved to another thread before being
// passed to `Model::build` or `Model::build_from_file`.
unsafe impl Send for Context {}

impl Context {
    /// Creates a new MindSpore Lite context (`OH_AI_ContextCreate`).
    pub fn new() -> Result<Self> {
        // SAFETY: `OH_AI_ContextCreate` takes no arguments and returns an owned handle or null.
        let raw = NonNull::new(unsafe { sys::OH_AI_ContextCreate() })
            .ok_or(MindSporeError::NullPointer("OH_AI_ContextCreate"))?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Sets the number of runtime threads (`OH_AI_ContextSetThreadNum`).
    pub fn set_thread_num(&mut self, thread_num: i32) {
        // SAFETY: `self.raw` is a valid context handle.
        unsafe { sys::OH_AI_ContextSetThreadNum(self.raw.as_ptr(), thread_num) };
    }

    /// Returns the configured runtime thread count (`OH_AI_ContextGetThreadNum`).
    pub fn thread_num(&self) -> i32 {
        // SAFETY: `self.raw` is a valid context handle.
        unsafe { sys::OH_AI_ContextGetThreadNum(self.raw.as_ptr()) }
    }

    /// Sets CPU thread affinity mode (`OH_AI_ContextSetThreadAffinityMode`).
    pub fn set_thread_affinity_mode(&mut self, mode: ThreadAffinityMode) {
        // SAFETY: `self.raw` is a valid context handle.
        unsafe { sys::OH_AI_ContextSetThreadAffinityMode(self.raw.as_ptr(), mode.into()) };
    }

    /// Returns the configured CPU thread affinity mode (`OH_AI_ContextGetThreadAffinityMode`).
    pub fn thread_affinity_mode(&self) -> ThreadAffinityMode {
        // SAFETY: `self.raw` is a valid context handle.
        ThreadAffinityMode::from(unsafe {
            sys::OH_AI_ContextGetThreadAffinityMode(self.raw.as_ptr())
        })
    }

    /// Binds threads to explicit CPU core IDs (`OH_AI_ContextSetThreadAffinityCoreList`).
    ///
    /// When both `core_list` and affinity mode are set, `core_list` takes precedence.
    pub fn set_thread_affinity_core_list(&mut self, core_list: &[i32]) {
        let ptr = if core_list.is_empty() {
            std::ptr::null()
        } else {
            core_list.as_ptr()
        };
        // SAFETY: `self.raw` is valid and `ptr` points to `core_list.len()` valid `i32`s when non-null.
        unsafe {
            sys::OH_AI_ContextSetThreadAffinityCoreList(self.raw.as_ptr(), ptr, core_list.len());
        }
    }

    /// Returns the configured CPU core affinity list (`OH_AI_ContextGetThreadAffinityCoreList`).
    pub fn thread_affinity_core_list(&self) -> &[i32] {
        let mut core_num = 0usize;
        // SAFETY: `self.raw` is valid and `core_num` is a valid out-pointer.
        let ptr = unsafe {
            sys::OH_AI_ContextGetThreadAffinityCoreList(self.raw.as_ptr(), &mut core_num)
        };
        if ptr.is_null() || core_num == 0 {
            &[]
        } else {
            // SAFETY: returned array is owned by `self` and immutable while `&self` is borrowed.
            unsafe { std::slice::from_raw_parts(ptr, core_num) }
        }
    }

    /// Enables or disables parallel model execution (`OH_AI_ContextSetEnableParallel`).
    pub fn set_enable_parallel(&mut self, is_parallel: bool) {
        // SAFETY: `self.raw` is a valid context handle.
        unsafe { sys::OH_AI_ContextSetEnableParallel(self.raw.as_ptr(), is_parallel) };
    }

    /// Returns whether parallel execution is enabled (`OH_AI_ContextGetEnableParallel`).
    pub fn is_parallel_enabled(&self) -> bool {
        // SAFETY: `self.raw` is a valid context handle.
        unsafe { sys::OH_AI_ContextGetEnableParallel(self.raw.as_ptr()) }
    }

    /// Appends a [`DeviceInfo`] to this context (`OH_AI_ContextAddDeviceInfo`).
    ///
    /// Ownership of the underlying `OH_AI_DeviceInfoHandle` is transferred to the
    /// context, which will destroy it when the context is dropped.
    pub fn add_device_info(&mut self, device_info: DeviceInfo) {
        let raw_device = device_info.into_raw();
        // SAFETY: `self.raw` and `raw_device` are valid handles; ownership moves to `Context`.
        unsafe { sys::OH_AI_ContextAddDeviceInfo(self.raw.as_ptr(), raw_device) };
    }

    /// Returns the raw `OH_AI_ContextHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_ContextHandle {
        self.raw.as_ptr()
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        let mut raw = self.raw.as_ptr();
        // SAFETY: `raw` is uniquely owned by `self` and destroyed once here.
        unsafe { sys::OH_AI_ContextDestroy(&mut raw) };
    }
}

/// Hardware device configuration attached to a [`Context`] (`OH_AI_DeviceInfoHandle`).
pub struct DeviceInfo {
    raw: NonNull<c_void>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `DeviceInfo` can be moved between threads prior to
// transferring ownership into a `Context`.
unsafe impl Send for DeviceInfo {}

impl DeviceInfo {
    /// Creates a device info handle for the given [`DeviceType`] (`OH_AI_DeviceInfoCreate`).
    pub fn new(device_type: DeviceType) -> Result<Self> {
        // SAFETY: `OH_AI_DeviceInfoCreate` returns an owned handle or null.
        let raw = NonNull::new(unsafe { sys::OH_AI_DeviceInfoCreate(device_type.into()) })
            .ok_or(MindSporeError::NullPointer("OH_AI_DeviceInfoCreate"))?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Creates a CPU [`DeviceInfo`].
    pub fn cpu() -> Result<Self> {
        Self::new(DeviceType::Cpu)
    }

    /// Creates a GPU [`DeviceInfo`].
    pub fn gpu() -> Result<Self> {
        Self::new(DeviceType::Gpu)
    }

    /// Creates a Kirin NPU [`DeviceInfo`].
    pub fn kirin_npu() -> Result<Self> {
        Self::new(DeviceType::KirinNpu)
    }

    /// Creates an NNRT [`DeviceInfo`].
    pub fn nnrt() -> Result<Self> {
        Self::new(DeviceType::Nnrt)
    }

    /// Creates an NNRT [`DeviceInfo`] matching an exact device name (`OH_AI_CreateNNRTDeviceInfoByName`).
    pub fn nnrt_by_name(name: &str) -> Result<Self> {
        let c_name = to_cstring(name)?;
        // SAFETY: `c_name` is a valid NUL-terminated string.
        let raw = NonNull::new(unsafe { sys::OH_AI_CreateNNRTDeviceInfoByName(c_name.as_ptr()) })
            .ok_or(MindSporeError::NullPointer(
            "OH_AI_CreateNNRTDeviceInfoByName",
        ))?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Creates an NNRT [`DeviceInfo`] for the first device matching `device_type` (`OH_AI_CreateNNRTDeviceInfoByType`).
    pub fn nnrt_by_type(device_type: NnrtDeviceType) -> Result<Self> {
        // SAFETY: `OH_AI_CreateNNRTDeviceInfoByType` returns an owned handle or null.
        let raw =
            NonNull::new(unsafe { sys::OH_AI_CreateNNRTDeviceInfoByType(device_type.into()) })
                .ok_or(MindSporeError::NullPointer(
                    "OH_AI_CreateNNRTDeviceInfoByType",
                ))?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Returns the [`DeviceType`] of this device info (`OH_AI_DeviceInfoGetDeviceType`).
    pub fn device_type(&self) -> DeviceType {
        // SAFETY: `self.raw` is a valid device info handle.
        DeviceType::from(unsafe { sys::OH_AI_DeviceInfoGetDeviceType(self.raw.as_ptr()) })
    }

    /// Sets the custom provider name (`OH_AI_DeviceInfoSetProvider`).
    pub fn set_provider(&mut self, provider: &str) -> Result<()> {
        let c_provider = to_cstring(provider)?;
        // SAFETY: `self.raw` and `c_provider` are valid.
        unsafe { sys::OH_AI_DeviceInfoSetProvider(self.raw.as_ptr(), c_provider.as_ptr()) };
        Ok(())
    }

    /// Returns the provider name if set (`OH_AI_DeviceInfoGetProvider`).
    pub fn provider(&self) -> Option<&str> {
        // SAFETY: `self.raw` is valid and the returned string outlives `&self`.
        unsafe { optional_cstr(sys::OH_AI_DeviceInfoGetProvider(self.raw.as_ptr())) }
    }

    /// Sets the provider device type string (`OH_AI_DeviceInfoSetProviderDevice`).
    pub fn set_provider_device(&mut self, device: &str) -> Result<()> {
        let c_device = to_cstring(device)?;
        // SAFETY: `self.raw` and `c_device` are valid.
        unsafe { sys::OH_AI_DeviceInfoSetProviderDevice(self.raw.as_ptr(), c_device.as_ptr()) };
        Ok(())
    }

    /// Returns the provider device type string if set (`OH_AI_DeviceInfoGetProviderDevice`).
    pub fn provider_device(&self) -> Option<&str> {
        // SAFETY: `self.raw` is valid and the returned string outlives `&self`.
        unsafe { optional_cstr(sys::OH_AI_DeviceInfoGetProviderDevice(self.raw.as_ptr())) }
    }

    /// Enables or disables float16 inference (valid for CPU/GPU) (`OH_AI_DeviceInfoSetEnableFP16`).
    pub fn set_enable_fp16(&mut self, enable: bool) {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoSetEnableFP16(self.raw.as_ptr(), enable) };
    }

    /// Returns whether float16 inference is enabled (`OH_AI_DeviceInfoGetEnableFP16`).
    pub fn is_fp16_enabled(&self) -> bool {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoGetEnableFP16(self.raw.as_ptr()) }
    }

    /// Sets the Kirin NPU frequency level (`OH_AI_DeviceInfoSetFrequency`).
    pub fn set_frequency(&mut self, frequency: impl Into<i32>) {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoSetFrequency(self.raw.as_ptr(), frequency.into()) };
    }

    /// Returns the configured Kirin NPU frequency level (`OH_AI_DeviceInfoGetFrequency`).
    pub fn frequency(&self) -> NpuFrequency {
        // SAFETY: `self.raw` is a valid device info handle.
        NpuFrequency::from(unsafe { sys::OH_AI_DeviceInfoGetFrequency(self.raw.as_ptr()) })
    }

    /// Sets the NNRT device ID (`OH_AI_DeviceInfoSetDeviceId`).
    pub fn set_device_id(&mut self, device_id: usize) {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoSetDeviceId(self.raw.as_ptr(), device_id) };
    }

    /// Returns the configured NNRT device ID (`OH_AI_DeviceInfoGetDeviceId`).
    pub fn device_id(&self) -> usize {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoGetDeviceId(self.raw.as_ptr()) }
    }

    /// Sets the NNRT performance mode (`OH_AI_DeviceInfoSetPerformanceMode`).
    pub fn set_performance_mode(&mut self, mode: PerformanceMode) {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoSetPerformanceMode(self.raw.as_ptr(), mode.into()) };
    }

    /// Returns the configured NNRT performance mode (`OH_AI_DeviceInfoGetPerformanceMode`).
    pub fn performance_mode(&self) -> PerformanceMode {
        // SAFETY: `self.raw` is a valid device info handle.
        PerformanceMode::from(unsafe { sys::OH_AI_DeviceInfoGetPerformanceMode(self.raw.as_ptr()) })
    }

    /// Sets the NNRT task priority (`OH_AI_DeviceInfoSetPriority`).
    pub fn set_priority(&mut self, priority: Priority) {
        // SAFETY: `self.raw` is a valid device info handle.
        unsafe { sys::OH_AI_DeviceInfoSetPriority(self.raw.as_ptr(), priority.into()) };
    }

    /// Returns the configured NNRT task priority (`OH_AI_DeviceInfoGetPriority`, API 23).
    #[cfg(feature = "api-23")]
    pub fn priority(&self) -> Priority {
        // SAFETY: `self.raw` is a valid device info handle.
        Priority::from(unsafe { sys::OH_AI_DeviceInfoGetPriority(self.raw.as_ptr()) })
    }

    /// Adds a key/value extension option for NNRT (`OH_AI_DeviceInfoAddExtension`).
    pub fn add_extension(&mut self, name: &str, value: &[u8]) -> Result<()> {
        let c_name = to_cstring(name)?;
        let value_ptr = if value.is_empty() {
            std::ptr::null()
        } else {
            value.as_ptr().cast::<std::os::raw::c_char>()
        };
        // SAFETY: `self.raw` and `c_name` are valid, and `value_ptr` is valid for `value.len()` bytes.
        let status = unsafe {
            sys::OH_AI_DeviceInfoAddExtension(
                self.raw.as_ptr(),
                c_name.as_ptr(),
                value_ptr,
                value.len(),
            )
        };
        check_status(status)
    }

    /// Returns the raw `OH_AI_DeviceInfoHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_DeviceInfoHandle {
        self.raw.as_ptr()
    }

    pub(crate) fn into_raw(self) -> sys::OH_AI_DeviceInfoHandle {
        let me = ManuallyDrop::new(self);
        me.raw.as_ptr()
    }
}

impl Drop for DeviceInfo {
    fn drop(&mut self) {
        let mut raw = self.raw.as_ptr();
        // SAFETY: `raw` is uniquely owned and has not been transferred to a `Context`.
        unsafe { sys::OH_AI_DeviceInfoDestroy(&mut raw) };
    }
}

/// Owned snapshot of an NNRT hardware device description.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NnrtDeviceDesc {
    /// NNRT device ID.
    pub id: usize,
    /// NNRT device name.
    pub name: String,
    /// NNRT device category.
    pub device_type: NnrtDeviceType,
}

/// Borrowed reference to an element inside [`NnrtDeviceDescs`].
#[derive(Clone, Copy)]
pub struct NnrtDeviceDescRef<'a> {
    raw: NonNull<sys::NNRTDeviceDesc>,
    _owner: PhantomData<&'a NnrtDeviceDescs>,
}

impl<'a> NnrtDeviceDescRef<'a> {
    /// Returns the NNRT device ID (`OH_AI_GetDeviceIdFromNNRTDeviceDesc`).
    pub fn id(&self) -> usize {
        // SAFETY: `self.raw` points to a valid element within the parent `NnrtDeviceDescs`.
        unsafe { sys::OH_AI_GetDeviceIdFromNNRTDeviceDesc(self.raw.as_ptr()) }
    }

    /// Returns the NNRT device name (`OH_AI_GetNameFromNNRTDeviceDesc`).
    pub fn name(&self) -> Option<&'a str> {
        // SAFETY: `self.raw` is valid and the returned string outlives `'a`.
        unsafe { optional_cstr(sys::OH_AI_GetNameFromNNRTDeviceDesc(self.raw.as_ptr())) }
    }

    /// Returns the NNRT device type (`OH_AI_GetTypeFromNNRTDeviceDesc`).
    pub fn device_type(&self) -> NnrtDeviceType {
        // SAFETY: `self.raw` points to a valid element within the parent `NnrtDeviceDescs`.
        NnrtDeviceType::from(unsafe { sys::OH_AI_GetTypeFromNNRTDeviceDesc(self.raw.as_ptr()) })
    }

    /// Copies this descriptor into an owned [`NnrtDeviceDesc`].
    pub fn to_owned_desc(&self) -> NnrtDeviceDesc {
        NnrtDeviceDesc {
            id: self.id(),
            name: self.name().unwrap_or_default().to_owned(),
            device_type: self.device_type(),
        }
    }
}

/// RAII container for NNRT device descriptions returned by `OH_AI_GetAllNNRTDeviceDescs`.
pub struct NnrtDeviceDescs {
    raw: Option<NonNull<sys::NNRTDeviceDesc>>,
    len: usize,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: `NnrtDeviceDescs` exclusively owns the native descriptor array and frees it on drop.
unsafe impl Send for NnrtDeviceDescs {}

impl NnrtDeviceDescs {
    /// Queries all available NNRT device descriptions (`OH_AI_GetAllNNRTDeviceDescs`).
    pub fn all() -> Self {
        let mut len = 0usize;
        // SAFETY: `len` is a valid out-pointer; null return means zero devices.
        let raw = NonNull::new(unsafe { sys::OH_AI_GetAllNNRTDeviceDescs(&mut len) });
        if raw.is_none() {
            len = 0;
        }
        Self {
            raw,
            len,
            _not_sync: PhantomData,
        }
    }

    /// Returns the number of discovered NNRT devices.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no NNRT devices were discovered.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a borrowed descriptor for the device at `index`, if in bounds.
    pub fn get(&self, index: usize) -> Option<NnrtDeviceDescRef<'_>> {
        if index >= self.len {
            return None;
        }
        let base = self.raw?;
        // SAFETY: `base` is valid and `index < self.len`.
        let elem =
            NonNull::new(unsafe { sys::OH_AI_GetElementOfNNRTDeviceDescs(base.as_ptr(), index) })?;
        Some(NnrtDeviceDescRef {
            raw: elem,
            _owner: PhantomData,
        })
    }

    /// Iterates over all discovered NNRT device descriptors.
    pub fn iter(&self) -> impl Iterator<Item = NnrtDeviceDescRef<'_>> {
        (0..self.len).filter_map(|index| self.get(index))
    }

    /// Collects all descriptors into owned [`NnrtDeviceDesc`] values.
    pub fn to_vec(&self) -> Vec<NnrtDeviceDesc> {
        self.iter().map(|desc| desc.to_owned_desc()).collect()
    }
}

impl Drop for NnrtDeviceDescs {
    fn drop(&mut self) {
        if let Some(raw) = self.raw.take() {
            let mut ptr = raw.as_ptr();
            // SAFETY: `ptr` was returned by `OH_AI_GetAllNNRTDeviceDescs` and is destroyed once.
            unsafe { sys::OH_AI_DestroyAllNNRTDeviceDescs(&mut ptr) };
        }
    }
}

/// Enumerates all NNRT devices available on the system and frees the native list immediately.
pub fn nnrt_device_descs() -> Vec<NnrtDeviceDesc> {
    NnrtDeviceDescs::all().to_vec()
}
