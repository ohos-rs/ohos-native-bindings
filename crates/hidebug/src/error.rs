use std::fmt::{Display, Formatter};

/// Error returned by safe HiDebug operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HiDebugError {
    /// A native HiDebug API returned a non-zero error code (`HiDebug_ErrorCode`).
    Native(u32),
    /// A system telemetry query returned zeroed/empty data indicating system failure.
    SystemUnavailable(&'static str),
}

/// Result alias for HiDebug operations.
pub type Result<T> = std::result::Result<T, HiDebugError>;

impl HiDebugError {
    /// Returns the raw native error code if this error originated from `HiDebug_ErrorCode`.
    pub const fn code(self) -> Option<u32> {
        match self {
            Self::Native(code) => Some(code),
            Self::SystemUnavailable(_) => None,
        }
    }
}

impl Display for HiDebugError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(code) => write!(f, "HiDebug error code {code}"),
            Self::SystemUnavailable(op) => {
                write!(f, "HiDebug system data unavailable in {op}")
            }
        }
    }
}

impl std::error::Error for HiDebugError {}
