//! Safe Rust bindings for OpenHarmony **HiDebug** (`libohhidebug.so`).
//!
//! Provides memory and CPU diagnostics including [`system_mem_info`],
//! [`app_native_mem_info`], [`app_memory_limit`], [`system_cpu_usage`],
//! [`app_cpu_usage`], and [`app_thread_cpu_usage`], with API-level gated
//! extensions (`api-14`, `api-20`, `api-21`).
//!
//! Raw FFI declarations remain accessible via [`sys`].

pub use ohos_hidebug_sys as sys;

mod error;

pub use error::{Error, ErrorCode, HiDebugError, Result};

#[cfg(feature = "api-14")]
use error::check_error;

/// System memory statistics in kibibytes (`HiDebug_SystemMemInfo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SystemMemInfo {
    /// Total system memory size, in KiB (`totalMem`).
    pub total_mem: u32,
    /// System free memory size, in KiB (`freeMem`).
    pub free_mem: u32,
    /// System available memory size, in KiB (`availableMem`).
    pub available_mem: u32,
}

impl SystemMemInfo {
    pub(crate) fn from_raw(raw: sys::HiDebug_SystemMemInfo) -> Result<Self> {
        if raw.totalMem == 0 {
            return Err(HiDebugError::SystemUnavailable(
                "OH_HiDebug_GetSystemMemInfo",
            ));
        }
        Ok(Self {
            total_mem: raw.totalMem,
            free_mem: raw.freeMem,
            available_mem: raw.availableMem,
        })
    }
}

/// Application process native memory statistics in kibibytes (`HiDebug_NativeMemInfo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NativeMemInfo {
    /// Proportional set size memory, in KiB.
    pub pss: u32,
    /// Virtual set size memory, in KiB.
    pub vss: u32,
    /// Resident set size memory, in KiB.
    pub rss: u32,
    /// Shared dirty memory, in KiB.
    pub shared_dirty: u32,
    /// Private dirty memory, in KiB.
    pub private_dirty: u32,
    /// Shared clean memory, in KiB.
    pub shared_clean: u32,
    /// Private clean memory, in KiB.
    pub private_clean: u32,
}

impl NativeMemInfo {
    pub(crate) fn from_raw(raw: sys::HiDebug_NativeMemInfo, op: &'static str) -> Result<Self> {
        if raw.pss == 0 && raw.vss == 0 && raw.rss == 0 {
            return Err(HiDebugError::SystemUnavailable(op));
        }
        Ok(Self {
            pss: raw.pss,
            vss: raw.vss,
            rss: raw.rss,
            shared_dirty: raw.sharedDirty,
            private_dirty: raw.privateDirty,
            shared_clean: raw.sharedClean,
            private_clean: raw.privateClean,
        })
    }
}

/// Application process memory limits in kibibytes (`HiDebug_MemoryLimit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemoryLimit {
    /// Limit of resident set size, in KiB (`rssLimit`).
    pub rss_limit: u64,
    /// Limit of virtual memory size, in KiB (`vssLimit`).
    pub vss_limit: u64,
}

impl MemoryLimit {
    pub(crate) fn from_raw(raw: sys::HiDebug_MemoryLimit) -> Result<Self> {
        if raw.rssLimit == 0 && raw.vssLimit == 0 {
            return Err(HiDebugError::SystemUnavailable(
                "OH_HiDebug_GetAppMemoryLimit",
            ));
        }
        Ok(Self {
            rss_limit: raw.rssLimit,
            vss_limit: raw.vssLimit,
        })
    }
}

/// Per-thread CPU usage sample (`HiDebug_ThreadCpuUsage`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreadCpuUsage {
    /// Thread ID (`threadId`).
    pub thread_id: u32,
    /// Thread CPU usage ratio (`cpuUsage`).
    pub cpu_usage: f64,
}

/// Application graphics memory summary in kibibytes (`HiDebug_GraphicsMemorySummary`, API 21).
#[cfg(feature = "api-21")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GraphicsMemorySummary {
    /// GL memory in KiB.
    pub gl: u32,
    /// Graph memory in KiB.
    pub graph: u32,
}

