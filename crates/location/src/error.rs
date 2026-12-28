use crate::sys;
use std::fmt;

pub type Result<T> = std::result::Result<T, LocationError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocationError {
    /// Unmodified status returned by the native LocationKit API.
    Native(sys::Location_ResultCode),
    /// Reporting interval was smaller than the minimum of 1 second.
    InvalidInterval(i32),
    /// Native output violated binding preconditions (such as null handle or invalid UTF-8).
    InvalidOutput(&'static str),
    /// Internal callback identifier space was exhausted.
    ObserverIdExhausted,
}

impl LocationError {
    /// Returns the native status code, or `None` for binding errors.
    pub const fn code(self) -> Option<sys::Location_ResultCode> {
        match self {
            Self::Native(code) => Some(code),
            _ => None,
        }
    }
}

pub(crate) fn check(code: sys::Location_ResultCode) -> Result<()> {
    if code == sys::Location_ResultCode_LOCATION_SUCCESS {
        Ok(())
    } else {
        Err(LocationError::Native(code))
    }
}

impl fmt::Display for LocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native(code) => write!(f, "LocationKit error code {code}"),
            Self::InvalidInterval(seconds) => {
                write!(
                    f,
                    "invalid locating interval {seconds}: must be at least 1 second"
                )
            }
            Self::InvalidOutput(reason) => write!(f, "invalid LocationKit output: {reason}"),
            Self::ObserverIdExhausted => f.write_str("no more observer IDs available"),
        }
    }
}

impl std::error::Error for LocationError {}
