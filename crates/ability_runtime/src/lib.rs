//! Safe Rust bindings for OpenHarmony **AbilityRuntime** (`libability_runtime.so`).
//!
//! Exposes `ApplicationContext` path and metadata queries introduced in API 13+,
//! including `cache_dir`, `bundle_name`, `area_mode` (`api-13`), `bundle_code_dir`
//! / `files_dir` / `temp_dir` / `database_dir` / `preferences_dir` (`api-16`),
//! `resource_dir(module_name)` (`api-20`), `launch_parameter` / `latest_parameter`
//! / `version_code` (`api-21`), `log_file_dir` (`api-22`), and `notify_page_changed`
//! (`api-23`), with automatic output buffer sizing/retry.
//!
//! Raw FFI declarations remain accessible via [`sys`].

pub use ohos_ability_runtime_sys as sys;

mod error;

#[cfg(feature = "api-13")]
pub use error::ErrorCode;
pub use error::{AbilityRuntimeError, Error, Result};

#[cfg(feature = "api-13")]
mod app_context {
    #[cfg(feature = "api-20")]
    use std::ffi::CString;
    use std::os::raw::c_char;

    use ohos_ability_runtime_sys as sys;
    use ohos_ability_runtime_sys::*;
    use ohos_enum_derive::EnumFrom;

    use super::error::{check_status, AbilityRuntimeError, Result};

