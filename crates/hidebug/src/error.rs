use std::fmt::{Display, Formatter};

use ohos_enum_derive::EnumFrom;
use ohos_hidebug_sys::*;

/// Native HiDebug result/error code (`HiDebug_ErrorCode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(HiDebug_ErrorCode, "HiDebug_ErrorCode_HIDEBUG_")]
pub enum ErrorCode {
    Success,
    InvalidArgument,
    TraceCapturedAlready,
    NoPermission,
    TraceAbnormal,
    NoTraceRunning,
    #[cfg(feature = "api-24")]
    #[alias("HiDebug_ErrorCode_OH_HIDEBUG_TRACE_STORAGE_LIMIT")]
    TraceStorageLimit,
    #[cfg(feature = "api-20")]
    InvalidSymbolicPcAddress,
    #[cfg(feature = "api-22")]
    NotSupported,
    #[cfg(feature = "api-22")]
    UnderSampling,
    #[cfg(feature = "api-22")]
    ResourceUnavailable,
    #[cfg(feature = "api-24")]
    ResProfSuccess,
    #[cfg(feature = "api-24")]
    ResProfInvalidArg,
    #[cfg(feature = "api-24")]
    ResProfInvalidMaxDuration,
    #[cfg(feature = "api-24")]
    ResProfInvalidFilterSize,
    #[cfg(feature = "api-24")]
    ResProfInvalidMaxStackDepth,
    #[cfg(feature = "api-24")]
    ResProfInvalidStatisticsInterval,
    #[cfg(feature = "api-24")]
    ResProfInvalidSampleInterval,
    #[cfg(feature = "api-24")]
    ResProfInvalidResourceType,
    #[cfg(feature = "api-24")]
    ResProfPermissionDenied,
    #[cfg(feature = "api-24")]
    ResProfAlreadyStarted,
    #[cfg(feature = "api-24")]
    ResProfNotStarted,
    #[cfg(feature = "api-24")]
    ResProfProcessOverlimit,
    #[cfg(feature = "api-24")]
    ResProfConflict,
    #[cfg(feature = "api-24")]
    ResProfAutoStoppedByDuration,
    #[cfg(feature = "api-24")]
    ResProfDailyQuotaExceeded,
    #[cfg(feature = "api-24")]
    ResProfCpuOverloaded,
    #[cfg(feature = "api-24")]
    ResProfMemPressureCritical,
    #[cfg(feature = "api-24")]
    ResProfStoragePressureCritical,
    #[cfg(feature = "api-24")]
    ResProfFailure,
    #[cfg(feature = "api-26")]
    ResProfInvalidMaxAsyncNestingDepth,
    #[cfg(feature = "api-26")]
    ResProfInvalidMaxAsyncTaskStackDepth,
    #[cfg(feature = "api-26")]
    ResProfInvalidStackTraceMode,
    #[fallback]
    Other(u32),
}

impl ErrorCode {
    /// Returns `true` when this code is `HIDEBUG_SUCCESS`.
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Success)
    }

    /// Returns the raw integer code.
    #[inline]
    pub fn as_raw(self) -> HiDebug_ErrorCode {
        self.into()
    }
}

impl Display for ErrorCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?} ({})", self.as_raw())
    }
}

/// Error returned by safe HiDebug operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiDebugError {
    /// A native HiDebug API returned a non-success [`ErrorCode`].
    Code(ErrorCode),
    /// A system telemetry query returned zeroed/empty data indicating system failure.
    SystemUnavailable(&'static str),
}

/// Alias for [`HiDebugError`].
pub type Error = HiDebugError;

/// Result alias for HiDebug operations.
pub type Result<T> = std::result::Result<T, HiDebugError>;

impl HiDebugError {
    /// Returns the mapped [`ErrorCode`] if this error originated from a native return code.
    pub const fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Code(code) => Some(*code),
            Self::SystemUnavailable(_) => None,
        }
    }

    /// Returns the raw integer error code if this error originated from a native return code.
    #[inline]
    pub fn raw_code(&self) -> Option<HiDebug_ErrorCode> {
        self.code().map(ErrorCode::as_raw)
    }
}

impl Display for HiDebugError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Code(code) => write!(f, "HiDebug error: {code}"),
            Self::SystemUnavailable(op) => {
                write!(f, "HiDebug system data unavailable in {op}")
            }
        }
    }
}

impl std::error::Error for HiDebugError {}

#[cfg(any(feature = "api-14", test))]
#[inline]
pub(crate) fn check_error(raw: HiDebug_ErrorCode) -> Result<()> {
    let code = ErrorCode::from(raw);
    if code.is_success() {
        Ok(())
    } else {
        Err(HiDebugError::Code(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_error_codes_and_fallback() {
        assert_eq!(check_error(HiDebug_ErrorCode_HIDEBUG_SUCCESS), Ok(()));
        let err = check_error(HiDebug_ErrorCode_HIDEBUG_INVALID_ARGUMENT).unwrap_err();
        assert_eq!(err.code(), Some(ErrorCode::InvalidArgument));
        assert_eq!(err.raw_code(), Some(401));

        let unknown = ErrorCode::from(999_999);
        assert_eq!(unknown, ErrorCode::Other(999_999));
        assert_eq!(unknown.as_raw(), 999_999);
    }
}
