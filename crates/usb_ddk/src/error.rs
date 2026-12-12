use std::fmt::{Display, Formatter};

/// Error returned by safe USB DDK operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsbDdkError {
    /// The process already has an active session.
    AlreadyInitialized,
    /// A native API returned a non-success `UsbDdkErrCode` value.
    Native(i32),
    /// An argument could not be represented safely and was rejected before the native call.
    InvalidArgument(&'static str),
    /// The DDK returned inconsistent output on success.
    InvalidOutput(&'static str),
    /// This value can be either a byte count or a positive native error.
    AmbiguousTransfer(i32),
}

/// Result alias for USB DDK operations.
pub type Result<T> = std::result::Result<T, UsbDdkError>;

impl UsbDdkError {
    pub(super) fn check(code: i32) -> Result<()> {
        if code == crate::sys::UsbDdkErrCode_USB_DDK_SUCCESS {
            Ok(())
        } else {
            Err(Self::Native(code))
        }
    }

    /// Returns the raw native status code when this error originated from the DDK.
    pub const fn code(self) -> Option<i32> {
        match self {
            Self::Native(code) => Some(code),
            Self::AlreadyInitialized => None,
            Self::InvalidArgument(_) | Self::InvalidOutput(_) | Self::AmbiguousTransfer(_) => None,
        }
    }
}

impl Display for UsbDdkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyInitialized => f.write_str("DDK already initialized"),
            Self::Native(code) => write!(f, "USB DDK error code {code}"),
            Self::InvalidOutput(reason) => write!(f, "invalid USB DDK output: {reason}"),
            Self::AmbiguousTransfer(value) => write!(f, "ambiguous USB transfer result {value}"),
            Self::InvalidArgument(reason) => write!(f, "invalid argument: {reason}"),
        }
    }
}

impl std::error::Error for UsbDdkError {}