/// Queries system-wide memory sizes in KiB (`OH_HiDebug_GetSystemMemInfo`).
///
/// Returns [`HiDebugError::SystemUnavailable`] when `total_mem == 0`, which
/// indicates a system query failure according to the NDK contract.
pub fn system_mem_info() -> Result<SystemMemInfo> {
    let mut raw = sys::HiDebug_SystemMemInfo {
        totalMem: 0,
        freeMem: 0,
        availableMem: 0,
    };
    // SAFETY: `raw` is a valid writable `HiDebug_SystemMemInfo` out-pointer.
    unsafe { sys::OH_HiDebug_GetSystemMemInfo(&mut raw) };
    SystemMemInfo::from_raw(raw)
}

/// Alias for [`system_mem_info`].
pub fn get_system_mem_info() -> Result<SystemMemInfo> {
    system_mem_info()
}

/// Queries the current application's native memory statistics in KiB (`OH_HiDebug_GetAppNativeMemInfo`).
pub fn app_native_mem_info() -> Result<NativeMemInfo> {
    let mut raw = sys::HiDebug_NativeMemInfo {
        pss: 0,
        vss: 0,
        rss: 0,
        sharedDirty: 0,
        privateDirty: 0,
        sharedClean: 0,
        privateClean: 0,
    };
    // SAFETY: `raw` is a valid writable `HiDebug_NativeMemInfo` out-pointer.
    unsafe { sys::OH_HiDebug_GetAppNativeMemInfo(&mut raw) };
    NativeMemInfo::from_raw(raw, "OH_HiDebug_GetAppNativeMemInfo")
}

/// Queries the current application's native memory statistics with optional 5-minute cache
/// (`OH_HiDebug_GetAppNativeMemInfoWithCache`, API 20).
#[cfg(feature = "api-20")]
pub fn app_native_mem_info_with_cache(force_refresh: bool) -> Result<NativeMemInfo> {
    let mut raw = sys::HiDebug_NativeMemInfo {
        pss: 0,
        vss: 0,
        rss: 0,
        sharedDirty: 0,
        privateDirty: 0,
        sharedClean: 0,
        privateClean: 0,
    };
    // SAFETY: `raw` is a valid writable `HiDebug_NativeMemInfo` out-pointer.
    unsafe { sys::OH_HiDebug_GetAppNativeMemInfoWithCache(&mut raw, force_refresh) };
    NativeMemInfo::from_raw(raw, "OH_HiDebug_GetAppNativeMemInfoWithCache")
}

/// Queries the current application's memory limits in KiB (`OH_HiDebug_GetAppMemoryLimit`).
pub fn app_memory_limit() -> Result<MemoryLimit> {
    let mut raw = sys::HiDebug_MemoryLimit {
        rssLimit: 0,
        vssLimit: 0,
    };
    // SAFETY: `raw` is a valid writable `HiDebug_MemoryLimit` out-pointer.
    unsafe { sys::OH_HiDebug_GetAppMemoryLimit(&mut raw) };
    MemoryLimit::from_raw(raw)
}

/// Queries the application's graphics memory in KiB (`OH_HiDebug_GetGraphicsMemory`, API 14).
#[cfg(feature = "api-14")]
pub fn graphics_memory() -> Result<u32> {
    let mut value = 0u32;
    // SAFETY: `value` is a valid writable `u32` out-pointer.
    check_error(unsafe { sys::OH_HiDebug_GetGraphicsMemory(&mut value) })?;
    Ok(value)
}

/// Queries the application's graphics memory summary in KiB (`OH_HiDebug_GetGraphicsMemorySummary`, API 21).
#[cfg(feature = "api-21")]
pub fn graphics_memory_summary(interval_secs: u32) -> Result<GraphicsMemorySummary> {
    let mut raw = sys::HiDebug_GraphicsMemorySummary { gl: 0, graph: 0 };
    // SAFETY: `raw` is a valid writable out-pointer.
    check_error(unsafe { sys::OH_HiDebug_GetGraphicsMemorySummary(interval_secs, &mut raw) })?;
    Ok(GraphicsMemorySummary {
        gl: raw.gl,
        graph: raw.graph,
    })
}

