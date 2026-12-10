//! Safe Rust bindings for OpenHarmony **SCSI Peripheral DDK** (`libscsi.z.so`).
//!
//! Wraps the SCSI Peripheral DDK introduced in API 18: DDK lifecycle
//! (`init` / `release`), device handles (`Device`), device memory maps
//! (`DeviceMemMap`), and the `Inquiry`, `ReadCapacity10`, `Read10`,
//! `RequestSense`, and `SendRequestByCdb` commands. All items require the
//! `api-18` feature and the `ohos.permission.ACCESS_DDK_SCSI_PERIPHERAL`
//! permission.
//!
//! Raw FFI declarations remain accessible via [`sys`].

pub use ohos_scsi_peripheral_sys as sys;

mod error;

pub use error::{Result, ScsiPeripheralError};

#[cfg(feature = "api-18")]
use std::ffi::CStr;

/// Initializes the SCSI Peripheral DDK.
#[cfg(feature = "api-18")]
pub fn init() -> Result<()> {
    // SAFETY: `OH_ScsiPeripheral_Init` takes no arguments.
    let code = unsafe { sys::OH_ScsiPeripheral_Init() };
    if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
        return Err(ScsiPeripheralError::Native(code));
    }
    Ok(())
}

/// Releases the SCSI Peripheral DDK.
#[cfg(feature = "api-18")]
pub fn release() -> Result<()> {
    // SAFETY: `OH_ScsiPeripheral_Release` takes no arguments.
    let code = unsafe { sys::OH_ScsiPeripheral_Release() };
    if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
        return Err(ScsiPeripheralError::Native(code));
    }
    Ok(())
}

/// Result of a SCSI command (`ScsiPeripheral_Response`), with the sense buffer
/// truncated to the bytes the device actually returned.
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// SCSI status (`ScsiPeripheral_Status`).
    pub status: u32,
    /// Masked status used by Linux SG interfaces.
    pub masked_status: u8,
    /// Message status.
    pub message_status: u8,
    /// Sense data, truncated to `sbLenWr` bytes.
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

#[cfg(feature = "api-18")]
impl Response {
    fn from_raw(raw: &sys::ScsiPeripheral_Response) -> Self {
        let sense_len = (raw.sbLenWr as usize).min(raw.senseData.len());
        Self {
            status: raw.status,
            masked_status: raw.maskedStatus,
            message_status: raw.msgStatus,
            sense_data: raw.senseData[..sense_len].to_vec(),
            host_status: raw.hostStatus,
            driver_status: raw.driverStatus,
            residual: raw.resId,
            duration: raw.duration,
        }
    }
}

/// Data transfer direction for [`Device::send_request_by_cdb`].
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransferDirection {
    /// No data transfer.
    None,
    /// Host to device.
    ToDevice,
    /// Device to host.
    FromDevice,
    /// Bidirectional transfer.
    Bidirectional,
}

/// Parameters of the `Read (10)` command.
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Read10Request {
    /// Start address of the logical block.
    pub lb_address: u32,
    /// Number of consecutive logical blocks to read.
    pub transfer_length: u16,
    /// Control field.
    pub control: u8,
    /// First CDB byte.
    pub byte1: u8,
    /// Sixth CDB byte.
    pub byte6: u8,
    /// Timeout, in milliseconds.
    pub timeout: u32,
}

/// Open SCSI device handle (`ScsiPeripheral_Device`).
#[cfg(feature = "api-18")]
pub struct Device {
    raw: *mut sys::ScsiPeripheral_Device,
    closed: bool,
}

