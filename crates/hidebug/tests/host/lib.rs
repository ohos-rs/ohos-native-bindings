#![allow(
    dead_code,
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    clippy::missing_safety_doc,
    clippy::not_unsafe_ptr_arg_deref
)]

pub extern crate self as ohos_hidebug_sys;

use std::cell::RefCell;

pub const HiDebug_ErrorCode_HIDEBUG_SUCCESS: HiDebug_ErrorCode = 0;
pub const HiDebug_ErrorCode_HIDEBUG_INVALID_ARGUMENT: HiDebug_ErrorCode = 401;
pub const HiDebug_ErrorCode_HIDEBUG_TRACE_CAPTURED_ALREADY: HiDebug_ErrorCode = 11400102;
pub const HiDebug_ErrorCode_HIDEBUG_NO_PERMISSION: HiDebug_ErrorCode = 11400103;
pub const HiDebug_ErrorCode_HIDEBUG_TRACE_ABNORMAL: HiDebug_ErrorCode = 11400104;
pub const HiDebug_ErrorCode_HIDEBUG_NO_TRACE_RUNNING: HiDebug_ErrorCode = 11400105;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_OH_HIDEBUG_TRACE_STORAGE_LIMIT: HiDebug_ErrorCode = 11400120;
#[cfg(feature = "api-20")]
pub const HiDebug_ErrorCode_HIDEBUG_INVALID_SYMBOLIC_PC_ADDRESS: HiDebug_ErrorCode = 11400200;
#[cfg(feature = "api-22")]
pub const HiDebug_ErrorCode_HIDEBUG_NOT_SUPPORTED: HiDebug_ErrorCode = 11400300;
#[cfg(feature = "api-22")]
pub const HiDebug_ErrorCode_HIDEBUG_UNDER_SAMPLING: HiDebug_ErrorCode = 11400301;
#[cfg(feature = "api-22")]
pub const HiDebug_ErrorCode_HIDEBUG_RESOURCE_UNAVAILABLE: HiDebug_ErrorCode = 11400302;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_SUCCESS: HiDebug_ErrorCode = 11400400;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_ARG: HiDebug_ErrorCode = 11400410;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_MAX_DURATION: HiDebug_ErrorCode = 11400411;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_FILTER_SIZE: HiDebug_ErrorCode = 11400412;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_MAX_STACK_DEPTH: HiDebug_ErrorCode = 11400413;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_STATISTICS_INTERVAL: HiDebug_ErrorCode =
    11400414;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_SAMPLE_INTERVAL: HiDebug_ErrorCode = 11400415;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_RESOURCE_TYPE: HiDebug_ErrorCode = 11400416;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_PERMISSION_DENIED: HiDebug_ErrorCode = 11400420;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_ALREADY_STARTED: HiDebug_ErrorCode = 11400421;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_NOT_STARTED: HiDebug_ErrorCode = 11400422;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_PROCESS_OVERLIMIT: HiDebug_ErrorCode = 11400423;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_CONFLICT: HiDebug_ErrorCode = 11400424;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_AUTO_STOPPED_BY_DURATION: HiDebug_ErrorCode = 11400425;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_DAILY_QUOTA_EXCEEDED: HiDebug_ErrorCode = 11400426;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_CPU_OVERLOADED: HiDebug_ErrorCode = 11400427;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_MEM_PRESSURE_CRITICAL: HiDebug_ErrorCode = 11400428;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_STORAGE_PRESSURE_CRITICAL: HiDebug_ErrorCode =
    11400429;
#[cfg(feature = "api-24")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_FAILURE: HiDebug_ErrorCode = 11400430;
#[cfg(feature = "api-26")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_MAX_ASYNC_NESTING_DEPTH: HiDebug_ErrorCode =
    11400431;
#[cfg(feature = "api-26")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_MAX_ASYNC_TASK_STACK_DEPTH: HiDebug_ErrorCode =
    11400432;