/// Queries system-wide CPU usage (`OH_HiDebug_GetSystemCpuUsage`).
///
/// Returns [`HiDebugError::SystemUnavailable`] if the native call returns `0.0` or non-finite.
pub fn system_cpu_usage() -> Result<f64> {
    // SAFETY: `OH_HiDebug_GetSystemCpuUsage` takes no arguments.
    let usage = unsafe { sys::OH_HiDebug_GetSystemCpuUsage() };
    if usage <= 0.0 || !usage.is_finite() {
        return Err(HiDebugError::SystemUnavailable(
            "OH_HiDebug_GetSystemCpuUsage",
        ));
    }
    Ok(usage)
}

/// Queries the current process's CPU usage ratio (`OH_HiDebug_GetAppCpuUsage`).
pub fn app_cpu_usage() -> f64 {
    // SAFETY: `OH_HiDebug_GetAppCpuUsage` takes no arguments.
    unsafe { sys::OH_HiDebug_GetAppCpuUsage() }
}

struct ThreadCpuUsageGuard(sys::HiDebug_ThreadCpuUsagePtr);

impl Drop for ThreadCpuUsageGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` was allocated by `OH_HiDebug_GetAppThreadCpuUsage`.
            unsafe { sys::OH_HiDebug_FreeThreadCpuUsage(&mut self.0) };
        }
    }
}

/// Queries CPU usage across all threads of the current application (`OH_HiDebug_GetAppThreadCpuUsage`).
pub fn app_thread_cpu_usage() -> Vec<ThreadCpuUsage> {
    // SAFETY: `OH_HiDebug_GetAppThreadCpuUsage` returns a linked list head or null.
    let guard = ThreadCpuUsageGuard(unsafe { sys::OH_HiDebug_GetAppThreadCpuUsage() });
    let mut result = Vec::new();
    let mut cursor = guard.0;
    while !cursor.is_null() {
        // SAFETY: `cursor` is a valid node in the list owned by `guard`.
        let node = unsafe { &*cursor };
        result.push(ThreadCpuUsage {
            thread_id: node.threadId,
            cpu_usage: node.cpuUsage,
        });
        cursor = node.next;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_total_system_mem_info() {
        let err = SystemMemInfo::from_raw(sys::HiDebug_SystemMemInfo {
            totalMem: 0,
            freeMem: 128,
            availableMem: 256,
        })
        .unwrap_err();
        assert_eq!(
            err,
            HiDebugError::SystemUnavailable("OH_HiDebug_GetSystemMemInfo")
        );

        let ok = SystemMemInfo::from_raw(sys::HiDebug_SystemMemInfo {
            totalMem: 8_388_608,
            freeMem: 1_048_576,
            availableMem: 4_194_304,
        })
        .unwrap();
        assert_eq!(ok.total_mem, 8_388_608);
        assert_eq!(ok.free_mem, 1_048_576);
        assert_eq!(ok.available_mem, 4_194_304);
    }

    #[test]
    fn rejects_zeroed_native_mem_and_memory_limit() {
        assert_eq!(
            NativeMemInfo::from_raw(
                sys::HiDebug_NativeMemInfo {
                    pss: 0,
                    vss: 0,
                    rss: 0,
                    sharedDirty: 0,
                    privateDirty: 0,
                    sharedClean: 0,
                    privateClean: 0,
                },
                "OH_HiDebug_GetAppNativeMemInfo",
            )
            .unwrap_err(),
            HiDebugError::SystemUnavailable("OH_HiDebug_GetAppNativeMemInfo")
        );

        assert_eq!(
            MemoryLimit::from_raw(sys::HiDebug_MemoryLimit {
                rssLimit: 0,
                vssLimit: 0,
            })
            .unwrap_err(),
            HiDebugError::SystemUnavailable("OH_HiDebug_GetAppMemoryLimit")
        );
    }
}
