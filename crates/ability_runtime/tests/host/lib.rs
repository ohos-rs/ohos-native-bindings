#![allow(
    dead_code,
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    clippy::missing_safety_doc,
    clippy::not_unsafe_ptr_arg_deref
)]

pub extern crate self as ohos_ability_runtime_sys;

#[cfg(feature = "api-13")]
use std::ffi::{c_char, CStr};

#[cfg(feature = "api-13")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR: AbilityRuntime_ErrorCode =
    0;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PERMISSION_DENIED:
    AbilityRuntime_ErrorCode = 201;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID:
    AbilityRuntime_ErrorCode = 401;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NOT_SUPPORTED:
    AbilityRuntime_ErrorCode = 801;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_SUCH_ABILITY:
    AbilityRuntime_ErrorCode = 16000001;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_INCORRECT_ABILITY_TYPE:
    AbilityRuntime_ErrorCode = 16000002;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_VISIBILITY_VERIFICATION_FAILED:
    AbilityRuntime_ErrorCode = 16000004;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_STATIC_CFG_PERMISSION:
    AbilityRuntime_ErrorCode = 16000005;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CROSS_USER_OPERATION:
    AbilityRuntime_ErrorCode = 16000006;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CROWDTEST_EXPIRED:
    AbilityRuntime_ErrorCode = 16000008;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_WUKONG_MODE:
    AbilityRuntime_ErrorCode = 16000009;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CONTEXT_NOT_EXIST:
    AbilityRuntime_ErrorCode = 16000011;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CONTROLLED: AbilityRuntime_ErrorCode =
    16000012;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_EDM_CONTROLLED:
    AbilityRuntime_ErrorCode = 16000013;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CROSS_APP: AbilityRuntime_ErrorCode =
    16000018;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_INTERNAL: AbilityRuntime_ErrorCode =
    16000050;
#[cfg(feature = "api-15")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NOT_TOP_ABILITY:
    AbilityRuntime_ErrorCode = 16000053;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_VISIBILITY_SETTING_DISABLED:
    AbilityRuntime_ErrorCode = 16000067;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_MULTI_APP_NOT_SUPPORTED:
    AbilityRuntime_ErrorCode = 16000072;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_INVALID_APP_INSTANCE_KEY:
    AbilityRuntime_ErrorCode = 16000076;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_UPPER_LIMIT_REACHED:
    AbilityRuntime_ErrorCode = 16000077;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_MULTI_INSTANCE_NOT_SUPPORTED:
    AbilityRuntime_ErrorCode = 16000078;
#[cfg(feature = "api-17")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_APP_INSTANCE_KEY_NOT_SUPPORTED:
    AbilityRuntime_ErrorCode = 16000079;
#[cfg(feature = "api-21")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_GET_APPLICATION_INFO_FAILED:
    AbilityRuntime_ErrorCode = 16000081;
#[cfg(feature = "api-21")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_START_TIMEOUT:
    AbilityRuntime_ErrorCode = 16000133;
#[cfg(feature = "api-21")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_MAIN_THREAD_NOT_SUPPORTED:
    AbilityRuntime_ErrorCode = 16000134;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_RUNNING_ABILITIES_WITH_UI:
    AbilityRuntime_ErrorCode = 16000170;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_UPPER_RATE_LIMIT:
    AbilityRuntime_ErrorCode = 16000171;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_UPPER_CONNECTION_NUMBER_LIMIT:
    AbilityRuntime_ErrorCode = 16000172;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PROPERTY_NOT_FOUND:
    AbilityRuntime_ErrorCode = 16000173;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_TYPE_MISMATCH:
    AbilityRuntime_ErrorCode = 16000174;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_SEND_REQUEST_FAILED:
    AbilityRuntime_ErrorCode = 16000175;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_CROSS_APP_IN_PROCESS:
    AbilityRuntime_ErrorCode = 16000176;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_ABILITY_WRAPPER_INVALID:
    AbilityRuntime_ErrorCode = 16000177;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_METADATA_INVALID:
    AbilityRuntime_ErrorCode = 16000178;
#[cfg(feature = "api-26")]
pub const AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_BUFFER_TOO_SMALL:
    AbilityRuntime_ErrorCode = 16000179;
#[cfg(feature = "api-13")]
pub type AbilityRuntime_ErrorCode = u32;

#[cfg(feature = "api-13")]
pub const AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL1: AbilityRuntime_AreaMode = 0;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL2: AbilityRuntime_AreaMode = 1;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL3: AbilityRuntime_AreaMode = 2;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL4: AbilityRuntime_AreaMode = 3;
#[cfg(feature = "api-13")]
pub const AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL5: AbilityRuntime_AreaMode = 4;
#[cfg(feature = "api-13")]
pub type AbilityRuntime_AreaMode = u32;

