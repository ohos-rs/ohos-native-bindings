use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_uint, c_void};
use std::ptr;

use ohos_fileshare_sys::*;

use crate::error::{error_from_code, FileShareError, PolicyErrorCode, PolicyErrorResult};

/// Permission policy describing a target URI and operation mode bitmask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyInfo {
    /// Target file URI (for example, `file://docs/...`).
    pub uri: String,
    /// Bitmask of operation modes to apply (such as read `1` or write `2`).
    pub operation_mode: u32,
}

type PolicyApi = unsafe extern "C" fn(
    policies: *const FileShare_PolicyInfo,
    policy_num: c_uint,
    result: *mut *mut FileShare_PolicyErrorResult,
    result_num: *mut c_uint,
) -> FileManagement_ErrCode;

struct PolicyErrorResultsGuard {
    ptr: *mut FileShare_PolicyErrorResult,
    len: c_uint,
}

impl Drop for PolicyErrorResultsGuard {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: `ptr` and `len` were returned by an `OH_FileShare_*Permission` API
            // and must be released with `OH_FileShare_ReleasePolicyErrorResult`.
            unsafe { OH_FileShare_ReleasePolicyErrorResult(self.ptr, self.len) };
        }
    }
}

struct BoolResultGuard {
    ptr: *mut bool,
}

impl Drop for BoolResultGuard {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: `ptr` was allocated by `OH_FileShare_CheckPersistentPermission`,
            // whose contract requires releasing it with `free()`.
            unsafe { libc::free(self.ptr.cast::<c_void>()) };
        }
    }
}

/// Persists permissions for the given URI policies.
///
/// Requires the `ohos.permission.FILE_ACCESS_PERSIST` permission.
///
/// # Errors
///
/// Returns [`FileShareError::OperationNotPermitted`] containing any per-URI
/// [`PolicyErrorResult`] records reported by the system when one or more
/// policies are rejected, or another [`FileShareError`] if the request fails.
pub fn persist_permission(policies: &[PolicyInfo]) -> Result<(), FileShareError> {
    call_policy_api(policies, OH_FileShare_PersistPermission)
}

/// Revokes persistent permissions for the given URI policies.
///
/// Requires the `ohos.permission.FILE_ACCESS_PERSIST` permission.
///
/// # Errors
///
/// Returns [`FileShareError::OperationNotPermitted`] containing any per-URI
/// [`PolicyErrorResult`] records reported by the system when one or more
/// policies are rejected, or another [`FileShareError`] if the request fails.
pub fn revoke_permission(policies: &[PolicyInfo]) -> Result<(), FileShareError> {
    call_policy_api(policies, OH_FileShare_RevokePermission)
}

/// Activates previously persisted permissions for the given URI policies.
///
/// Requires the `ohos.permission.FILE_ACCESS_PERSIST` permission.
///
/// # Errors
///
/// Returns [`FileShareError::OperationNotPermitted`] containing any per-URI
/// [`PolicyErrorResult`] records reported by the system when one or more
/// policies are rejected, or another [`FileShareError`] if the request fails.
pub fn activate_permission(policies: &[PolicyInfo]) -> Result<(), FileShareError> {
    call_policy_api(policies, OH_FileShare_ActivatePermission)
}

/// Deactivates currently active persistent permissions for the given URI policies.
///
/// Requires the `ohos.permission.FILE_ACCESS_PERSIST` permission.
///
/// # Errors
///
/// Returns [`FileShareError::OperationNotPermitted`] containing any per-URI
/// [`PolicyErrorResult`] records reported by the system when one or more
/// policies are rejected, or another [`FileShareError`] if the request fails.
pub fn deactivate_permission(policies: &[PolicyInfo]) -> Result<(), FileShareError> {
    call_policy_api(policies, OH_FileShare_DeactivatePermission)
}

