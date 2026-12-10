use std::fmt::{Display, Formatter};

/// Error returned by safe USB Manager operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsbManagerError {
    /// A native API returned a non-success `OH_UsbManager_ErrorCode`.
    Native(u32),
    /// A caller-supplied string contained an interior NUL byte.
    InteriorNul,
    /// An argument could not be represented safely and was rejected before the native call.
    InvalidArgument(&'static str),
}

/// Result alias for USB Manager operations.
pub type Result<T> = std::result::Result<T, UsbManagerError>;

impl UsbManagerError {
    /// Returns the raw native error code when this error originated from the USB Manager.
    pub const fn code(self) -> Option<u32> {
        match self {
            Self::Native(code) => Some(code),
            Self::InteriorNul | Self::InvalidArgument(_) => None,
        }
    }
}

impl Display for UsbManagerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(code) => write!(f, "USB Manager error code {code}"),
            Self::InteriorNul => f.write_str("string contains an interior NUL byte"),
            Self::InvalidArgument(reason) => write!(f, "invalid argument: {reason}"),
        }
    }
}

impl std::error::Error for UsbManagerError {}