#[cfg(feature = "api-26")]
pub const HiDebug_ErrorCode_HIDEBUG_RES_PROF_INVALID_STACK_TRACE_MODE: HiDebug_ErrorCode = 11400433;
pub type HiDebug_ErrorCode = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HiDebug_ThreadCpuUsage {
    pub threadId: u32,
    pub cpuUsage: f64,
    pub next: *mut HiDebug_ThreadCpuUsage,
}
pub type HiDebug_ThreadCpuUsagePtr = *mut HiDebug_ThreadCpuUsage;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HiDebug_SystemMemInfo {
    pub totalMem: u32,
    pub freeMem: u32,
    pub availableMem: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HiDebug_NativeMemInfo {
    pub pss: u32,
    pub vss: u32,
    pub rss: u32,
    pub sharedDirty: u32,
    pub privateDirty: u32,
    pub sharedClean: u32,
    pub privateClean: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HiDebug_MemoryLimit {
    pub rssLimit: u64,
    pub vssLimit: u64,
}

#[cfg(feature = "api-21")]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HiDebug_GraphicsMemorySummary {
    pub gl: u32,
    pub graph: u32,
}

#[derive(Default)]
struct MockState {
    fail_system_mem: bool,
    thread_lists_freed: usize,
}

thread_local! {
    static STATE: RefCell<MockState> = RefCell::new(MockState::default());
}

fn with_state<T>(f: impl FnOnce(&mut MockState) -> T) -> T {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

pub unsafe fn OH_HiDebug_GetSystemMemInfo(info: *mut HiDebug_SystemMemInfo) {
    if with_state(|s| s.fail_system_mem) {
        *info = HiDebug_SystemMemInfo {
            totalMem: 0,
            freeMem: 0,
            availableMem: 0,
        };
    } else {
        *info = HiDebug_SystemMemInfo {
            totalMem: 12_582_912,
            freeMem: 1_048_576,
            availableMem: 5_242_880,
        };
    }
}

pub unsafe fn OH_HiDebug_GetAppNativeMemInfo(info: *mut HiDebug_NativeMemInfo) {
    *info = HiDebug_NativeMemInfo {
        pss: 40_960,
        vss: 120_000,
        rss: 50_000,
        sharedDirty: 1000,
        privateDirty: 2000,
        sharedClean: 3000,
        privateClean: 4000,
    };
}

#[cfg(feature = "api-20")]
pub unsafe fn OH_HiDebug_GetAppNativeMemInfoWithCache(
    info: *mut HiDebug_NativeMemInfo,
    _force_refresh: bool,
) {
    OH_HiDebug_GetAppNativeMemInfo(info);
}

pub unsafe fn OH_HiDebug_GetAppMemoryLimit(limit: *mut HiDebug_MemoryLimit) {
    *limit = HiDebug_MemoryLimit {
        rssLimit: 2_097_152,
        vssLimit: 4_194_304,
    };
}

#[cfg(feature = "api-14")]
pub unsafe fn OH_HiDebug_GetGraphicsMemory(value: *mut u32) -> HiDebug_ErrorCode {
    *value = 32_768;
    HiDebug_ErrorCode_HIDEBUG_SUCCESS
}

#[cfg(feature = "api-21")]
pub unsafe fn OH_HiDebug_GetGraphicsMemorySummary(
    _interval: u32,
    summary: *mut HiDebug_GraphicsMemorySummary,
) -> HiDebug_ErrorCode {
    *summary = HiDebug_GraphicsMemorySummary {
        gl: 16_384,
        graph: 8_192,
    };
    HiDebug_ErrorCode_HIDEBUG_SUCCESS
}

pub unsafe fn OH_HiDebug_GetSystemCpuUsage() -> f64 {
    0.25
}

pub unsafe fn OH_HiDebug_GetAppCpuUsage() -> f64 {
    0.05
}

pub unsafe fn OH_HiDebug_GetAppThreadCpuUsage() -> HiDebug_ThreadCpuUsagePtr {
    let second = Box::into_raw(Box::new(HiDebug_ThreadCpuUsage {
        threadId: 2,
        cpuUsage: 0.02,
        next: std::ptr::null_mut(),
    }));
    Box::into_raw(Box::new(HiDebug_ThreadCpuUsage {
        threadId: 1,
        cpuUsage: 0.03,
        next: second,
    }))
}

pub unsafe fn OH_HiDebug_FreeThreadCpuUsage(ptr: *mut HiDebug_ThreadCpuUsagePtr) {
    if !ptr.is_null() && !(*ptr).is_null() {
        let mut cursor = *ptr;
        while !cursor.is_null() {
            let node = Box::from_raw(cursor);
            cursor = node.next;
        }
        *ptr = std::ptr::null_mut();
        with_state(|s| s.thread_lists_freed += 1);
    }
}

#[path = "../../src/lib.rs"]
mod hidebug;

pub use hidebug::*;

#[cfg(test)]
mod host_tests {
    use super::*;

    #[test]
    fn system_mem_info_checks_zero_total_failure() {
        with_state(|s| *s = MockState::default());
        let info = system_mem_info().unwrap();
        assert_eq!(info.total_mem, 12_582_912);
        assert_eq!(info.available_mem, 5_242_880);

        with_state(|s| s.fail_system_mem = true);
        assert_eq!(
            system_mem_info().unwrap_err(),
            HiDebugError::SystemUnavailable("OH_HiDebug_GetSystemMemInfo")
        );
    }

    #[test]
    fn native_mem_limit_and_thread_cpu_usage_cleanup() {
        with_state(|s| *s = MockState::default());
        assert_eq!(app_native_mem_info().unwrap().pss, 40_960);
        assert_eq!(app_memory_limit().unwrap().rss_limit, 2_097_152);
        assert_eq!(system_cpu_usage().unwrap(), 0.25);

        let threads = app_thread_cpu_usage();
        assert_eq!(threads.len(), 2);
        assert_eq!(threads[0].thread_id, 1);
        assert_eq!(threads[1].thread_id, 2);
        with_state(|s| assert_eq!(s.thread_lists_freed, 1));

        #[cfg(feature = "api-14")]
        assert_eq!(graphics_memory().unwrap(), 32_768);
        #[cfg(feature = "api-20")]
        assert_eq!(app_native_mem_info_with_cache(true).unwrap().rss, 50_000);
        #[cfg(feature = "api-21")]
        assert_eq!(graphics_memory_summary(60).unwrap().gl, 16_384);
    }
}