/// Checks whether persistent permissions exist for each URI policy.
///
/// Requires the `ohos.permission.FILE_ACCESS_PERSIST` permission.
/// Returns one boolean per policy indicating whether persistent permission is granted.
///
/// # Errors
///
/// Returns a [`FileShareError`] if any input URI is invalid or the native check fails.
pub fn check_persistent_permission(policies: &[PolicyInfo]) -> Result<Vec<bool>, FileShareError> {
    let (cstring_uris, raw_policies) = build_raw_policies(policies)?;
    let policy_num =
        c_uint::try_from(raw_policies.len()).map_err(|_| FileShareError::InvalidParameter)?;
    let mut result_ptr: *mut bool = ptr::null_mut();
    let mut result_num: c_uint = 0;

    // SAFETY: `raw_policies` points to `policy_num` valid `FileShare_PolicyInfo` entries
    // whose URI pointers remain valid because `cstring_uris` stays alive until after the call.
    let code = unsafe {
        OH_FileShare_CheckPersistentPermission(
            raw_policies.as_ptr(),
            policy_num,
            &mut result_ptr,
            &mut result_num,
        )
    };
    let _guard = BoolResultGuard { ptr: result_ptr };

    drop(raw_policies);
    drop(cstring_uris);

    if code != FileManagement_ErrCode_ERR_OK {
        return Err(error_from_code(code));
    }

    if result_ptr.is_null() || result_num == 0 {
        return Ok(Vec::new());
    }

    // SAFETY: `OH_FileShare_CheckPersistentPermission` succeeded and wrote `result_num`
    // booleans to `result_ptr`, which remains valid until `_guard` drops.
    let values = unsafe { std::slice::from_raw_parts(result_ptr, result_num as usize) };
    Ok(values.to_vec())
}

fn call_policy_api(policies: &[PolicyInfo], api: PolicyApi) -> Result<(), FileShareError> {
    let (cstring_uris, raw_policies) = build_raw_policies(policies)?;
    let policy_num =
        c_uint::try_from(raw_policies.len()).map_err(|_| FileShareError::InvalidParameter)?;
    let mut result_ptr: *mut FileShare_PolicyErrorResult = ptr::null_mut();
    let mut result_num: c_uint = 0;

    // SAFETY: `raw_policies` points to `policy_num` valid `FileShare_PolicyInfo` entries
    // whose URI pointers remain valid because `cstring_uris` stays alive until after the call.
    let code = unsafe {
        api(
            raw_policies.as_ptr(),
            policy_num,
            &mut result_ptr,
            &mut result_num,
        )
    };
    let _guard = PolicyErrorResultsGuard {
        ptr: result_ptr,
        len: result_num,
    };

    drop(raw_policies);
    drop(cstring_uris);

    if code == FileManagement_ErrCode_ERR_OK {
        Ok(())
    } else if code == FileManagement_ErrCode_ERR_EPERM {
        let details = parse_policy_error_results(result_ptr, result_num);
        Err(FileShareError::OperationNotPermitted(details))
    } else {
        Err(error_from_code(code))
    }
}

fn build_raw_policies(
    policies: &[PolicyInfo],
) -> Result<(Vec<CString>, Vec<FileShare_PolicyInfo>), FileShareError> {
    c_uint::try_from(policies.len()).map_err(|_| FileShareError::InvalidParameter)?;

    let mut cstring_uris = Vec::with_capacity(policies.len());
    for policy in policies {
        if c_uint::try_from(policy.uri.len()).is_err() {
            return Err(FileShareError::InvalidParameter);
        }
        cstring_uris
            .push(CString::new(policy.uri.as_str()).map_err(|_| FileShareError::NullByteError)?);
    }

    let mut raw_policies = Vec::with_capacity(policies.len());
    for (policy, c_uri) in policies.iter().zip(cstring_uris.iter()) {
        let length =
            c_uint::try_from(policy.uri.len()).map_err(|_| FileShareError::InvalidParameter)?;
        raw_policies.push(FileShare_PolicyInfo {
            uri: c_uri.as_ptr().cast_mut(),
            length,
            operationMode: policy.operation_mode as c_uint,
        });
    }

    Ok((cstring_uris, raw_policies))
}

fn parse_policy_error_results(
    ptr: *const FileShare_PolicyErrorResult,
    len: c_uint,
) -> Vec<PolicyErrorResult> {
    if ptr.is_null() || len == 0 {
        return Vec::new();
    }

    // SAFETY: Caller guarantees `ptr` points to `len` initialized `FileShare_PolicyErrorResult`
    // entries whose string pointers remain valid for the duration of this read.
    let raw_results = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    let mut results = Vec::with_capacity(raw_results.len());

    for item in raw_results {
        results.push(PolicyErrorResult {
            uri: cstr_ptr_to_string(item.uri.cast_const()),
            code: PolicyErrorCode::from(item.code),
            message: cstr_ptr_to_string(item.message.cast_const()),
        });
    }

    results
}

