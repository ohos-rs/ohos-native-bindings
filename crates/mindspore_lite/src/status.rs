use std::ffi::CString;
use std::fmt::{Display, Formatter};

use ohos_enum_derive::EnumFrom;
use ohos_mindspore_lite_sys::*;

/// Component code encoded in the upper nibble of an [`OH_AI_Status`](ohos_mindspore_lite_sys::OH_AI_Status).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_CompCode, "OH_AI_CompCode_OH_AI_COMPCODE_")]
pub enum CompCode {
    Core,
    Md,
    Me,
    Mc,
    Lite,
    #[fallback]
    Other(u32),
}

/// MindSpore Lite status code (`OH_AI_Status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(OH_AI_Status, "OH_AI_Status_OH_AI_STATUS_")]
pub enum Status {
    Success,
    CoreFailed,
    LiteError,
    LiteNullptr,
    LiteParamInvalid,
    LiteNoChange,
    LiteSuccessExit,
    LiteMemoryFailed,
    LiteNotSupport,
    LiteThreadpoolError,
    LiteUninitializedObj,
    LiteOutOfTensorRange,
    LiteInputTensorError,
    LiteReentrantError,
    LiteGraphFileError,
    LiteNotFindOp,
    LiteInvalidOpName,
    LiteInvalidOpAttr,
    LiteOpExecuteFailure,
    LiteFormatError,
    LiteInferError,
    LiteInferInvalid,
    LiteInputParamInvalid,
    #[cfg(feature = "api-23")]
    LiteAippNotSupported,
    #[cfg(feature = "api-23")]
    LiteAippInferError,
    #[fallback]
    Unknown(u32),
}

impl Status {
    /// Returns `true` when this status represents `OH_AI_STATUS_SUCCESS`.
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Success)
    }

    /// Returns the raw `OH_AI_Status` integer value.
    #[inline]
    pub fn as_raw(self) -> OH_AI_Status {
        self.into()
    }

    /// Returns the component code encoded in this status.
    #[inline]
    pub fn component_code(self) -> CompCode {
        CompCode::from(self.as_raw() & 0xF000_0000)
    }

    /// Converts [`Status::Success`] into `Ok(())` and any failure status into `Err(MindSporeError::Status(self))`.
    #[inline]
    pub fn into_result(self) -> Result<()> {
        if self.is_success() {
            Ok(())
        } else {
            Err(MindSporeError::Status(self))
        }
    }

    /// Short human-readable description of this status.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::CoreFailed => "core failure",
            Self::LiteError => "common error",
            Self::LiteNullptr => "null pointer",
            Self::LiteParamInvalid => "invalid parameter",
            Self::LiteNoChange => "no change",
            Self::LiteSuccessExit => "success exit",
            Self::LiteMemoryFailed => "memory allocation failed",
            Self::LiteNotSupport => "operation not supported",
            Self::LiteThreadpoolError => "thread pool error",
            Self::LiteUninitializedObj => "uninitialized object",
            Self::LiteOutOfTensorRange => "out of tensor range",
            Self::LiteInputTensorError => "input tensor error",
            Self::LiteReentrantError => "reentrant execution error",
            Self::LiteGraphFileError => "invalid graph file",
            Self::LiteNotFindOp => "operator not found",
            Self::LiteInvalidOpName => "invalid operator name",
            Self::LiteInvalidOpAttr => "invalid operator attribute",
            Self::LiteOpExecuteFailure => "operator execution failure",
            Self::LiteFormatError => "invalid tensor format",
            Self::LiteInferError => "shape inference error",
            Self::LiteInferInvalid => "invalid shape inference",
            Self::LiteInputParamInvalid => "invalid user input parameter",
            #[cfg(feature = "api-23")]
            Self::LiteAippNotSupported => "AIPP not supported",
            #[cfg(feature = "api-23")]
            Self::LiteAippInferError => "AIPP inference error",
            Self::Unknown(_) => "unknown status",
        }
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (0x{:08x})", self.description(), self.as_raw())
    }
}

