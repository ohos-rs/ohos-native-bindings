use crate::{sys, Result, ScsiPeripheralError};

/// Result of a SCSI command (`ScsiPeripheral_Response`), with the sense buffer
/// truncated to the bytes the device actually returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// SCSI status (`ScsiPeripheral_Status`).
    pub status: u32,
    /// Masked status used by Linux SG interfaces.
    pub masked_status: u8,
    /// Message status.
    pub message_status: u8,
    /// Auto-sense bytes, or the actual data phase for REQUEST SENSE.
    pub sense_data: Vec<u8>,
    /// Host adapter status.
    pub host_status: u16,
    /// Driver status.
    pub driver_status: u16,
    /// Residual transfer length reported by the driver.
    pub residual: i32,
    /// Command execution duration, in milliseconds.
    pub duration: u32,
}

impl Response {
    pub(super) fn from_raw(
        raw: &sys::ScsiPeripheral_Response,
        request_sense: Option<u8>,
    ) -> Result<Self> {
        let failed = raw.status != sys::ScsiPeripheral_Status_SCSIPERIPHERAL_STATUS_GOOD
            || raw.hostStatus != 0
            || raw.driverStatus != 0
            || raw.msgStatus != 0;
        let sense_len = match request_sense {
            // REQUEST SENSE uses the data phase, so sbLenWr may be zero.
            Some(length) if !failed => usize::try_from(raw.resId)
                .ok()
                .and_then(|residual| usize::from(length).checked_sub(residual))
                .filter(|&n| n <= raw.senseData.len())
                .ok_or(ScsiPeripheralError::InvalidOutput("invalid sense residual"))?,
            _ => usize::from(raw.sbLenWr).min(raw.senseData.len()),
        };
        let response = Self {
            status: raw.status,
            masked_status: raw.maskedStatus,
            message_status: raw.msgStatus,
            sense_data: raw.senseData[..sense_len].to_vec(),
            host_status: raw.hostStatus,
            driver_status: raw.driverStatus,
            residual: raw.resId,
            duration: raw.duration,
        };
        if failed {
            Err(ScsiPeripheralError::CommandFailed(response))
        } else {
            Ok(response)
        }
    }
}

/// Result of [`crate::Device::inquiry`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InquiryInfo {
    /// SCSI peripheral device type.
    pub device_type: u8,
    /// Vendor identification, trimmed of padding.
    pub vendor: String,
    /// Product identification, trimmed of padding.
    pub product: String,
    /// Product revision, trimmed of padding.
    pub revision: String,
    /// Raw inquiry data returned by the device.
    pub data: Vec<u8>,
    /// Underlying command response.
    pub response: Response,
}

/// Result of [`crate::Device::read_capacity_10`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapacityInfo {
    /// Address of the last logical block.
    pub lb_address: u32,
    /// Size of a single logical block, in bytes.
    pub lb_length: u32,
}

/// Result of [`crate::Device::send_request_by_cdb`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CdbResponse {
    /// Underlying command response.
    pub response: Response,
    /// Number of bytes transferred through the data buffer.
    pub transferred_length: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_explicit_sense_data_from_auto_sense() {
        // SAFETY: the generated response consists of integer fields and a byte array.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        raw.senseData[0] = 0x70;
        raw.resId = 2;
        let response = Response::from_raw(&raw, Some(18)).unwrap();
        assert_eq!(response.sense_data.len(), 16);
        assert_eq!(response.sense_data[0], 0x70);
        assert!(Response::from_raw(&raw, Some(1)).is_err());

        raw.status = sys::ScsiPeripheral_Status_SCSIPERIPHERAL_STATUS_BUSY;
        raw.sbLenWr = 1;
        let Err(ScsiPeripheralError::CommandFailed(response)) = Response::from_raw(&raw, None)
        else {
            panic!("expected a command failure");
        };
        assert_eq!(response.status, raw.status);
        assert_eq!(response.sense_data, [0x70]);
    }
}