#[cfg(feature = "api-13")]
unsafe fn write_str(
    value: &str,
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    if buffer.is_null() || write_length.is_null() || buffer_size <= 0 {
        return AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID;
    }
    let bytes = value.as_bytes();
    if (buffer_size as usize) <= bytes.len() {
        return AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast::<u8>(), bytes.len());
    *buffer.add(bytes.len()) = 0;
    *write_length = bytes.len() as i32;
    AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR
}

#[cfg(feature = "api-13")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetCacheDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/base/cache",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-13")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetAreaMode(
    area_mode: *mut AbilityRuntime_AreaMode,
) -> AbilityRuntime_ErrorCode {
    *area_mode = AbilityRuntime_AreaMode_ABILITY_RUNTIME_AREA_MODE_EL2;
    AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR
}

#[cfg(feature = "api-13")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetBundleName(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str("com.example.tonescribe", buffer, buffer_size, write_length)
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetTempDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/base/temp",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetFilesDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/base/files",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetDatabaseDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/database",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetPreferencesDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/base/preferences",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetBundleCodeDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el1/bundle",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetDistributedFilesDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str(
        "/data/storage/el2/distributedfiles",
        buffer,
        buffer_size,
        write_length,
    )
}

#[cfg(feature = "api-16")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetCloudFileDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str("/data/storage/el2/cloud", buffer, buffer_size, write_length)
}

#[cfg(feature = "api-20")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetResourceDir(
    module_name: *const c_char,
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    let module = CStr::from_ptr(module_name).to_str().unwrap();
    if module == "missing" {
        return AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_PARAM_INVALID;
    }
    let path = format!("/data/storage/el1/bundle/{module}/resources/resfile");
    write_str(&path, buffer, buffer_size, write_length)
}

#[cfg(feature = "api-21")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetLaunchParameter(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str("{}", buffer, buffer_size, write_length)
}

#[cfg(feature = "api-21")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetLatestParameter(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str("{}", buffer, buffer_size, write_length)
}

#[cfg(feature = "api-21")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetVersionCode(
    version_code: *mut i64,
) -> AbilityRuntime_ErrorCode {
    *version_code = 1000200;
    AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR
}

#[cfg(feature = "api-22")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextGetLogFileDir(
    buffer: *mut c_char,
    buffer_size: i32,
    write_length: *mut i32,
) -> AbilityRuntime_ErrorCode {
    write_str("/data/storage/el2/log", buffer, buffer_size, write_length)
}

#[cfg(feature = "api-23")]
pub unsafe fn OH_AbilityRuntime_ApplicationContextNotifyPageChanged(
    _target_page_name: *const c_char,
    _target_page_name_length: i32,
    _window_id: i32,
) -> AbilityRuntime_ErrorCode {
    AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR
}

#[path = "../../src/lib.rs"]
mod ability_runtime;

pub use ability_runtime::*;

#[cfg(test)]
mod host_tests {
    #[cfg(feature = "api-13")]
    use super::*;

    #[cfg(feature = "api-13")]
    #[test]
    fn queries_application_context_dirs_and_metadata() {
        assert_eq!(
            ApplicationContext::cache_dir().unwrap(),
            "/data/storage/el2/base/cache"
        );
        assert_eq!(
            ApplicationContext::bundle_name().unwrap(),
            "com.example.tonescribe"
        );
        assert_eq!(ApplicationContext::area_mode().unwrap(), AreaMode::El2);

        #[cfg(feature = "api-16")]
        assert_eq!(
            ApplicationContext::bundle_code_dir().unwrap(),
            "/data/storage/el1/bundle"
        );

        #[cfg(feature = "api-20")]
        {
            assert_eq!(
                ApplicationContext::resource_dir("entry").unwrap(),
                "/data/storage/el1/bundle/entry/resources/resfile"
            );
            assert_eq!(
                ApplicationContext::resource_dir("missing")
                    .unwrap_err()
                    .code(),
                Some(ErrorCode::ParamInvalid)
            );
            assert_eq!(
                ApplicationContext::resource_dir("bad\0mod").unwrap_err(),
                AbilityRuntimeError::InteriorNul
            );
        }

        #[cfg(feature = "api-21")]
        assert_eq!(ApplicationContext::version_code().unwrap(), 1_000_200);
        #[cfg(feature = "api-22")]
        assert_eq!(
            ApplicationContext::log_file_dir().unwrap(),
            "/data/storage/el2/log"
        );
    }
}
