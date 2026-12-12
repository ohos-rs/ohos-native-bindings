use std::fmt::{Display, Formatter};

/// Error returned by safe SCSI Peripheral DDK operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScsiPeripheralError {
    /// The process already has an active session.
    AlreadyInitialized,
    /// A native API returned a non-success `ScsiPeripheral_DdkErrCode` value.
    Native(i32),
    /// An argument could not be represented safely and was rejected before the native call.
    InvalidArgument(&'static str),
    /// Inconsistent native output.
    InvalidOutput(&'static str),
    /// The DDK call succeeded but the command, host or driver reported failure.
    CommandFailed(crate::Response),
}

/// Result alias for SCSI Peripheral DDK operations.
pub type Result<T> = std::result::Result<T, ScsiPeripheralError>;

impl ScsiPeripheralError {
    pub(super) fn check(code: i32) -> Result<()> {
        if code == crate::sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            Ok(())
        } else {
            Err(Self::Native(code))
        }
    }

    /// Returns the raw native status code when this error originated from the DDK.
    pub const fn code(&self) -> Option<i32> {
        match self {
            Self::Native(code) => Some(*code),
            _ => None,
        }
    }
}

impl Display for ScsiPeripheralError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyInitialized => f.write_str("DDK already initialized"),
            Self::InvalidOutput(reason) => write!(f, "invalid SCSI output: {reason}"),
            Self::CommandFailed(response) => write!(
                f,
                "SCSI status {:#x}, host {:#x}, driver {:#x}",
                response.status, response.host_status, response.driver_status
            ),
            Self::Native(code) => write!(f, "SCSI Peripheral DDK error code {code}"),
            Self::InvalidArgument(reason) => write!(f, "invalid argument: {reason}"),
        }
    }
}

impl std::error::Error for ScsiPeripheralError {}
