#![allow(
    dead_code,
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    clippy::assertions_on_constants,
    clippy::missing_safety_doc,
    clippy::not_unsafe_ptr_arg_deref
)]

extern crate self as ohos_mindspore_lite_sys;

use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void, CStr, CString};

// Re-use exact generated types/constants while replacing extern "C" symbols with
// pure-Rust in-process mock functions below.
pub const OH_AI_MAX_SHAPE_NUM: u32 = 32;
pub const OH_AI_ModelType_OH_AI_MODELTYPE_MINDIR: OH_AI_ModelType = 0;
pub const OH_AI_ModelType_OH_AI_MODELTYPE_INVALID: OH_AI_ModelType = 4294967295;
pub type OH_AI_ModelType = u32;

pub const OH_AI_DeviceType_OH_AI_DEVICETYPE_CPU: OH_AI_DeviceType = 0;
pub const OH_AI_DeviceType_OH_AI_DEVICETYPE_GPU: OH_AI_DeviceType = 1;
pub const OH_AI_DeviceType_OH_AI_DEVICETYPE_KIRIN_NPU: OH_AI_DeviceType = 2;
pub const OH_AI_DeviceType_OH_AI_DEVICETYPE_NNRT: OH_AI_DeviceType = 60;
pub const OH_AI_DeviceType_OH_AI_DEVICETYPE_INVALID: OH_AI_DeviceType = 100;
pub type OH_AI_DeviceType = u32;

pub const OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_OTHERS: OH_AI_NNRTDeviceType = 0;
pub const OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_CPU: OH_AI_NNRTDeviceType = 1;
pub const OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_GPU: OH_AI_NNRTDeviceType = 2;
pub const OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_ACCELERATOR: OH_AI_NNRTDeviceType = 3;
pub type OH_AI_NNRTDeviceType = u32;

pub const OH_AI_PerformanceMode_OH_AI_PERFORMANCE_NONE: OH_AI_PerformanceMode = 0;
pub const OH_AI_PerformanceMode_OH_AI_PERFORMANCE_LOW: OH_AI_PerformanceMode = 1;
pub const OH_AI_PerformanceMode_OH_AI_PERFORMANCE_MEDIUM: OH_AI_PerformanceMode = 2;
pub const OH_AI_PerformanceMode_OH_AI_PERFORMANCE_HIGH: OH_AI_PerformanceMode = 3;
pub const OH_AI_PerformanceMode_OH_AI_PERFORMANCE_EXTREME: OH_AI_PerformanceMode = 4;
pub type OH_AI_PerformanceMode = u32;

pub const OH_AI_Priority_OH_AI_PRIORITY_NONE: OH_AI_Priority = 0;
pub const OH_AI_Priority_OH_AI_PRIORITY_LOW: OH_AI_Priority = 1;
pub const OH_AI_Priority_OH_AI_PRIORITY_MEDIUM: OH_AI_Priority = 2;
pub const OH_AI_Priority_OH_AI_PRIORITY_HIGH: OH_AI_Priority = 3;
pub type OH_AI_Priority = u32;

pub const OH_AI_OptimizationLevel_OH_AI_KO0: OH_AI_OptimizationLevel = 0;
pub const OH_AI_OptimizationLevel_OH_AI_KO2: OH_AI_OptimizationLevel = 2;
pub const OH_AI_OptimizationLevel_OH_AI_KO3: OH_AI_OptimizationLevel = 3;
pub const OH_AI_OptimizationLevel_OH_AI_KAUTO: OH_AI_OptimizationLevel = 4;
pub const OH_AI_OptimizationLevel_OH_AI_KOPTIMIZATIONTYPE: OH_AI_OptimizationLevel = 4294967295;
pub type OH_AI_OptimizationLevel = u32;

pub const OH_AI_QuantizationType_OH_AI_NO_QUANT: OH_AI_QuantizationType = 0;
pub const OH_AI_QuantizationType_OH_AI_WEIGHT_QUANT: OH_AI_QuantizationType = 1;
pub const OH_AI_QuantizationType_OH_AI_FULL_QUANT: OH_AI_QuantizationType = 2;
pub const OH_AI_QuantizationType_OH_AI_UNKNOWN_QUANT_TYPE: OH_AI_QuantizationType = 4294967295;
pub type OH_AI_QuantizationType = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct NNRTDeviceDesc {
    _unused: [u8; 0],
}

pub const OH_AI_CompCode_OH_AI_COMPCODE_CORE: OH_AI_CompCode = 0;
pub const OH_AI_CompCode_OH_AI_COMPCODE_MD: OH_AI_CompCode = 268435456;
pub const OH_AI_CompCode_OH_AI_COMPCODE_ME: OH_AI_CompCode = 536870912;
pub const OH_AI_CompCode_OH_AI_COMPCODE_MC: OH_AI_CompCode = 805306368;
pub const OH_AI_CompCode_OH_AI_COMPCODE_LITE: OH_AI_CompCode = 4026531840;
pub type OH_AI_CompCode = u32;