#[cfg(feature = "api-18")]
impl Device {
    /// Opens the SCSI device identified by `device_id` and `interface_index`.
    ///
    /// `device_id` is the USB bus number shifted left by 32 bits and OR-ed with
    /// the device address.
    pub fn open(device_id: u64, interface_index: u8) -> Result<Self> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: `raw` is a valid out-pointer for the device handle.
        let code = unsafe { sys::OH_ScsiPeripheral_Open(device_id, interface_index, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(Self { raw, closed: false })
    }

    /// Closes the device handle.
    pub fn close(mut self) -> Result<()> {
        self.closed = true;
        // SAFETY: `self.raw` is a live handle.
        let code = unsafe { sys::OH_ScsiPeripheral_Close(&mut self.raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(())
    }

    /// Runs the `Inquiry` command.
    pub fn inquiry(
        &self,
        page_code: u8,
        allocation_length: u16,
        control: u8,
        byte1: u8,
        timeout: u32,
    ) -> Result<InquiryInfo> {
        if allocation_length == 0 {
            return Err(ScsiPeripheralError::InvalidArgument(
                "allocation_length must be non-zero",
            ));
        }
        let map = DeviceMemMap::create(self, usize::from(allocation_length))?;
        let mut request = sys::ScsiPeripheral_InquiryRequest {
            pageCode: page_code,
            allocationLength: allocation_length,
            control,
            byte1,
            timeout,
        };
        let mut info = sys::ScsiPeripheral_InquiryInfo {
            deviceType: 0,
            idVendor: [0; sys::SCSIPERIPHERAL_VENDOR_ID_LEN as usize + 1],
            idProduct: [0; sys::SCSIPERIPHERAL_PRODUCT_ID_LEN as usize + 1],
            revProduct: [0; sys::SCSIPERIPHERAL_PRODUCT_REV_LEN as usize + 1],
            data: map.raw,
        };
        // SAFETY: `raw` is a valid writable response out-pointer.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request, inquiry info, and response out-pointers are live
        // and `info.data` points to the memory map created above.
        let code =
            unsafe { sys::OH_ScsiPeripheral_Inquiry(self.raw, &mut request, &mut info, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        // SAFETY: the DDK fills the fixed-size identification arrays with
        // NUL-terminated strings.
        let vendor = unsafe { CStr::from_ptr(info.idVendor.as_ptr()) };
        let product = unsafe { CStr::from_ptr(info.idProduct.as_ptr()) };
        let revision = unsafe { CStr::from_ptr(info.revProduct.as_ptr()) };
        Ok(InquiryInfo {
            device_type: info.deviceType,
            vendor: vendor.to_string_lossy().trim_end().to_owned(),
            product: product.to_string_lossy().trim_end().to_owned(),
            revision: revision.to_string_lossy().trim_end().to_owned(),
            data: map.read_bytes(),
            response: Response::from_raw(&raw),
        })
    }

    /// Runs the `Read Capacity (10)` command.
    pub fn read_capacity_10(
        &self,
        lb_address: u32,
        control: u8,
        byte8: u8,
        timeout: u32,
    ) -> Result<CapacityInfo> {
        let mut request = sys::ScsiPeripheral_ReadCapacityRequest {
            lbAddress: lb_address,
            control,
            byte8,
            timeout,
        };
        let mut capacity = sys::ScsiPeripheral_CapacityInfo {
            lbAddress: 0,
            lbLength: 0,
        };
        // SAFETY: `raw` is a valid writable response out-pointer.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request, capacity, and response out-pointers are live.
        let code = unsafe {
            sys::OH_ScsiPeripheral_ReadCapacity10(self.raw, &mut request, &mut capacity, &mut raw)
        };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(CapacityInfo {
            lb_address: capacity.lbAddress,
            lb_length: capacity.lbLength,
        })
    }

    /// Runs the `Read (10)` command, filling `buffer` with device data.
    ///
    /// Returns the number of bytes transferred into `buffer`.
    pub fn read_10(&self, request: Read10Request, buffer: &mut [u8]) -> Result<u32> {
        if buffer.is_empty() {
            return Err(ScsiPeripheralError::InvalidArgument(
                "read buffer must be non-empty",
            ));
        }
        let map = DeviceMemMap::create(self, buffer.len())?;
        let mut request = sys::ScsiPeripheral_IORequest {
            lbAddress: request.lb_address,
            transferLength: request.transfer_length,
            control: request.control,
            byte1: request.byte1,
            byte6: request.byte6,
            data: map.raw,
            timeout: request.timeout,
        };
        // SAFETY: `raw` is a valid writable response out-pointer.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request and response out-pointers are live and
        // `request.data` points to the memory map created above.
        let code = unsafe { sys::OH_ScsiPeripheral_Read10(self.raw, &mut request, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(map.copy_to(buffer) as u32)
    }

    /// Runs the `Request Sense` command.
    pub fn request_sense(
        &self,
        allocation_length: u8,
        control: u8,
        byte1: u8,
        timeout: u32,
    ) -> Result<Response> {
        let mut request = sys::ScsiPeripheral_RequestSenseRequest {
            allocationLength: allocation_length,
            control,
            byte1,
            timeout,
        };
        // SAFETY: `raw` is a valid writable response out-pointer.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request and response out-pointers are live.
        let code = unsafe { sys::OH_ScsiPeripheral_RequestSense(self.raw, &mut request, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(Response::from_raw(&raw))
    }

    /// Sends an arbitrary SCSI command through its command descriptor block.
    ///
    /// `data` is copied to the device for `ToDevice`, copied back for
    /// `FromDevice`, and round-tripped for `Bidirectional`.
    pub fn send_request_by_cdb(
        &self,
        cdb: &[u8],
        direction: TransferDirection,
        data: Option<&mut [u8]>,
        timeout: u32,
    ) -> Result<CdbResponse> {
        if cdb.is_empty() || cdb.len() > sys::SCSIPERIPHERAL_MAX_CMD_DESC_BLOCK_LEN as usize {
            return Err(ScsiPeripheralError::InvalidArgument(
                "CDB length must be between 1 and 16 bytes",
            ));
        }

        let data = data.filter(|buffer| !buffer.is_empty());
        let mut map = match &data {
            Some(buffer) => Some(DeviceMemMap::create(self, buffer.len())?),
            None => None,
        };

        if let (Some(map), Some(buffer)) = (map.as_mut(), data.as_deref()) {
            if matches!(
                direction,
                TransferDirection::ToDevice | TransferDirection::Bidirectional
            ) {
                map.write_bytes(buffer)?;
            }
        }

        let mut command_descriptor_block =
            [0u8; sys::SCSIPERIPHERAL_MAX_CMD_DESC_BLOCK_LEN as usize];
        command_descriptor_block[..cdb.len()].copy_from_slice(cdb);
        let mut request = sys::ScsiPeripheral_Request {
            commandDescriptorBlock: command_descriptor_block,
            cdbLength: cdb.len() as u8,
            dataTransferDirection: match direction {
                TransferDirection::None => -1,
                TransferDirection::ToDevice => -2,
                TransferDirection::FromDevice => -3,
                TransferDirection::Bidirectional => -4,
            },
            data: map.as_ref().map_or(std::ptr::null_mut(), |map| map.raw),
            timeout,
        };
        // SAFETY: `raw` is a valid writable response out-pointer.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request and response out-pointers are live and
        // `request.data` points to the memory map created above, if any.
        let code =
            unsafe { sys::OH_ScsiPeripheral_SendRequestByCdb(self.raw, &mut request, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }

        let transferred_length = match (&map, direction) {
            (Some(map), TransferDirection::FromDevice | TransferDirection::Bidirectional) => {
                let buffer = data.ok_or(ScsiPeripheralError::InvalidArgument(
                    "data buffer is required for this direction",
                ))?;
                map.copy_to(buffer) as u32
            }
            (Some(map), _) => map.transferred_length(),
            (None, _) => 0,
        };

        Ok(CdbResponse {
            response: Response::from_raw(&raw),
            transferred_length,
        })
    }
}

#[cfg(feature = "api-18")]
impl Drop for Device {
    fn drop(&mut self) {
        if !self.closed && !self.raw.is_null() {
            // SAFETY: the handle is live and not yet closed.
            unsafe {
                sys::OH_ScsiPeripheral_Close(&mut self.raw);
            }
        }
    }
}

/// SCSI device memory mapping created by [`DeviceMemMap::create`].
#[cfg(feature = "api-18")]
pub struct DeviceMemMap {
    raw: *mut sys::ScsiPeripheral_DeviceMemMap,
}

#[cfg(feature = "api-18")]
impl DeviceMemMap {
    /// Creates a memory map of `size` bytes bound to `device`.
    pub fn create(device: &Device, size: usize) -> Result<Self> {
        if size == 0 {
            return Err(ScsiPeripheralError::InvalidArgument(
                "memory map size must be non-zero",
            ));
        }
        let mut raw = std::ptr::null_mut();
        // SAFETY: `raw` is a valid out-pointer for the memory map handle.
        let code = unsafe { sys::OH_ScsiPeripheral_CreateDeviceMemMap(device.raw, size, &mut raw) };
        if code != sys::ScsiPeripheral_DdkErrCode_SCSIPERIPHERAL_DDK_SUCCESS as i32 {
            return Err(ScsiPeripheralError::Native(code));
        }
        Ok(Self { raw })
    }

    /// Returns the total buffer size in bytes.
    pub fn size(&self) -> usize {
        // SAFETY: `self.raw` is a live memory map.
        unsafe { (*self.raw).size }
    }

    /// Returns the currently used buffer length in bytes.
    pub fn buffer_length(&self) -> u32 {
        // SAFETY: `self.raw` is a live memory map.
        unsafe { (*self.raw).bufferLength }
    }

    /// Returns the number of bytes transferred by the last command.
    pub fn transferred_length(&self) -> u32 {
        // SAFETY: `self.raw` is a live memory map.
        unsafe { (*self.raw).transferredLength }
    }

    /// Copies the transferred bytes out of the mapping.
    pub fn read_bytes(&self) -> Vec<u8> {
        let len = self.transferred_length().min(self.size() as u32) as usize;
        if len == 0 {
            return Vec::new();
        }
        // SAFETY: the map owns at least `len` accessible bytes at `address`.
        unsafe { std::slice::from_raw_parts((*self.raw).address, len).to_vec() }
    }

    /// Copies `data` into the mapping and marks it as the used buffer.
    pub fn write_bytes(&mut self, data: &[u8]) -> Result<()> {
        if data.len() > self.size() {
            return Err(ScsiPeripheralError::InvalidArgument(
                "data exceeds memory map size",
            ));
        }
        // SAFETY: `data` fits in the mapping, which owns `size` writable bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), (*self.raw).address, data.len());
            (*self.raw).bufferLength = data.len() as u32;
        }
        Ok(())
    }

    fn copy_to(&self, buffer: &mut [u8]) -> usize {
        let len = self
            .transferred_length()
            .min(self.size() as u32)
            .min(buffer.len() as u32) as usize;
        if len > 0 {
            // SAFETY: both regions are valid for `len` bytes.
            unsafe {
                std::ptr::copy_nonoverlapping((*self.raw).address, buffer.as_mut_ptr(), len);
            }
        }
        len
    }
}

#[cfg(feature = "api-18")]
impl Drop for DeviceMemMap {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: the memory map was created by the DDK and is not freed yet.
            unsafe {
                sys::OH_ScsiPeripheral_DestroyDeviceMemMap(self.raw);
            }
        }
    }
}

/// Result of [`Device::inquiry`].
#[cfg(feature = "api-18")]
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

/// Result of [`Device::read_capacity_10`].
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapacityInfo {
    /// Address of the last logical block.
    pub lb_address: u32,
    /// Size of a single logical block, in bytes.
    pub lb_length: u32,
}

/// Result of [`Device::send_request_by_cdb`].
#[cfg(feature = "api-18")]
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
    fn error_code_and_display() {
        let native = ScsiPeripheralError::Native(201);
        assert_eq!(native.code(), Some(201));
        assert!(native.to_string().contains("201"));

        let invalid = ScsiPeripheralError::InvalidArgument("CDB length");
        assert_eq!(invalid.code(), None);
        assert!(invalid.to_string().contains("CDB length"));
    }
}
