use std::fmt::{Display, Formatter};

/// Error returned by safe SCSI Peripheral DDK operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScsiPeripheralError {
    /// A native API returned a non-success `ScsiPeripheral_DdkErrCode` value.
    Native(i32),
    /// An argument could not be represented safely and was rejected before the native call.
    InvalidArgument(&'static str),
}

/// Result alias for SCSI Peripheral DDK operations.
pub type Result<T> = std::result::Result<T, ScsiPeripheralError>;

impl ScsiPeripheralError {
    /// Returns the raw native status code when this error originated from the DDK.
    pub const fn code(self) -> Option<i32> {
        match self {
            Self::Native(code) => Some(code),
            Self::InvalidArgument(_) => None,
        }
    }
}

impl Display for ScsiPeripheralError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(code) => write!(f, "SCSI Peripheral DDK error code {code}"),
            Self::InvalidArgument(reason) => write!(f, "invalid argument: {reason}"),
        }
    }
}

impl std::error::Error for ScsiPeripheralError {}