pub const OH_AI_Status_OH_AI_STATUS_SUCCESS: OH_AI_Status = 0;
pub const OH_AI_Status_OH_AI_STATUS_CORE_FAILED: OH_AI_Status = 1;
pub const OH_AI_Status_OH_AI_STATUS_LITE_ERROR: OH_AI_Status = 4294967295;
pub const OH_AI_Status_OH_AI_STATUS_LITE_NULLPTR: OH_AI_Status = 4294967294;
pub const OH_AI_Status_OH_AI_STATUS_LITE_PARAM_INVALID: OH_AI_Status = 4294967293;
pub const OH_AI_Status_OH_AI_STATUS_LITE_NO_CHANGE: OH_AI_Status = 4294967292;
pub const OH_AI_Status_OH_AI_STATUS_LITE_SUCCESS_EXIT: OH_AI_Status = 4294967291;
pub const OH_AI_Status_OH_AI_STATUS_LITE_MEMORY_FAILED: OH_AI_Status = 4294967290;
pub const OH_AI_Status_OH_AI_STATUS_LITE_NOT_SUPPORT: OH_AI_Status = 4294967289;
pub const OH_AI_Status_OH_AI_STATUS_LITE_THREADPOOL_ERROR: OH_AI_Status = 4294967288;
pub const OH_AI_Status_OH_AI_STATUS_LITE_UNINITIALIZED_OBJ: OH_AI_Status = 4294967287;
pub const OH_AI_Status_OH_AI_STATUS_LITE_OUT_OF_TENSOR_RANGE: OH_AI_Status = 4294967196;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INPUT_TENSOR_ERROR: OH_AI_Status = 4294967195;
pub const OH_AI_Status_OH_AI_STATUS_LITE_REENTRANT_ERROR: OH_AI_Status = 4294967194;
pub const OH_AI_Status_OH_AI_STATUS_LITE_GRAPH_FILE_ERROR: OH_AI_Status = 4294967096;
pub const OH_AI_Status_OH_AI_STATUS_LITE_NOT_FIND_OP: OH_AI_Status = 4294966996;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INVALID_OP_NAME: OH_AI_Status = 4294966995;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INVALID_OP_ATTR: OH_AI_Status = 4294966994;
pub const OH_AI_Status_OH_AI_STATUS_LITE_OP_EXECUTE_FAILURE: OH_AI_Status = 4294966993;
pub const OH_AI_Status_OH_AI_STATUS_LITE_FORMAT_ERROR: OH_AI_Status = 4294966896;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INFER_ERROR: OH_AI_Status = 4294966796;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INFER_INVALID: OH_AI_Status = 4294966795;
pub const OH_AI_Status_OH_AI_STATUS_LITE_INPUT_PARAM_INVALID: OH_AI_Status = 4294966696;
#[cfg(feature = "api-23")]
pub const OH_AI_Status_OH_AI_STATUS_LITE_AIPP_NOT_SUPPORTED: OH_AI_Status = 4294966596;
#[cfg(feature = "api-23")]
pub const OH_AI_Status_OH_AI_STATUS_LITE_AIPP_INFER_ERROR: OH_AI_Status = 4294966595;
pub type OH_AI_Status = u32;

pub const OH_AI_DataType_OH_AI_DATATYPE_UNKNOWN: OH_AI_DataType = 0;
pub const OH_AI_DataType_OH_AI_DATATYPE_OBJECTTYPE_STRING: OH_AI_DataType = 12;
pub const OH_AI_DataType_OH_AI_DATATYPE_OBJECTTYPE_LIST: OH_AI_DataType = 13;
pub const OH_AI_DataType_OH_AI_DATATYPE_OBJECTTYPE_TUPLE: OH_AI_DataType = 14;
pub const OH_AI_DataType_OH_AI_DATATYPE_OBJECTTYPE_TENSOR: OH_AI_DataType = 17;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_BEGIN: OH_AI_DataType = 29;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_BOOL: OH_AI_DataType = 30;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT8: OH_AI_DataType = 32;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT16: OH_AI_DataType = 33;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT32: OH_AI_DataType = 34;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT64: OH_AI_DataType = 35;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT8: OH_AI_DataType = 37;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT16: OH_AI_DataType = 38;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT32: OH_AI_DataType = 39;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT64: OH_AI_DataType = 40;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT16: OH_AI_DataType = 42;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT32: OH_AI_DataType = 43;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT64: OH_AI_DataType = 44;
pub const OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_END: OH_AI_DataType = 46;
pub const OH_AI_DataType_OH_AI_DataTypeInvalid: OH_AI_DataType = 2147483647;
pub type OH_AI_DataType = u32;

pub const OH_AI_Format_OH_AI_FORMAT_NCHW: OH_AI_Format = 0;
pub const OH_AI_Format_OH_AI_FORMAT_NHWC: OH_AI_Format = 1;
pub const OH_AI_Format_OH_AI_FORMAT_NHWC4: OH_AI_Format = 2;
pub const OH_AI_Format_OH_AI_FORMAT_HWKC: OH_AI_Format = 3;
pub const OH_AI_Format_OH_AI_FORMAT_HWCK: OH_AI_Format = 4;
pub const OH_AI_Format_OH_AI_FORMAT_KCHW: OH_AI_Format = 5;
pub const OH_AI_Format_OH_AI_FORMAT_CKHW: OH_AI_Format = 6;
pub const OH_AI_Format_OH_AI_FORMAT_KHWC: OH_AI_Format = 7;
pub const OH_AI_Format_OH_AI_FORMAT_CHWK: OH_AI_Format = 8;
pub const OH_AI_Format_OH_AI_FORMAT_HW: OH_AI_Format = 9;
pub const OH_AI_Format_OH_AI_FORMAT_HW4: OH_AI_Format = 10;
pub const OH_AI_Format_OH_AI_FORMAT_NC: OH_AI_Format = 11;
pub const OH_AI_Format_OH_AI_FORMAT_NC4: OH_AI_Format = 12;
pub const OH_AI_Format_OH_AI_FORMAT_NC4HW4: OH_AI_Format = 13;
pub const OH_AI_Format_OH_AI_FORMAT_NCDHW: OH_AI_Format = 15;
pub const OH_AI_Format_OH_AI_FORMAT_NWC: OH_AI_Format = 16;
pub const OH_AI_Format_OH_AI_FORMAT_NCW: OH_AI_Format = 17;
pub type OH_AI_Format = u32;