    /// Encryption area mode of the application (`AbilityRuntime_AreaMode`, API 13+).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
    #[config(
        AbilityRuntime_AreaMode,
        "AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_"
    )]
    pub enum AreaMode {
        #[suffix("EL1")]
        El1,
        #[suffix("EL2")]
        El2,
        #[suffix("EL3")]
        El3,
        #[suffix("EL4")]
        El4,
        #[suffix("EL5")]
        El5,
        #[fallback]
        Other(u32),
    }

    #[cfg(feature = "api-26")]
    fn is_buffer_too_small(status: sys::AbilityRuntime_ErrorCode) -> bool {
        status == sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_BUFFER_TOO_SMALL
    }

    #[cfg(not(feature = "api-26"))]
    fn is_buffer_too_small(_status: sys::AbilityRuntime_ErrorCode) -> bool {
        false
    }

    pub(crate) fn read_app_string(
        mut call: impl FnMut(*mut c_char, i32, *mut i32) -> sys::AbilityRuntime_ErrorCode,
    ) -> Result<String> {
        const INITIAL_CAP: usize = 256;
        const MAX_CAP: usize = 64 * 1024;

        let mut buf = vec![0u8; INITIAL_CAP];
        loop {
            let mut write_len: i32 = 0;
            let buf_size = i32::try_from(buf.len()).unwrap_or(i32::MAX);
            let status = call(buf.as_mut_ptr().cast::<c_char>(), buf_size, &mut write_len);
            if status == sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR {
                let len = usize::try_from(write_len)
                    .ok()
                    .filter(|&n| n <= buf.len())
                    .ok_or(AbilityRuntimeError::InvalidResponse)?;
                let slice = &buf[..len];
                let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
                return String::from_utf8(slice[..end].to_vec())
                    .map_err(|_| AbilityRuntimeError::InvalidUtf8);
            }

            let is_retryable = status
                == sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID
                || is_buffer_too_small(status);
            if is_retryable && buf.len() < MAX_CAP {
                let hinted = usize::try_from(write_len)
                    .ok()
                    .and_then(|n| n.checked_add(1))
                    .filter(|&n| n > buf.len() && n <= MAX_CAP);
                let next_len = hinted.unwrap_or_else(|| (buf.len() * 2).min(MAX_CAP));
                buf.resize(next_len, 0);
                continue;
            }

            return Err(AbilityRuntimeError::Native(status));
        }
    }

    /// Safe wrapper namespace for OpenHarmony `ApplicationContext` C APIs (API 13+).
    pub struct ApplicationContext;

    impl ApplicationContext {
        /// Obtains the application cache directory (`OH_AbilityRuntime_ApplicationContextGetCacheDir`, API 13+).
        pub fn cache_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetCacheDir(buf, size, written)
            })
        }

        /// Obtains the application bundle name (`OH_AbilityRuntime_ApplicationContextGetBundleName`, API 13+).
        pub fn bundle_name() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetBundleName(buf, size, written)
            })
        }

        /// Obtains the application encryption area mode (`OH_AbilityRuntime_ApplicationContextGetAreaMode`, API 13+).
        pub fn area_mode() -> Result<AreaMode> {
            let mut raw = 0;
            // SAFETY: `raw` is a valid writable `AbilityRuntime_AreaMode` out-pointer.
            check_status(unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetAreaMode(&mut raw)
            })?;
            Ok(AreaMode::from(raw))
        }

        /// Obtains the application temp directory (`OH_AbilityRuntime_ApplicationContextGetTempDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn temp_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetTempDir(buf, size, written)
            })
        }

        /// Obtains the application files directory (`OH_AbilityRuntime_ApplicationContextGetFilesDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn files_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetFilesDir(buf, size, written)
            })
        }

        /// Obtains the application database directory (`OH_AbilityRuntime_ApplicationContextGetDatabaseDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn database_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetDatabaseDir(buf, size, written)
            })
        }

        /// Obtains the application preferences directory (`OH_AbilityRuntime_ApplicationContextGetPreferencesDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn preferences_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetPreferencesDir(buf, size, written)
            })
        }

        /// Obtains the application bundle code directory (`OH_AbilityRuntime_ApplicationContextGetBundleCodeDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn bundle_code_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetBundleCodeDir(buf, size, written)
            })
        }

        /// Obtains the application distributed files directory (`OH_AbilityRuntime_ApplicationContextGetDistributedFilesDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn distributed_files_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetDistributedFilesDir(buf, size, written)
            })
        }

        /// Obtains the application cloud file directory (`OH_AbilityRuntime_ApplicationContextGetCloudFileDir`, API 16+).
        #[cfg(feature = "api-16")]
        pub fn cloud_file_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetCloudFileDir(buf, size, written)
            })
        }

        /// Obtains the resource directory of `module_name` (`OH_AbilityRuntime_ApplicationContextGetResourceDir`, API 20+).
        #[cfg(feature = "api-20")]
        pub fn resource_dir(module_name: &str) -> Result<String> {
            let c_module =
                CString::new(module_name).map_err(|_| AbilityRuntimeError::InteriorNul)?;
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetResourceDir(
                    c_module.as_ptr(),
                    buf,
                    size,
                    written,
                )
            })
        }

        /// Obtains the UIAbility launch parameter (`OH_AbilityRuntime_ApplicationContextGetLaunchParameter`, API 21+).
        #[cfg(feature = "api-21")]
        pub fn launch_parameter() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetLaunchParameter(buf, size, written)
            })
        }

        /// Obtains the latest UIAbility launch parameter (`OH_AbilityRuntime_ApplicationContextGetLatestParameter`, API 21+).
        #[cfg(feature = "api-21")]
        pub fn latest_parameter() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetLatestParameter(buf, size, written)
            })
        }

        /// Obtains the application version code (`OH_AbilityRuntime_ApplicationContextGetVersionCode`, API 21+).
        #[cfg(feature = "api-21")]
        pub fn version_code() -> Result<i64> {
            let mut version = 0i64;
            // SAFETY: `version` is a valid writable `i64` out-pointer.
            check_status(unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetVersionCode(&mut version)
            })?;
            Ok(version)
        }

        /// Obtains the application log file directory (`OH_AbilityRuntime_ApplicationContextGetLogFileDir`, API 22+).
        #[cfg(feature = "api-22")]
        pub fn log_file_dir() -> Result<String> {
            read_app_string(|buf, size, written| unsafe {
                sys::OH_AbilityRuntime_ApplicationContextGetLogFileDir(buf, size, written)
            })
        }

        /// Notifies page change for the given window (`OH_AbilityRuntime_ApplicationContextNotifyPageChanged`, API 23+).
        #[cfg(feature = "api-23")]
        pub fn notify_page_changed(target_page_name: &str, window_id: i32) -> Result<()> {
            let len = i32::try_from(target_page_name.len()).map_err(|_| {
                AbilityRuntimeError::InvalidArgument("target_page_name exceeds i32::MAX bytes")
            })?;
            let c_name =
                CString::new(target_page_name).map_err(|_| AbilityRuntimeError::InteriorNul)?;
            // SAFETY: `c_name` is a valid NUL-terminated string of `len` bytes.
            check_status(unsafe {
                sys::OH_AbilityRuntime_ApplicationContextNotifyPageChanged(
                    c_name.as_ptr(),
                    len,
                    window_id,
                )
            })
        }
    }

    /// Convenience alias for [`ApplicationContext::cache_dir`].
    pub fn cache_dir() -> Result<String> {
        ApplicationContext::cache_dir()
    }

    /// Convenience alias for [`ApplicationContext::bundle_name`].
    pub fn bundle_name() -> Result<String> {
        ApplicationContext::bundle_name()
    }

    /// Convenience alias for [`ApplicationContext::area_mode`].
    pub fn area_mode() -> Result<AreaMode> {
        ApplicationContext::area_mode()
    }

    /// Convenience alias for [`ApplicationContext::temp_dir`].
    #[cfg(feature = "api-16")]
    pub fn temp_dir() -> Result<String> {
        ApplicationContext::temp_dir()
    }

    /// Convenience alias for [`ApplicationContext::files_dir`].
    #[cfg(feature = "api-16")]
    pub fn files_dir() -> Result<String> {
        ApplicationContext::files_dir()
    }

    /// Convenience alias for [`ApplicationContext::database_dir`].
    #[cfg(feature = "api-16")]
    pub fn database_dir() -> Result<String> {
        ApplicationContext::database_dir()
    }

    /// Convenience alias for [`ApplicationContext::preferences_dir`].
    #[cfg(feature = "api-16")]
    pub fn preferences_dir() -> Result<String> {
        ApplicationContext::preferences_dir()
    }

    /// Convenience alias for [`ApplicationContext::bundle_code_dir`].
    #[cfg(feature = "api-16")]
    pub fn bundle_code_dir() -> Result<String> {
        ApplicationContext::bundle_code_dir()
    }

    /// Convenience alias for [`ApplicationContext::distributed_files_dir`].
    #[cfg(feature = "api-16")]
    pub fn distributed_files_dir() -> Result<String> {
        ApplicationContext::distributed_files_dir()
    }

    /// Convenience alias for [`ApplicationContext::cloud_file_dir`].
    #[cfg(feature = "api-16")]
    pub fn cloud_file_dir() -> Result<String> {
        ApplicationContext::cloud_file_dir()
    }

    /// Convenience alias for [`ApplicationContext::resource_dir`].
    #[cfg(feature = "api-20")]
    pub fn resource_dir(module_name: &str) -> Result<String> {
        ApplicationContext::resource_dir(module_name)
    }

    /// Convenience alias for [`ApplicationContext::log_file_dir`].
    #[cfg(feature = "api-22")]
    pub fn log_file_dir() -> Result<String> {
        ApplicationContext::log_file_dir()
    }

    #[cfg(test)]
    mod tests {
        use super::super::ErrorCode;
        use super::*;
        use std::cell::Cell;

        #[test]
        fn maps_area_mode_and_error_code_roundtrip() {
            assert_eq!(
                AreaMode::from(sys::AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL2),
                AreaMode::El2
            );
            assert_eq!(
                sys::AbilityRuntime_AreaMode::from(AreaMode::El5),
                sys::AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL5
            );
            assert_eq!(
                ErrorCode::from(
                    sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CONTEXT_NOT_EXIST
                ),
                ErrorCode::ContextNotExist
            );
        }

        #[test]
        fn retries_when_buffer_is_too_small() {
            let calls = Cell::new(0);
            let long_path = "/data/storage/el1/bundle/".to_owned() + &"a".repeat(400);
            let result = read_app_string(|buf, buf_size, write_len| {
                calls.set(calls.get() + 1);
                let bytes = long_path.as_bytes();
                if (buf_size as usize) <= bytes.len() {
                    return sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID;
                }
                // SAFETY: caller allocated `buf_size` bytes.
                unsafe {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf.cast::<u8>(), bytes.len());
                    *buf.add(bytes.len()) = 0;
                    *write_len = bytes.len() as i32;
                }
                sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR
            })
            .unwrap();
            assert_eq!(result, long_path);
            assert_eq!(calls.get(), 2);
        }

        #[test]
        fn stops_retrying_on_non_buffer_param_invalid() {
            let calls = Cell::new(0);
            let err = read_app_string(|_, _, _| {
                calls.set(calls.get() + 1);
                sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID
            })
            .unwrap_err();
            assert_eq!(err.code(), Some(ErrorCode::ParamInvalid));
            assert!(calls.get() > 1);
        }

        #[test]
        fn propagates_context_not_exist_immediately() {
            let calls = Cell::new(0);
            let err = read_app_string(|_, _, _| {
                calls.set(calls.get() + 1);
                sys::AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CONTEXT_NOT_EXIST
            })
            .unwrap_err();
            assert_eq!(err.code(), Some(ErrorCode::ContextNotExist));
            assert_eq!(calls.get(), 1);
        }
    }
}

#[cfg(feature = "api-13")]
pub use app_context::*;
