#![doc = include_str!("../README.md")]

pub use ohos_scsi_peripheral_sys as sys;

mod device;
mod error;
mod mapping;
mod response;

pub use device::{Device, Read10Request, ScsiPeripheral, Transfer};
pub use error::{Result, ScsiPeripheralError};
pub use response::{CapacityInfo, CdbResponse, InquiryInfo, Response};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_and_display() {
        let native = ScsiPeripheralError::Native(201);
        assert_eq!(native.code(), Some(201));
        assert!(native.to_string().contains("201"));

        let invalid = ScsiPeripheralError::InvalidArgument("CDB length");
        assert_eq!(invalid.code(), None);
        assert!(invalid.to_string().contains("CDB length"));
    }
}
