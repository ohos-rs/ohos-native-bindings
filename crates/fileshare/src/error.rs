use std::fmt;

use ohos_fileshare_sys::*;

/// Per-URI error code returned when a file-share policy operation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyErrorCode {
    /// The policy is not allowed to be persisted.
    PersistenceForbidden,
    /// The operation mode specified in the policy is invalid.
    InvalidMode,
    /// The URI path specified in the policy is invalid.
    InvalidPath,
    /// The URI does not have persistent permission.
    PermissionNotPersisted,
    /// An unrecognized native policy error code.
    Unknown(u32),
}

#[allow(non_upper_case_globals)]
impl From<u32> for PolicyErrorCode {
    fn from(value: u32) -> Self {
        match value {
            FileShare_PolicyErrorCode_PERSISTENCE_FORBIDDEN => Self::PersistenceForbidden,
            FileShare_PolicyErrorCode_INVALID_MODE => Self::InvalidMode,
            FileShare_PolicyErrorCode_INVALID_PATH => Self::InvalidPath,
            FileShare_PolicyErrorCode_PERMISSION_NOT_PERSISTED => Self::PermissionNotPersisted,
            _ => Self::Unknown(value),
        }
    }
}

impl fmt::Display for PolicyErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PersistenceForbidden => f.write_str("persistence forbidden"),
            Self::InvalidMode => f.write_str("invalid mode"),
            Self::InvalidPath => f.write_str("invalid path"),
            Self::PermissionNotPersisted => f.write_str("permission not persisted"),
            Self::Unknown(code) => write!(f, "unknown policy error ({code})"),
        }
    }
}

/// Failure record for a single URI returned by a file-share policy operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyErrorResult {
    /// Failed URI reported by the system.
    pub uri: String,
    /// Reason code for the policy failure.
    pub code: PolicyErrorCode,
    /// Human-readable diagnostic message from the system, if provided.
    pub message: String,
}

impl fmt::Display for PolicyErrorResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.uri.is_empty(), self.message.is_empty()) {
            (false, false) => write!(f, "{} ({}): {}", self.uri, self.code, self.message),
            (false, true) => write!(f, "{} ({})", self.uri, self.code),
            (true, false) => write!(f, "{}: {}", self.code, self.message),
            (true, true) => write!(f, "{}", self.code),
        }
    }
}

/// Errors returned by OpenHarmony file-share permission APIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileShareError {
    /// Caller lacks the required `ohos.permission.FILE_ACCESS_PERSIST` permission.
    PermissionError,
    /// One or more input parameters are invalid.
    InvalidParameter,
    /// The current device does not support persistent file-share permissions.
    DeviceNotSupported,
    /// The operation is not permitted; contains per-URI failure records when provided by the system.
    OperationNotPermitted(Vec<PolicyErrorResult>),
    /// The target file or directory does not exist.
    NoSuchFileOrDirectory,
    /// Native memory allocation or copy failed.
    OutOfMemory,
    /// Unrecognized native file-management error code.
    Unknown(FileManagement_ErrCode),
    /// An input URI string contained an interior NUL byte.
    NullByteError,
}

impl FileShareError {
    /// Returns the per-URI failure records attached to [`Self::OperationNotPermitted`],
    /// or an empty slice for all other error variants.
    pub fn policy_errors(&self) -> &[PolicyErrorResult] {
        match self {
            Self::OperationNotPermitted(details) => details,
            _ => &[],
        }
    }
}

impl fmt::Display for FileShareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PermissionError => f.write_str("Permission verification failed"),
            Self::InvalidParameter => f.write_str("Invalid input parameter"),
            Self::DeviceNotSupported => f.write_str("Device not supported"),
            Self::OperationNotPermitted(details) => {
                f.write_str("Operation not permitted")?;
                if !details.is_empty() {
                    f.write_str(": ")?;
                    for (i, detail) in details.iter().enumerate() {
                        if i > 0 {
                            f.write_str("; ")?;
                        }
                        write!(f, "{detail}")?;
                    }
                }
                Ok(())
            }
            Self::NoSuchFileOrDirectory => f.write_str("No such file or directory"),
            Self::OutOfMemory => f.write_str("Out of memory"),
            Self::Unknown(code) => write!(f, "Unknown error ({code})"),
            Self::NullByteError => f.write_str("String contains null byte"),
        }
    }
}

impl std::error::Error for FileShareError {}

#[allow(non_upper_case_globals)]
pub(crate) fn error_from_code(code: FileManagement_ErrCode) -> FileShareError {
    match code {
        FileManagement_ErrCode_ERR_PERMISSION_ERROR => FileShareError::PermissionError,
        FileManagement_ErrCode_ERR_INVALID_PARAMETER => FileShareError::InvalidParameter,
        FileManagement_ErrCode_ERR_DEVICE_NOT_SUPPORTED => FileShareError::DeviceNotSupported,
        FileManagement_ErrCode_ERR_EPERM => FileShareError::OperationNotPermitted(Vec::new()),
        FileManagement_ErrCode_ERR_ENOENT => FileShareError::NoSuchFileOrDirectory,
        FileManagement_ErrCode_ERR_ENOMEM => FileShareError::OutOfMemory,
        _ => FileShareError::Unknown(code),
    }
}