pub type OH_AI_ContextHandle = *mut c_void;
pub type OH_AI_DeviceInfoHandle = *mut c_void;
pub type OH_AI_TensorHandle = *mut c_void;
pub type OH_AI_ModelHandle = *mut c_void;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OH_AI_TensorHandleArray {
    pub handle_num: usize,
    pub handle_list: *mut OH_AI_TensorHandle,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OH_AI_ShapeInfo {
    pub shape_num: usize,
    pub shape: [i64; 32],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OH_AI_CallBackParam {
    pub node_name: *mut c_char,
    pub node_type: *mut c_char,
}

pub type OH_AI_KernelCallBack = Option<
    unsafe extern "C" fn(
        inputs: OH_AI_TensorHandleArray,
        outputs: OH_AI_TensorHandleArray,
        kernel_info: OH_AI_CallBackParam,
    ) -> bool,
>;

#[derive(Default)]
struct MockStats {
    contexts_created: usize,
    contexts_destroyed: usize,
    devices_created: usize,
    devices_destroyed: usize,
    nnrt_descs_created: usize,
    nnrt_descs_destroyed: usize,
    models_created: usize,
    models_destroyed: usize,
    tensors_created: usize,
    tensors_destroyed: usize,
    fail_next_create: bool,
    last_loaded_config: Option<String>,
    last_predict_config: Option<String>,
}

thread_local! {
    static STATS: RefCell<MockStats> = RefCell::new(MockStats::default());
}

fn with_stats<T>(f: impl FnOnce(&mut MockStats) -> T) -> T {
    STATS.with(|s| f(&mut s.borrow_mut()))
}

struct MockDevice {
    device_type: OH_AI_DeviceType,
    provider: Option<CString>,
    provider_device: Option<CString>,
    fp16: bool,
    frequency: c_int,
    device_id: usize,
    perf_mode: OH_AI_PerformanceMode,
    priority: OH_AI_Priority,
    extensions: Vec<(String, Vec<u8>)>,
}

struct MockContext {
    thread_num: i32,
    affinity_mode: c_int,
    core_list: Vec<i32>,
    parallel: bool,
    devices: Vec<MockDevice>,
}

struct MockTensor {
    name: CString,
    data_type: OH_AI_DataType,
    shape: Vec<i64>,
    format: OH_AI_Format,
    owned_data: Option<Vec<u8>>,
    user_data_ptr: *mut c_void,
    user_data_size: usize,
}

impl MockTensor {
    fn byte_len(&self) -> usize {
        if let Some(ref owned) = self.owned_data {
            owned.len()
        } else if self.user_data_size > 0 {
            self.user_data_size
        } else {
            let elem_count: usize = self
                .shape
                .iter()
                .map(|&d| d.max(0) as usize)
                .product::<usize>();
            let elem_bytes = match self.data_type {
                OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT32
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT32
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT32 => 4,
                OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT16
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT16
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT16 => 2,
                OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT64
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_INT64
                | OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_UINT64 => 8,
                _ => 1,
            };
            elem_count * elem_bytes
        }
    }
}

struct MockModel {
    built: bool,
    input_ptrs: Vec<OH_AI_TensorHandle>,
    output_ptrs: Vec<OH_AI_TensorHandle>,
}

struct MockNnrtDescItem {
    id: usize,
    name: CString,
    device_type: OH_AI_NNRTDeviceType,
}

struct MockNnrtDescList {
    items: Vec<MockNnrtDescItem>,
}

fn cstr_to_string(ptr: *const c_char) -> String {
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

pub unsafe fn OH_AI_ContextCreate() -> OH_AI_ContextHandle {
    if with_stats(|s| {
        let fail = s.fail_next_create;
        s.fail_next_create = false;
        if !fail {
            s.contexts_created += 1;
        }
        fail
    }) {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(MockContext {
        thread_num: 2,
        affinity_mode: 0,
        core_list: Vec::new(),
        parallel: false,
        devices: Vec::new(),
    }))
    .cast()
}

pub unsafe fn OH_AI_ContextDestroy(context: *mut OH_AI_ContextHandle) {
    if !context.is_null() && !(*context).is_null() {
        let ctx = Box::from_raw((*context).cast::<MockContext>());
        let device_count = ctx.devices.len();
        drop(ctx);
        with_stats(|s| {
            s.contexts_destroyed += 1;
            s.devices_destroyed += device_count;
        });
        *context = std::ptr::null_mut();
    }
}

pub unsafe fn OH_AI_ContextSetThreadNum(context: OH_AI_ContextHandle, thread_num: i32) {
    (*context.cast::<MockContext>()).thread_num = thread_num;
}

pub unsafe fn OH_AI_ContextGetThreadNum(context: OH_AI_ContextHandle) -> i32 {
    (*context.cast::<MockContext>()).thread_num
}

pub unsafe fn OH_AI_ContextSetThreadAffinityMode(context: OH_AI_ContextHandle, mode: c_int) {
    (*context.cast::<MockContext>()).affinity_mode = mode;
}

pub unsafe fn OH_AI_ContextGetThreadAffinityMode(context: OH_AI_ContextHandle) -> c_int {
    (*context.cast::<MockContext>()).affinity_mode
}

pub unsafe fn OH_AI_ContextSetThreadAffinityCoreList(
    context: OH_AI_ContextHandle,
    core_list: *const i32,
    core_num: usize,
) {
    let ctx = &mut *context.cast::<MockContext>();
    if core_list.is_null() || core_num == 0 {
        ctx.core_list.clear();
    } else {
        ctx.core_list = std::slice::from_raw_parts(core_list, core_num).to_vec();
    }
}

pub unsafe fn OH_AI_ContextGetThreadAffinityCoreList(
    context: OH_AI_ContextHandle,
    core_num: *mut usize,
) -> *const i32 {
    let ctx = &*context.cast::<MockContext>();
    *core_num = ctx.core_list.len();
    if ctx.core_list.is_empty() {
        std::ptr::null()
    } else {
        ctx.core_list.as_ptr()
    }
}

pub unsafe fn OH_AI_ContextSetEnableParallel(context: OH_AI_ContextHandle, is_parallel: bool) {
    (*context.cast::<MockContext>()).parallel = is_parallel;
}

pub unsafe fn OH_AI_ContextGetEnableParallel(context: OH_AI_ContextHandle) -> bool {
    (*context.cast::<MockContext>()).parallel
}

pub unsafe fn OH_AI_ContextAddDeviceInfo(
    context: OH_AI_ContextHandle,
    device_info: OH_AI_DeviceInfoHandle,
) {
    let ctx = &mut *context.cast::<MockContext>();
    let dev = *Box::from_raw(device_info.cast::<MockDevice>());
    ctx.devices.push(dev);
}

pub unsafe fn OH_AI_DeviceInfoCreate(device_type: OH_AI_DeviceType) -> OH_AI_DeviceInfoHandle {
    with_stats(|s| s.devices_created += 1);
    Box::into_raw(Box::new(MockDevice {
        device_type,
        provider: None,
        provider_device: None,
        fp16: false,
        frequency: 3,
        device_id: 0,
        perf_mode: OH_AI_PerformanceMode_OH_AI_PERFORMANCE_NONE,
        priority: OH_AI_Priority_OH_AI_PRIORITY_NONE,
        extensions: Vec::new(),
    }))
    .cast()
}

pub unsafe fn OH_AI_DeviceInfoDestroy(device_info: *mut OH_AI_DeviceInfoHandle) {
    if !device_info.is_null() && !(*device_info).is_null() {
        drop(Box::from_raw((*device_info).cast::<MockDevice>()));
        with_stats(|s| s.devices_destroyed += 1);
        *device_info = std::ptr::null_mut();
    }
}

pub unsafe fn OH_AI_DeviceInfoSetProvider(
    device_info: OH_AI_DeviceInfoHandle,
    provider: *const c_char,
) {
    (*device_info.cast::<MockDevice>()).provider = Some(CStr::from_ptr(provider).to_owned());
}

pub unsafe fn OH_AI_DeviceInfoGetProvider(device_info: OH_AI_DeviceInfoHandle) -> *const c_char {
    (*device_info.cast::<MockDevice>())
        .provider
        .as_ref()
        .map_or(std::ptr::null(), |s| s.as_ptr())
}

pub unsafe fn OH_AI_DeviceInfoSetProviderDevice(
    device_info: OH_AI_DeviceInfoHandle,
    device: *const c_char,
) {
    (*device_info.cast::<MockDevice>()).provider_device = Some(CStr::from_ptr(device).to_owned());
}

pub unsafe fn OH_AI_DeviceInfoGetProviderDevice(
    device_info: OH_AI_DeviceInfoHandle,
) -> *const c_char {
    (*device_info.cast::<MockDevice>())
        .provider_device
        .as_ref()
        .map_or(std::ptr::null(), |s| s.as_ptr())
}

pub unsafe fn OH_AI_DeviceInfoGetDeviceType(
    device_info: OH_AI_DeviceInfoHandle,
) -> OH_AI_DeviceType {
    (*device_info.cast::<MockDevice>()).device_type
}

pub unsafe fn OH_AI_DeviceInfoSetEnableFP16(device_info: OH_AI_DeviceInfoHandle, is_fp16: bool) {
    (*device_info.cast::<MockDevice>()).fp16 = is_fp16;
}

pub unsafe fn OH_AI_DeviceInfoGetEnableFP16(device_info: OH_AI_DeviceInfoHandle) -> bool {
    (*device_info.cast::<MockDevice>()).fp16
}

pub unsafe fn OH_AI_DeviceInfoSetFrequency(device_info: OH_AI_DeviceInfoHandle, frequency: c_int) {
    (*device_info.cast::<MockDevice>()).frequency = frequency;
}

pub unsafe fn OH_AI_DeviceInfoGetFrequency(device_info: OH_AI_DeviceInfoHandle) -> c_int {
    (*device_info.cast::<MockDevice>()).frequency
}

pub unsafe fn OH_AI_GetAllNNRTDeviceDescs(num: *mut usize) -> *mut NNRTDeviceDesc {
    with_stats(|s| s.nnrt_descs_created += 1);
    let list = Box::new(MockNnrtDescList {
        items: vec![
            MockNnrtDescItem {
                id: 101,
                name: CString::new("NPU_0").unwrap(),
                device_type: OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_ACCELERATOR,
            },
            MockNnrtDescItem {
                id: 102,
                name: CString::new("GPU_0").unwrap(),
                device_type: OH_AI_NNRTDeviceType_OH_AI_NNRTDEVICE_GPU,
            },
        ],
    });
    *num = list.items.len();
    Box::into_raw(list).cast()
}

pub unsafe fn OH_AI_GetElementOfNNRTDeviceDescs(
    descs: *mut NNRTDeviceDesc,
    index: usize,
) -> *mut NNRTDeviceDesc {
    let list = &mut *descs.cast::<MockNnrtDescList>();
    (&mut list.items[index] as *mut MockNnrtDescItem).cast()
}

pub unsafe fn OH_AI_DestroyAllNNRTDeviceDescs(desc: *mut *mut NNRTDeviceDesc) {
    if !desc.is_null() && !(*desc).is_null() {
        drop(Box::from_raw((*desc).cast::<MockNnrtDescList>()));
        with_stats(|s| s.nnrt_descs_destroyed += 1);
        *desc = std::ptr::null_mut();
    }
}

pub unsafe fn OH_AI_GetDeviceIdFromNNRTDeviceDesc(desc: *const NNRTDeviceDesc) -> usize {
    (*desc.cast::<MockNnrtDescItem>()).id
}

pub unsafe fn OH_AI_GetNameFromNNRTDeviceDesc(desc: *const NNRTDeviceDesc) -> *const c_char {
    (*desc.cast::<MockNnrtDescItem>()).name.as_ptr()
}

pub unsafe fn OH_AI_GetTypeFromNNRTDeviceDesc(desc: *const NNRTDeviceDesc) -> OH_AI_NNRTDeviceType {
    (*desc.cast::<MockNnrtDescItem>()).device_type
}

pub unsafe fn OH_AI_CreateNNRTDeviceInfoByName(name: *const c_char) -> OH_AI_DeviceInfoHandle {
    if cstr_to_string(name) == "missing" {
        return std::ptr::null_mut();
    }
    let handle = OH_AI_DeviceInfoCreate(OH_AI_DeviceType_OH_AI_DEVICETYPE_NNRT);
    (*handle.cast::<MockDevice>()).device_id = 101;
    handle
}

pub unsafe fn OH_AI_CreateNNRTDeviceInfoByType(
    _type_: OH_AI_NNRTDeviceType,
) -> OH_AI_DeviceInfoHandle {
    let handle = OH_AI_DeviceInfoCreate(OH_AI_DeviceType_OH_AI_DEVICETYPE_NNRT);
    (*handle.cast::<MockDevice>()).device_id = 102;
    handle
}

pub unsafe fn OH_AI_DeviceInfoSetDeviceId(device_info: OH_AI_DeviceInfoHandle, device_id: usize) {
    (*device_info.cast::<MockDevice>()).device_id = device_id;
}

pub unsafe fn OH_AI_DeviceInfoGetDeviceId(device_info: OH_AI_DeviceInfoHandle) -> usize {
    (*device_info.cast::<MockDevice>()).device_id
}

pub unsafe fn OH_AI_DeviceInfoSetPerformanceMode(
    device_info: OH_AI_DeviceInfoHandle,
    mode: OH_AI_PerformanceMode,
) {
    (*device_info.cast::<MockDevice>()).perf_mode = mode;
}

pub unsafe fn OH_AI_DeviceInfoGetPerformanceMode(
    device_info: OH_AI_DeviceInfoHandle,
) -> OH_AI_PerformanceMode {
    (*device_info.cast::<MockDevice>()).perf_mode
}

pub unsafe fn OH_AI_DeviceInfoSetPriority(
    device_info: OH_AI_DeviceInfoHandle,
    priority: OH_AI_Priority,
) {
    (*device_info.cast::<MockDevice>()).priority = priority;
}

#[cfg(feature = "api-23")]
pub unsafe fn OH_AI_DeviceInfoGetPriority(device_info: OH_AI_DeviceInfoHandle) -> OH_AI_Priority {
    (*device_info.cast::<MockDevice>()).priority
}

pub unsafe fn OH_AI_DeviceInfoAddExtension(
    device_info: OH_AI_DeviceInfoHandle,
    name: *const c_char,
    value: *const c_char,
    value_size: usize,
) -> OH_AI_Status {
    let dev = &mut *device_info.cast::<MockDevice>();
    let bytes = if value.is_null() || value_size == 0 {
        Vec::new()
    } else {
        std::slice::from_raw_parts(value.cast::<u8>(), value_size).to_vec()
    };
    dev.extensions.push((cstr_to_string(name), bytes));
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

pub unsafe fn OH_AI_TensorCreate(
    name: *const c_char,
    type_: OH_AI_DataType,
    shape: *const i64,
    shape_num: usize,
    data: *const c_void,
    data_len: usize,
) -> OH_AI_TensorHandle {
    with_stats(|s| s.tensors_created += 1);
    let shape_vec = if shape.is_null() || shape_num == 0 {
        Vec::new()
    } else {
        std::slice::from_raw_parts(shape, shape_num).to_vec()
    };
    let owned_data = if !data.is_null() && data_len > 0 {
        Some(std::slice::from_raw_parts(data.cast::<u8>(), data_len).to_vec())
    } else {
        None
    };
    Box::into_raw(Box::new(MockTensor {
        name: CStr::from_ptr(name).to_owned(),
        data_type: type_,
        shape: shape_vec,
        format: OH_AI_Format_OH_AI_FORMAT_NCHW,
        owned_data,
        user_data_ptr: std::ptr::null_mut(),
        user_data_size: 0,
    }))
    .cast()
}

pub unsafe fn OH_AI_TensorDestroy(tensor: *mut OH_AI_TensorHandle) {
    if !tensor.is_null() && !(*tensor).is_null() {
        let t = Box::from_raw((*tensor).cast::<MockTensor>());
        // Simulate MindSpore reading user_data metadata during tensor teardown
        if !t.user_data_ptr.is_null() && t.user_data_size > 0 {
            let _first_byte = *t.user_data_ptr.cast::<u8>();
        }
        drop(t);
        with_stats(|s| s.tensors_destroyed += 1);
        *tensor = std::ptr::null_mut();
    }
}

pub unsafe fn OH_AI_TensorClone(tensor: OH_AI_TensorHandle) -> OH_AI_TensorHandle {
    with_stats(|s| s.tensors_created += 1);
    let src = &*tensor.cast::<MockTensor>();
    Box::into_raw(Box::new(MockTensor {
        name: src.name.clone(),
        data_type: src.data_type,
        shape: src.shape.clone(),
        format: src.format,
        owned_data: src.owned_data.clone(),
        user_data_ptr: std::ptr::null_mut(),
        user_data_size: 0,
    }))
    .cast()
}

pub unsafe fn OH_AI_TensorSetName(tensor: OH_AI_TensorHandle, name: *const c_char) {
    (*tensor.cast::<MockTensor>()).name = CStr::from_ptr(name).to_owned();
}

pub unsafe fn OH_AI_TensorGetName(tensor: OH_AI_TensorHandle) -> *const c_char {
    (*tensor.cast::<MockTensor>()).name.as_ptr()
}

pub unsafe fn OH_AI_TensorSetDataType(tensor: OH_AI_TensorHandle, type_: OH_AI_DataType) {
    (*tensor.cast::<MockTensor>()).data_type = type_;
}

pub unsafe fn OH_AI_TensorGetDataType(tensor: OH_AI_TensorHandle) -> OH_AI_DataType {
    (*tensor.cast::<MockTensor>()).data_type
}

pub unsafe fn OH_AI_TensorSetShape(
    tensor: OH_AI_TensorHandle,
    shape: *const i64,
    shape_num: usize,
) {
    let t = &mut *tensor.cast::<MockTensor>();
    t.shape = if shape.is_null() || shape_num == 0 {
        Vec::new()
    } else {
        std::slice::from_raw_parts(shape, shape_num).to_vec()
    };
}

pub unsafe fn OH_AI_TensorGetShape(
    tensor: OH_AI_TensorHandle,
    shape_num: *mut usize,
) -> *const i64 {
    let t = &*tensor.cast::<MockTensor>();
    *shape_num = t.shape.len();
    if t.shape.is_empty() {
        std::ptr::null()
    } else {
        t.shape.as_ptr()
    }
}

pub unsafe fn OH_AI_TensorSetFormat(tensor: OH_AI_TensorHandle, format: OH_AI_Format) {
    (*tensor.cast::<MockTensor>()).format = format;
}

pub unsafe fn OH_AI_TensorGetFormat(tensor: OH_AI_TensorHandle) -> OH_AI_Format {
    (*tensor.cast::<MockTensor>()).format
}

pub unsafe fn OH_AI_TensorSetData(tensor: OH_AI_TensorHandle, data: *mut c_void) {
    (*tensor.cast::<MockTensor>()).user_data_ptr = data;
}

pub unsafe fn OH_AI_TensorGetData(tensor: OH_AI_TensorHandle) -> *const c_void {
    let t = &*tensor.cast::<MockTensor>();
    if !t.user_data_ptr.is_null() {
        t.user_data_ptr.cast()
    } else if let Some(ref owned) = t.owned_data {
        owned.as_ptr().cast()
    } else {
        std::ptr::null()
    }
}

pub unsafe fn OH_AI_TensorGetMutableData(tensor: OH_AI_TensorHandle) -> *mut c_void {
    let t = &mut *tensor.cast::<MockTensor>();
    if !t.user_data_ptr.is_null() {
        return t.user_data_ptr;
    }
    if t.owned_data.is_none() {
        let len = t.byte_len();
        t.owned_data = Some(vec![0u8; len]);
    }
    t.owned_data.as_mut().unwrap().as_mut_ptr().cast()
}

pub unsafe fn OH_AI_TensorGetElementNum(tensor: OH_AI_TensorHandle) -> i64 {
    (*tensor.cast::<MockTensor>()).shape.iter().product()
}

pub unsafe fn OH_AI_TensorGetDataSize(tensor: OH_AI_TensorHandle) -> usize {
    (*tensor.cast::<MockTensor>()).byte_len()
}

pub unsafe fn OH_AI_TensorSetUserData(
    tensor: OH_AI_TensorHandle,
    data: *mut c_void,
    data_size: usize,
) -> OH_AI_Status {
    if data.is_null() || data_size == 0 {
        return OH_AI_Status_OH_AI_STATUS_LITE_PARAM_INVALID;
    }
    let t = &mut *tensor.cast::<MockTensor>();
    t.user_data_ptr = data;
    t.user_data_size = data_size;
    t.owned_data = None;
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

pub unsafe fn OH_AI_ModelCreate() -> OH_AI_ModelHandle {
    with_stats(|s| s.models_created += 1);
    Box::into_raw(Box::new(MockModel {
        built: false,
        input_ptrs: Vec::new(),
        output_ptrs: Vec::new(),
    }))
    .cast()
}

pub unsafe fn OH_AI_ModelDestroy(model: *mut OH_AI_ModelHandle) {
    if !model.is_null() && !(*model).is_null() {
        let m = Box::from_raw((*model).cast::<MockModel>());
        for mut ptr in m.input_ptrs {
            OH_AI_TensorDestroy(&mut ptr);
        }
        for mut ptr in m.output_ptrs {
            OH_AI_TensorDestroy(&mut ptr);
        }
        with_stats(|s| s.models_destroyed += 1);
        *model = std::ptr::null_mut();
    }
}

unsafe fn populate_mock_model(m: &mut MockModel) {
    for mut ptr in m.input_ptrs.drain(..) {
        OH_AI_TensorDestroy(&mut ptr);
    }
    for mut ptr in m.output_ptrs.drain(..) {
        OH_AI_TensorDestroy(&mut ptr);
    }
    let input = OH_AI_TensorCreate(
        c"input".as_ptr(),
        OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT32,
        [1, 4].as_ptr(),
        2,
        std::ptr::null(),
        0,
    );
    let output = OH_AI_TensorCreate(
        c"output".as_ptr(),
        OH_AI_DataType_OH_AI_DATATYPE_NUMBERTYPE_FLOAT32,
        [1, 4].as_ptr(),
        2,
        std::ptr::null(),
        0,
    );
    m.input_ptrs.push(input);
    m.output_ptrs.push(output);
    m.built = true;
}

pub unsafe fn OH_AI_ModelBuild(
    model: OH_AI_ModelHandle,
    model_data: *const c_void,
    data_size: usize,
    model_type: OH_AI_ModelType,
    _model_context: OH_AI_ContextHandle,
) -> OH_AI_Status {
    if model_data.is_null()
        || data_size == 0
        || model_type != OH_AI_ModelType_OH_AI_MODELTYPE_MINDIR
    {
        return OH_AI_Status_OH_AI_STATUS_LITE_GRAPH_FILE_ERROR;
    }
    populate_mock_model(&mut *model.cast::<MockModel>());
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

pub unsafe fn OH_AI_ModelBuildFromFile(
    model: OH_AI_ModelHandle,
    model_path: *const c_char,
    model_type: OH_AI_ModelType,
    _model_context: OH_AI_ContextHandle,
) -> OH_AI_Status {
    if cstr_to_string(model_path).contains("missing")
        || model_type != OH_AI_ModelType_OH_AI_MODELTYPE_MINDIR
    {
        return OH_AI_Status_OH_AI_STATUS_LITE_GRAPH_FILE_ERROR;
    }
    populate_mock_model(&mut *model.cast::<MockModel>());
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

#[cfg(feature = "api-20")]
pub unsafe fn OH_AI_ModelLoadConfig(
    _model: OH_AI_ModelHandle,
    config_path: *const c_char,
) -> OH_AI_Status {
    with_stats(|s| s.last_loaded_config = Some(cstr_to_string(config_path)));
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

pub unsafe fn OH_AI_ModelResize(
    model: OH_AI_ModelHandle,
    inputs: OH_AI_TensorHandleArray,
    shape_infos: *mut OH_AI_ShapeInfo,
    shape_info_num: usize,
) -> OH_AI_Status {
    let m = &mut *model.cast::<MockModel>();
    if !m.built {
        return OH_AI_Status_OH_AI_STATUS_LITE_UNINITIALIZED_OBJ;
    }
    let infos = std::slice::from_raw_parts(shape_infos, shape_info_num);
    let handles = std::slice::from_raw_parts(inputs.handle_list, inputs.handle_num);
    for (idx, (handle, info)) in handles.iter().zip(infos.iter()).enumerate() {
        OH_AI_TensorSetShape(*handle, info.shape.as_ptr(), info.shape_num);
        if idx < m.output_ptrs.len() {
            OH_AI_TensorSetShape(m.output_ptrs[idx], info.shape.as_ptr(), info.shape_num);
        }
    }
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

pub unsafe fn OH_AI_ModelPredict(
    model: OH_AI_ModelHandle,
    inputs: OH_AI_TensorHandleArray,
    outputs: *mut OH_AI_TensorHandleArray,
    _before: OH_AI_KernelCallBack,
    _after: OH_AI_KernelCallBack,
) -> OH_AI_Status {
    let m = &mut *model.cast::<MockModel>();
    if !m.built {
        return OH_AI_Status_OH_AI_STATUS_LITE_UNINITIALIZED_OBJ;
    }
    let in_handles = std::slice::from_raw_parts(inputs.handle_list, inputs.handle_num);
    if !in_handles.is_empty() && !m.output_ptrs.is_empty() {
        let in_ptr = OH_AI_TensorGetData(in_handles[0]).cast::<u8>();
        let in_len = OH_AI_TensorGetDataSize(in_handles[0]);
        let out_ptr = OH_AI_TensorGetMutableData(m.output_ptrs[0]).cast::<u8>();
        let out_len = OH_AI_TensorGetDataSize(m.output_ptrs[0]);
        if !in_ptr.is_null() && !out_ptr.is_null() && in_len == out_len {
            let src = std::slice::from_raw_parts(in_ptr, in_len);
            let dst = std::slice::from_raw_parts_mut(out_ptr, out_len);
            dst.copy_from_slice(src);
        }
    }
    *outputs = OH_AI_TensorHandleArray {
        handle_num: m.output_ptrs.len(),
        handle_list: m.output_ptrs.as_mut_ptr(),
    };
    OH_AI_Status_OH_AI_STATUS_SUCCESS
}

#[cfg(feature = "api-23")]
pub unsafe fn OH_AI_ModelPredictWithConfig(
    model: OH_AI_ModelHandle,
    inputs: OH_AI_TensorHandleArray,
    outputs: *mut OH_AI_TensorHandleArray,
    config: *const c_char,
    before: OH_AI_KernelCallBack,
    after: OH_AI_KernelCallBack,
) -> OH_AI_Status {
    with_stats(|s| s.last_predict_config = Some(cstr_to_string(config)));
    OH_AI_ModelPredict(model, inputs, outputs, before, after)
}

pub unsafe fn OH_AI_ModelGetInputs(model: OH_AI_ModelHandle) -> OH_AI_TensorHandleArray {
    let m = &mut *model.cast::<MockModel>();
    OH_AI_TensorHandleArray {
        handle_num: m.input_ptrs.len(),
        handle_list: if m.input_ptrs.is_empty() {
            std::ptr::null_mut()
        } else {
            m.input_ptrs.as_mut_ptr()
        },
    }
}

pub unsafe fn OH_AI_ModelGetOutputs(model: OH_AI_ModelHandle) -> OH_AI_TensorHandleArray {
    let m = &mut *model.cast::<MockModel>();
    OH_AI_TensorHandleArray {
        handle_num: m.output_ptrs.len(),
        handle_list: if m.output_ptrs.is_empty() {
            std::ptr::null_mut()
        } else {
            m.output_ptrs.as_mut_ptr()
        },
    }
}

pub unsafe fn OH_AI_ModelGetInputByTensorName(
    model: OH_AI_ModelHandle,
    tensor_name: *const c_char,
) -> OH_AI_TensorHandle {
    let target = CStr::from_ptr(tensor_name);
    let m = &*model.cast::<MockModel>();
    m.input_ptrs
        .iter()
        .copied()
        .find(|&h| CStr::from_ptr(OH_AI_TensorGetName(h)) == target)
        .unwrap_or(std::ptr::null_mut())
}

pub unsafe fn OH_AI_ModelGetOutputByTensorName(
    model: OH_AI_ModelHandle,
    tensor_name: *const c_char,
) -> OH_AI_TensorHandle {
    let target = CStr::from_ptr(tensor_name);
    let m = &*model.cast::<MockModel>();
    m.output_ptrs
        .iter()
        .copied()
        .find(|&h| CStr::from_ptr(OH_AI_TensorGetName(h)) == target)
        .unwrap_or(std::ptr::null_mut())
}

#[path = "../../src/context.rs"]
mod context;
#[path = "../../src/model.rs"]
mod model;
#[path = "../../src/status.rs"]
mod status;
#[path = "../../src/tensor.rs"]
mod tensor;
#[path = "../../src/types.rs"]
mod types;

pub use context::*;
pub use model::*;
pub use status::*;
pub use tensor::*;
pub use types::*;

#[cfg(test)]
mod host_tests {
    use super::*;

    fn reset_stats() {
        with_stats(|s| *s = MockStats::default());
    }

    #[test]
    fn context_and_device_info_raii_and_configuration() {
        reset_stats();
        {
            let mut ctx = Context::new().unwrap();
            ctx.set_thread_num(4);
            assert_eq!(ctx.thread_num(), 4);

            ctx.set_thread_affinity_mode(ThreadAffinityMode::BigCoresFirst);
            assert_eq!(
                ctx.thread_affinity_mode(),
                ThreadAffinityMode::BigCoresFirst
            );

            ctx.set_thread_affinity_core_list(&[4, 5, 6, 7]);
            assert_eq!(ctx.thread_affinity_core_list(), &[4, 5, 6, 7]);

            ctx.set_enable_parallel(true);
            assert!(ctx.is_parallel_enabled());

            let mut cpu = DeviceInfo::cpu().unwrap();
            cpu.set_enable_fp16(true);
            assert!(cpu.is_fp16_enabled());
            assert_eq!(cpu.device_type(), DeviceType::Cpu);

            let mut npu = DeviceInfo::kirin_npu().unwrap();
            npu.set_frequency(NpuFrequency::ExtremePerformance);
            assert_eq!(npu.frequency(), NpuFrequency::ExtremePerformance);
            assert_eq!(npu.device_type(), DeviceType::KirinNpu);

            let mut nnrt = DeviceInfo::nnrt().unwrap();
            nnrt.set_device_id(101);
            nnrt.set_performance_mode(PerformanceMode::High);
            nnrt.set_priority(Priority::High);
            nnrt.add_extension("cache_dir", b"/data/cache").unwrap();
            assert_eq!(nnrt.device_id(), 101);
            assert_eq!(nnrt.performance_mode(), PerformanceMode::High);
            #[cfg(feature = "api-23")]
            assert_eq!(nnrt.priority(), Priority::High);

            ctx.add_device_info(cpu);
            ctx.add_device_info(npu);
            ctx.add_device_info(nnrt);
        }
        with_stats(|s| {
            assert_eq!(s.contexts_created, 1);
            assert_eq!(s.contexts_destroyed, 1);
            assert_eq!(s.devices_created, 3);
            assert_eq!(s.devices_destroyed, 3);
        });
    }

    #[test]
    fn nnrt_device_enumeration_and_lookup() {
        reset_stats();
        let descs = nnrt_device_descs();
        assert_eq!(descs.len(), 2);
        assert_eq!(descs[0].id, 101);
        assert_eq!(descs[0].name, "NPU_0");
        assert_eq!(descs[0].device_type, NnrtDeviceType::Accelerator);
        assert_eq!(descs[1].device_type, NnrtDeviceType::Gpu);

        let by_name = DeviceInfo::nnrt_by_name("NPU_0").unwrap();
        assert_eq!(by_name.device_id(), 101);
        assert!(DeviceInfo::nnrt_by_name("missing").is_err());

        let by_type = DeviceInfo::nnrt_by_type(NnrtDeviceType::Gpu).unwrap();
        assert_eq!(by_type.device_id(), 102);

        drop(by_name);
        drop(by_type);
        with_stats(|s| {
            assert_eq!(s.nnrt_descs_created, 1);
            assert_eq!(s.nnrt_descs_destroyed, 1);
            assert_eq!(s.devices_created, 2);
            assert_eq!(s.devices_destroyed, 2);
        });
    }

    #[test]
    fn model_build_resize_predict_and_user_data_drop_order() {
        reset_stats();
        let mut ctx = Context::new().unwrap();
        ctx.add_device_info(DeviceInfo::cpu().unwrap());

        {
            let mut model = Model::new().unwrap();
            assert_eq!(
                model.predict().err().unwrap().status(),
                Some(Status::LiteUninitializedObj)
            );

            model
                .build(b"fake-mindir-bytes", ModelType::Mindir, &ctx)
                .unwrap();
            assert_eq!(model.inputs().len(), 1);
            assert_eq!(model.outputs().len(), 1);

            let input_ref = model.input_by_name("input").unwrap().unwrap();
            assert_eq!(input_ref.shape(), &[1, 4]);
            assert_eq!(input_ref.data_type(), DataType::Float32);
            assert_eq!(input_ref.data_size(), 16);

            model.resize(&[&[1, 2]]).unwrap();
            assert_eq!(model.inputs().get(0).unwrap().shape(), &[1, 2]);
            assert_eq!(model.inputs().get(0).unwrap().data_size(), 8);

            // Bind user-owned buffer and verify drop order: ModelDestroy reads it safely!
            let payload: Vec<u8> = [1.0f32, 2.5f32]
                .into_iter()
                .flat_map(f32::to_ne_bytes)
                .collect();
            model
                .input_by_name_mut("input")
                .unwrap()
                .unwrap()
                .set_user_data(payload.clone())
                .unwrap();

            let outputs = model.predict().unwrap();
            let out_bytes = outputs.get(0).unwrap().data().unwrap();
            assert_eq!(&out_bytes[..8], &payload[..8]);

            #[cfg(feature = "api-20")]
            model.load_config("/data/local/tmp/model.cfg").unwrap();

            #[cfg(feature = "api-23")]
            {
                let cfg_outputs = model.predict_with_config("key=val").unwrap();
                assert_eq!(cfg_outputs.len(), 1);
            }
        }

        with_stats(|s| {
            assert_eq!(s.models_created, 1);
            assert_eq!(s.models_destroyed, 1);
            assert_eq!(s.tensors_created, s.tensors_destroyed);
        });
    }

    #[test]
    fn standalone_tensor_clone_and_user_data() {
        reset_stats();
        let initial: Vec<u8> = [3.0f32, 4.0f32]
            .into_iter()
            .flat_map(f32::to_ne_bytes)
            .collect();
        {
            let mut tensor = Tensor::new("x", DataType::Float32, &[1, 2], Some(&initial)).unwrap();
            assert_eq!(tensor.name(), Some("x"));
            assert_eq!(tensor.element_num(), 2);
            assert_eq!(tensor.data_size(), 8);
            assert_eq!(tensor.data(), Some(initial.as_slice()));

            tensor.set_format(Format::Nhwc);
            assert_eq!(tensor.format(), Format::Nhwc);

            let cloned = tensor.try_clone().unwrap();
            assert_eq!(cloned.data(), Some(initial.as_slice()));

            let replacement = vec![42u8; 8];
            tensor.set_user_data(replacement.clone()).unwrap();
            assert_eq!(tensor.data(), Some(replacement.as_slice()));
        }
        with_stats(|s| {
            assert_eq!(s.tensors_created, 2);
            assert_eq!(s.tensors_destroyed, 2);
        });
    }
}
