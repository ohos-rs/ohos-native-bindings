use std::fmt::{Display, Formatter};

/// Error returned by safe USB Manager operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsbManagerError {
    /// A native API returned a non-success `OH_UsbManager_ErrorCode`.
    Native(u32),
    /// A caller-supplied string contained an interior NUL byte.
    InteriorNul,
    /// A successful native call returned inconsistent data.
    InvalidOutput(&'static str),
    /// This process already holds or is opening a pipe for this address.
    AlreadyConnected,
}

/// Result alias for USB Manager operations.
pub type Result<T> = std::result::Result<T, UsbManagerError>;

impl UsbManagerError {
    pub(super) fn check(code: u32) -> Result<()> {
        if code == crate::sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
            Ok(())
        } else {
            Err(Self::Native(code))
        }
    }

    /// Returns the raw native error code when this error originated from the USB Manager.
    pub const fn code(self) -> Option<u32> {
        match self {
            Self::Native(code) => Some(code),
            _ => None,
        }
    }
}

impl Display for UsbManagerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(code) => write!(f, "USB Manager error code {code}"),
            Self::InteriorNul => f.write_str("string contains an interior NUL byte"),
            Self::InvalidOutput(reason) => write!(f, "invalid USB Manager output: {reason}"),
            Self::AlreadyConnected => f.write_str("USB device already connected"),
        }
    }
}

impl std::error::Error for UsbManagerError {}
