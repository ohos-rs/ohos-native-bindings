use std::fmt::{Display, Formatter};

/// Error returned by safe AbilityRuntime operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbilityRuntimeError {
    /// A native AbilityRuntime API returned a non-zero error code (`AbilityRuntime_ErrorCode`).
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

/// Result alias for AbilityRuntime operations.
pub type Result<T> = std::result::Result<T, AbilityRuntimeError>;

impl AbilityRuntimeError {
    /// Returns the raw native error code if this error came from `AbilityRuntime_ErrorCode`.
    pub const fn code(self) -> Option<u32> {
        match self {
            Self::Native(code) => Some(code),
            Self::InteriorNul
            | Self::InvalidUtf8
            | Self::InvalidResponse
            | Self::InvalidArgument(_) => None,
        }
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
