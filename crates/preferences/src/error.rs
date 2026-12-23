use crate::sys;
use std::{ffi::NulError, fmt, num::TryFromIntError};

pub type Result<T> = std::result::Result<T, PreferencesError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreferencesError {
    /// Unmodified status returned by the native Preferences API.
    Native(i32),
    InteriorNul,
    TooManyElements,
    InvalidOutput(&'static str),
    UnsupportedValueType(u32),
    ObserverIdExhausted,
}

impl PreferencesError {
    /// Returns the native status, or None for binding errors.
    pub const fn code(self) -> Option<i32> {
        match self {
            Self::Native(code) => Some(code),
            _ => None,
        }
    }
}

pub(crate) fn check(code: i32) -> Result<()> {
    if code == sys::OH_Preferences_ErrCode_PREFERENCES_OK as i32 {
        Ok(())
    } else {
        Err(PreferencesError::Native(code))
    }
}

impl From<NulError> for PreferencesError {
    fn from(_: NulError) -> Self {
        Self::InteriorNul
    }
}

impl From<TryFromIntError> for PreferencesError {
    fn from(_: TryFromIntError) -> Self {
        Self::TooManyElements
    }
}

impl fmt::Display for PreferencesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native(code) => write!(f, "Preferences error code {code}"),
            Self::InteriorNul => f.write_str("string contains an interior NUL byte"),
            Self::TooManyElements => f.write_str("element count exceeds u32"),
            Self::InvalidOutput(reason) => write!(f, "invalid Preferences output: {reason}"),
            Self::UnsupportedValueType(kind) => {
                write!(f, "unsupported Preferences value type {kind}")
            }
            Self::ObserverIdExhausted => f.write_str("no more observer IDs available"),
        }
    }
}

impl std::error::Error for PreferencesError {}
