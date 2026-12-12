#![doc = include_str!("../README.md")]

pub use ohos_usb_manager_sys as sys;

mod device;
mod error;
mod pipe;

pub use device::UsbDeviceInfo;
pub use error::{Result, UsbManagerError};
pub use pipe::UsbPipe;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_and_display() {
        let native = UsbManagerError::Native(14400001);
        assert_eq!(native.code(), Some(14400001));
        assert!(native.to_string().contains("14400001"));

        let nul = UsbManagerError::InteriorNul;
        assert_eq!(nul.code(), None);
        assert!(nul.to_string().contains("NUL"));
    }
}