fn cstr_ptr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: Caller guarantees non-null pointers refer to NUL-terminated C strings.
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_error_code_maps_known_and_unknown_values() {
        assert_eq!(
            PolicyErrorCode::from(FileShare_PolicyErrorCode_PERSISTENCE_FORBIDDEN),
            PolicyErrorCode::PersistenceForbidden
        );
        assert_eq!(
            PolicyErrorCode::from(FileShare_PolicyErrorCode_INVALID_MODE),
            PolicyErrorCode::InvalidMode
        );
        assert_eq!(
            PolicyErrorCode::from(FileShare_PolicyErrorCode_INVALID_PATH),
            PolicyErrorCode::InvalidPath
        );
        assert_eq!(
            PolicyErrorCode::from(FileShare_PolicyErrorCode_PERMISSION_NOT_PERSISTED),
            PolicyErrorCode::PermissionNotPersisted
        );
        assert_eq!(PolicyErrorCode::from(99), PolicyErrorCode::Unknown(99));
    }

    #[test]
    fn error_from_code_maps_all_known_and_unknown_codes() {
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_PERMISSION_ERROR),
            FileShareError::PermissionError
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_INVALID_PARAMETER),
            FileShareError::InvalidParameter
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_DEVICE_NOT_SUPPORTED),
            FileShareError::DeviceNotSupported
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_EPERM),
            FileShareError::OperationNotPermitted(Vec::new())
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_ENOENT),
            FileShareError::NoSuchFileOrDirectory
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_ENOMEM),
            FileShareError::OutOfMemory
        );
        assert_eq!(
            error_from_code(FileManagement_ErrCode_ERR_UNKNOWN),
            FileShareError::Unknown(FileManagement_ErrCode_ERR_UNKNOWN)
        );
        assert_eq!(error_from_code(12345), FileShareError::Unknown(12345));
    }

    #[test]
    fn policy_errors_returns_details_only_for_operation_not_permitted() {
        let details = vec![PolicyErrorResult {
            uri: "file://docs/a.txt".to_string(),
            code: PolicyErrorCode::PersistenceForbidden,
            message: "URI forbid to be persisted!".to_string(),
        }];
        let err = FileShareError::OperationNotPermitted(details.clone());
        assert_eq!(err.policy_errors(), details.as_slice());

        assert!(FileShareError::OperationNotPermitted(Vec::new())
            .policy_errors()
            .is_empty());
        assert!(FileShareError::PermissionError.policy_errors().is_empty());
        assert!(FileShareError::Unknown(13900042).policy_errors().is_empty());
    }

    #[test]
    fn display_formats_operation_not_permitted_and_unknown_codes() {
        assert_eq!(
            FileShareError::OperationNotPermitted(Vec::new()).to_string(),
            "Operation not permitted"
        );

        let populated = FileShareError::OperationNotPermitted(vec![
            PolicyErrorResult {
                uri: "/storage/Users/currentUser/Download/a.txt".to_string(),
                code: PolicyErrorCode::PersistenceForbidden,
                message: "URI forbid to be persisted!".to_string(),
            },
            PolicyErrorResult {
                uri: "/storage/Users/currentUser/Download/b.txt".to_string(),
                code: PolicyErrorCode::InvalidMode,
                message: String::new(),
            },
        ]);
        assert_eq!(
            populated.to_string(),
            "Operation not permitted: /storage/Users/currentUser/Download/a.txt (persistence forbidden): URI forbid to be persisted!; /storage/Users/currentUser/Download/b.txt (invalid mode)"
        );

        assert_eq!(
            PolicyErrorResult {
                uri: String::new(),
                code: PolicyErrorCode::InvalidPath,
                message: "missing path".to_string(),
            }
            .to_string(),
            "invalid path: missing path"
        );
        assert_eq!(
            PolicyErrorResult {
                uri: String::new(),
                code: PolicyErrorCode::PermissionNotPersisted,
                message: String::new(),
            }
            .to_string(),
            "permission not persisted"
        );
        assert_eq!(
            PolicyErrorResult {
                uri: String::new(),
                code: PolicyErrorCode::Unknown(7),
                message: String::new(),
            }
            .to_string(),
            "unknown policy error (7)"
        );
        assert_eq!(
            FileShareError::PermissionError.to_string(),
            "Permission verification failed"
        );
        assert_eq!(
            FileShareError::InvalidParameter.to_string(),
            "Invalid input parameter"
        );
        assert_eq!(
            FileShareError::DeviceNotSupported.to_string(),
            "Device not supported"
        );
        assert_eq!(
            FileShareError::NoSuchFileOrDirectory.to_string(),
            "No such file or directory"
        );
        assert_eq!(FileShareError::OutOfMemory.to_string(), "Out of memory");
        assert_eq!(
            FileShareError::NullByteError.to_string(),
            "String contains null byte"
        );
        assert_eq!(
            FileShareError::Unknown(13900042).to_string(),
            "Unknown error (13900042)"
        );
    }

    #[test]
    fn build_raw_policies_builds_valid_entries_and_rejects_null_bytes() {
        let (empty_cstrings, empty_raw) = build_raw_policies(&[]).expect("empty policies");
        assert!(empty_cstrings.is_empty());
        assert!(empty_raw.is_empty());

        let policies = vec![
            PolicyInfo {
                uri: "file://docs/a.txt".to_string(),
                operation_mode: 1,
            },
            PolicyInfo {
                uri: "file://docs/b.txt".to_string(),
                operation_mode: 3,
            },
        ];

        let (cstrings, raw) = build_raw_policies(&policies).expect("valid policies");
        assert_eq!(cstrings.len(), 2);
        assert_eq!(raw.len(), 2);
        assert_eq!(raw[0].length, "file://docs/a.txt".len() as c_uint);
        assert_eq!(raw[0].operationMode, 1);
        assert_eq!(
            unsafe { CStr::from_ptr(raw[0].uri) }.to_str().unwrap(),
            "file://docs/a.txt"
        );
        assert_eq!(raw[1].length, "file://docs/b.txt".len() as c_uint);
        assert_eq!(raw[1].operationMode, 3);
        assert_eq!(
            unsafe { CStr::from_ptr(raw[1].uri) }.to_str().unwrap(),
            "file://docs/b.txt"
        );
        drop(raw);
        drop(cstrings);

        let bad_policies = vec![PolicyInfo {
            uri: "file://docs/a\0b.txt".to_string(),
            operation_mode: 1,
        }];
        assert_eq!(
            build_raw_policies(&bad_policies).unwrap_err(),
            FileShareError::NullByteError
        );
    }

    #[test]
    fn parse_policy_error_results_handles_null_empty_valid_lossy_and_null_fields() {
        assert!(parse_policy_error_results(ptr::null(), 0).is_empty());
        assert!(parse_policy_error_results(ptr::null(), 3).is_empty());

        let uri_ok = CString::new("/storage/a.txt").unwrap();
        let msg_ok = CString::new("URI forbid to be persisted!").unwrap();
        let uri_non_utf8 = CString::new(vec![b'/', b'b', b'a', b'd', 0xff, b'.', b't']).unwrap();
        let msg_non_utf8 = CString::new(vec![b'e', b'r', b'r', 0xfe]).unwrap();

        let raw = [
            FileShare_PolicyErrorResult {
                uri: uri_ok.as_ptr().cast_mut(),
                code: FileShare_PolicyErrorCode_PERSISTENCE_FORBIDDEN,
                message: msg_ok.as_ptr().cast_mut(),
            },
            FileShare_PolicyErrorResult {
                uri: uri_non_utf8.as_ptr().cast_mut(),
                code: FileShare_PolicyErrorCode_INVALID_PATH,
                message: msg_non_utf8.as_ptr().cast_mut(),
            },
            FileShare_PolicyErrorResult {
                uri: ptr::null_mut(),
                code: 42,
                message: ptr::null_mut(),
            },
        ];

        assert!(parse_policy_error_results(raw.as_ptr(), 0).is_empty());

        let parsed = parse_policy_error_results(raw.as_ptr(), raw.len() as c_uint);
        assert_eq!(
            parsed,
            vec![
                PolicyErrorResult {
                    uri: "/storage/a.txt".to_string(),
                    code: PolicyErrorCode::PersistenceForbidden,
                    message: "URI forbid to be persisted!".to_string(),
                },
                PolicyErrorResult {
                    uri: "/bad\u{fffd}.t".to_string(),
                    code: PolicyErrorCode::InvalidPath,
                    message: "err\u{fffd}".to_string(),
                },
                PolicyErrorResult {
                    uri: String::new(),
                    code: PolicyErrorCode::Unknown(42),
                    message: String::new(),
                },
            ]
        );
    }
}
