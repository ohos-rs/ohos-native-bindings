use std::fmt::{Display, Formatter};

#[cfg(feature = "api-13")]
use ohos_ability_runtime_sys::*;
#[cfg(feature = "api-13")]
use ohos_enum_derive::EnumFrom;

/// Native AbilityRuntime error code (`AbilityRuntime_ErrorCode`, API 13+).
#[cfg(feature = "api-13")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumFrom)]
#[config(
    AbilityRuntime_ErrorCode,
    "AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_"
)]
pub enum ErrorCode {
    NoError,
    #[cfg(feature = "api-15")]
    PermissionDenied,
    ParamInvalid,
    #[cfg(feature = "api-15")]
    NotSupported,
    #[cfg(feature = "api-15")]
    NoSuchAbility,
    #[cfg(feature = "api-15")]
    IncorrectAbilityType,
    #[cfg(feature = "api-26")]
    VisibilityVerificationFailed,
    #[cfg(feature = "api-26")]
    StaticCfgPermission,
    #[cfg(feature = "api-26")]
    CrossUserOperation,
    #[cfg(feature = "api-15")]
    CrowdtestExpired,
    #[cfg(feature = "api-15")]
    WukongMode,
    ContextNotExist,
    #[cfg(feature = "api-15")]
    Controlled,
    #[cfg(feature = "api-15")]
    EdmControlled,
    #[cfg(feature = "api-15")]
    CrossApp,
    #[cfg(feature = "api-15")]
    Internal,
    #[cfg(feature = "api-15")]
    NotTopAbility,
    #[cfg(feature = "api-17")]
    #[alias("AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_VISIBILITY_SETTING_DISABLED")]
    VisibilitySettingDisabled,
    #[cfg(feature = "api-17")]
    MultiAppNotSupported,
    #[cfg(feature = "api-17")]
    InvalidAppInstanceKey,
    #[cfg(feature = "api-17")]
    UpperLimitReached,
    #[cfg(feature = "api-17")]
    #[alias("AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_MULTI_INSTANCE_NOT_SUPPORTED")]
    MultiInstanceNotSupported,
    #[cfg(feature = "api-17")]
    AppInstanceKeyNotSupported,
    #[cfg(feature = "api-21")]
    GetApplicationInfoFailed,
    #[cfg(feature = "api-21")]
    StartTimeout,
    #[cfg(feature = "api-21")]
    MainThreadNotSupported,
    #[cfg(feature = "api-26")]
    NoRunningAbilitiesWithUi,
    #[cfg(feature = "api-26")]
    UpperRateLimit,
    #[cfg(feature = "api-26")]
    UpperConnectionNumberLimit,
    #[cfg(feature = "api-26")]
    PropertyNotFound,
    #[cfg(feature = "api-26")]
    TypeMismatch,
    #[cfg(feature = "api-26")]
    SendRequestFailed,
    #[cfg(feature = "api-26")]
    CrossAppInProcess,
    #[cfg(feature = "api-26")]
    AbilityWrapperInvalid,
    #[cfg(feature = "api-26")]
    MetadataInvalid,
    #[cfg(feature = "api-26")]
    BufferTooSmall,
    #[fallback]
    Other(u32),
}

#[cfg(feature = "api-13")]
impl ErrorCode {
    /// Returns `true` when this code represents `ABILITY_RUNTIME_ERROR_CODE_NO_ERROR`.
    pub const fn is_success(self) -> bool {
        matches!(self, Self::NoError)
    }

    /// Returns the raw integer code.
    #[inline]
    pub fn as_raw(self) -> AbilityRuntime_ErrorCode {
        self.into()
    }
}

#[cfg(feature = "api-13")]
impl Display for ErrorCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?} ({})", self.as_raw())
    }
}

/// Error returned by safe AbilityRuntime operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbilityRuntimeError {
    /// A native AbilityRuntime API returned a non-zero status code.
    Native(u32),
    /// A caller-supplied string contained an interior NUL byte.
    InteriorNul,
    /// A native string buffer contained invalid UTF-8 bytes.
    InvalidUtf8,
    /// A native API returned an inconsistent write length.
    InvalidResponse,
    /// A caller-supplied argument exceeded native integer bounds.
    InvalidArgument(&'static str),
}

/// Alias for [`AbilityRuntimeError`].
pub type Error = AbilityRuntimeError;

/// Result alias for AbilityRuntime operations.
pub type Result<T> = std::result::Result<T, AbilityRuntimeError>;

impl AbilityRuntimeError {
    /// Returns the raw native error code if this error came from `AbilityRuntime_ErrorCode`.
    pub const fn raw_code(&self) -> Option<u32> {
        match self {
            Self::Native(code) => Some(*code),
            Self::InteriorNul
            | Self::InvalidUtf8
            | Self::InvalidResponse
            | Self::InvalidArgument(_) => None,
        }
    }

    /// Maps the native error code to [`ErrorCode`] (API 13+).
    #[cfg(feature = "api-13")]
    #[inline]
    pub fn code(&self) -> Option<ErrorCode> {
        self.raw_code().map(ErrorCode::from)
    }
}

impl Display for AbilityRuntimeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(code) => write!(f, "AbilityRuntime error code {code}"),
            Self::InteriorNul => f.write_str("string contains an interior NUL byte"),
            Self::InvalidUtf8 => f.write_str("native string buffer is not valid UTF-8"),
            Self::InvalidResponse => f.write_str("native API returned an invalid write length"),
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
        }
    }
}

impl std::error::Error for AbilityRuntimeError {}

#[cfg(feature = "api-13")]
#[inline]
pub(crate) fn check_status(raw: AbilityRuntime_ErrorCode) -> Result<()> {
    if raw == AbilityRuntime_ErrorCode_ABILITY_RUNTIME_ERROR_CODE_NO_ERROR {
        Ok(())
    } else {
        Err(AbilityRuntimeError::Native(raw))
    }
}