/// Error type returned by safe MindSpore Lite wrapper operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MindSporeError {
    /// A native MindSpore Lite function returned a non-success [`Status`].
    Status(Status),
    /// A native MindSpore Lite function returned an unexpected null pointer.
    NullPointer(&'static str),
    /// A Rust string or path contained an interior NUL byte.
    InteriorNul,
    /// A caller-supplied argument failed validation before reaching FFI.
    InvalidArgument(&'static str),
}

/// Alias for [`MindSporeError`].
pub type Error = MindSporeError;

/// Result alias for MindSpore Lite operations.
pub type Result<T> = std::result::Result<T, MindSporeError>;

impl MindSporeError {
    /// Returns the native [`Status`] if this error originated from an `OH_AI_Status` code.
    pub const fn status(&self) -> Option<Status> {
        match self {
            Self::Status(status) => Some(*status),
            Self::NullPointer(_) | Self::InteriorNul | Self::InvalidArgument(_) => None,
        }
    }

    /// Returns the raw native status code if this error originated from an `OH_AI_Status`.
    pub fn raw_code(&self) -> Option<OH_AI_Status> {
        self.status().map(Status::as_raw)
    }
}

impl From<Status> for MindSporeError {
    fn from(status: Status) -> Self {
        Self::Status(status)
    }
}

impl Display for MindSporeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Status(status) => write!(f, "MindSpore Lite status error: {status}"),
            Self::NullPointer(op) => write!(f, "MindSpore Lite returned a null pointer in {op}"),
            Self::InteriorNul => f.write_str("string or path contains an interior NUL byte"),
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
        }
    }
}

impl std::error::Error for MindSporeError {}

#[inline]
pub(crate) fn check_status(raw: OH_AI_Status) -> Result<()> {
    Status::from(raw).into_result()
}

#[inline]
pub(crate) fn to_cstring(value: impl AsRef<[u8]>) -> Result<CString> {
    CString::new(value.as_ref()).map_err(|_| MindSporeError::InteriorNul)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_status_roundtrip_and_unknown_fallback() {
        assert_eq!(
            Status::from(OH_AI_Status_OH_AI_STATUS_SUCCESS),
            Status::Success
        );
        assert!(Status::Success.is_success());
        assert_eq!(check_status(OH_AI_Status_OH_AI_STATUS_SUCCESS), Ok(()));

        let err = check_status(OH_AI_Status_OH_AI_STATUS_LITE_PARAM_INVALID).unwrap_err();
        assert_eq!(err.status(), Some(Status::LiteParamInvalid));
        assert_eq!(
            err.raw_code(),
            Some(OH_AI_Status_OH_AI_STATUS_LITE_PARAM_INVALID)
        );
        assert_eq!(Status::LiteParamInvalid.component_code(), CompCode::Lite);

        let unknown = Status::from(0xF000_9999);
        assert_eq!(unknown, Status::Unknown(0xF000_9999));
        assert_eq!(unknown.as_raw(), 0xF000_9999);
        assert!(!unknown.is_success());
    }

    #[cfg(feature = "api-23")]
    #[test]
    fn maps_api_23_aipp_statuses() {
        assert_eq!(
            Status::from(OH_AI_Status_OH_AI_STATUS_LITE_AIPP_NOT_SUPPORTED),
            Status::LiteAippNotSupported
        );
        assert_eq!(
            Status::from(OH_AI_Status_OH_AI_STATUS_LITE_AIPP_INFER_ERROR),
            Status::LiteAippInferError
        );
    }

    #[test]
    fn validates_interior_nul() {
        assert_eq!(to_cstring("model.ms").unwrap().to_bytes(), b"model.ms");
        assert_eq!(to_cstring("bad\0name"), Err(MindSporeError::InteriorNul));
    }
}
