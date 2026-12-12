use std::ffi::c_char;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{
    mapping::Mapping, sys, CapacityInfo, CdbResponse, InquiryInfo, Response, Result,
    ScsiPeripheralError,
};

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Exclusive owner of the process-wide SCSI DDK, confined to its creating thread.
#[derive(Debug)]
pub struct ScsiPeripheral {
    active: bool,
    _thread: PhantomData<*mut ()>,
}

impl ScsiPeripheral {
    pub fn init() -> Result<Self> {
        if ACTIVE.swap(true, Ordering::AcqRel) {
            return Err(ScsiPeripheralError::AlreadyInitialized);
        }
        // SAFETY: initialization and release are exclusive.
        if let Err(error) = ScsiPeripheralError::check(unsafe { sys::OH_ScsiPeripheral_Init() }) {
            ACTIVE.store(false, Ordering::Release);
            return Err(error);
        }
        Ok(Self {
            active: true,
            _thread: PhantomData,
        })
    }

    /// Open one device at a time. Reopening a device can truncate its mapping.
    ///
    /// ```compile_fail,E0505
    /// use ohos_scsi_peripheral_binding::ScsiPeripheral;
    /// let mut ddk = ScsiPeripheral::init().unwrap();
    /// let device = ddk.open(1, 0).unwrap();
    /// ddk.release().unwrap();
    /// device.close().unwrap();
    /// ```
    pub fn open(&mut self, device_id: u64, interface_index: u8) -> Result<Device<'_>> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: the session is initialized and the out-pointer is writable.
        let code = unsafe { sys::OH_ScsiPeripheral_Open(device_id, interface_index, &mut raw) };
        if let Err(error) = ScsiPeripheralError::check(code) {
            // The DDK can allocate a device before its service reports failure.
            if !raw.is_null() {
                // SAFETY: close consumes the partial allocation even on service error.
                unsafe { sys::OH_ScsiPeripheral_Close(&mut raw) };
            }
            return Err(error);
        }
        let raw = NonNull::new(raw).ok_or(ScsiPeripheralError::InvalidOutput("null device"))?;
        Ok(Device {
            raw,
            closed: false,
            _session: self,
        })
    }

    /// Releases the DDK, reporting native errors. Drop also releases it.
    pub fn release(mut self) -> Result<()> {
        self.release_once()
    }

    fn release_once(&mut self) -> Result<()> {
        self.active = false;
        // SAFETY: the mutable borrow precludes live devices.
        let result = ScsiPeripheralError::check(unsafe { sys::OH_ScsiPeripheral_Release() });
        ACTIVE.store(false, Ordering::Release);
        result
    }
}

impl Drop for ScsiPeripheral {
    fn drop(&mut self) {
        if self.active {
            let _ = self.release_once();
        }
    }
}

/// Direction and storage for a CDB. Data-bearing variants require a nonempty buffer.
#[derive(Debug)]
pub enum Transfer<'a> {
    None,
    ToDevice(&'a [u8]),
    FromDevice(&'a mut [u8]),
    Bidirectional(&'a mut [u8]),
}

/// Parameters of the `Read (10)` command.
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

/// Owns a device until closed or dropped. Commands borrow it exclusively.
pub struct Device<'a> {
    pub(super) raw: NonNull<sys::ScsiPeripheral_Device>,
    closed: bool,
    _session: &'a mut ScsiPeripheral,
}

impl Device<'_> {
    /// Close the device and report any native error.
    pub fn close(mut self) -> Result<()> {
        self.close_once()
    }

    fn close_once(&mut self) -> Result<()> {
        self.closed = true;
        let mut raw = self.raw.as_ptr();
        // SAFETY: the DDK consumes this handle even if closing its file fails.
        ScsiPeripheralError::check(unsafe { sys::OH_ScsiPeripheral_Close(&mut raw) })
    }

    /// Runs the `Inquiry` command.
    pub fn inquiry(
        &mut self,
        page_code: u8,
        allocation_length: u16,
        control: u8,
        byte1: u8,
        timeout: u32,
    ) -> Result<InquiryInfo> {
        let device = self.raw.as_ptr();
        let map = Mapping::create(self, usize::from(allocation_length))?;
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
            data: map.raw.as_ptr(),
        };
        // SAFETY: the response contains only integers and byte arrays.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request, inquiry info, and response out-pointers are live
        // and `info.data` points to the memory map created above.
        let code =
            unsafe { sys::OH_ScsiPeripheral_Inquiry(device, &mut request, &mut info, &mut raw) };
        ScsiPeripheralError::check(code)?;
        let response = Response::from_raw(&raw, None)?;
        let byte = |c: c_char| c.to_ne_bytes()[0];
        let identification = |bytes: &[u8]| {
            let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
            String::from_utf8_lossy(&bytes[..len]).trim_end().to_owned()
        };
        Ok(InquiryInfo {
            device_type: info.deviceType,
            vendor: identification(&info.idVendor.map(byte)),
            product: identification(&info.idProduct.map(byte)),
            revision: identification(&info.revProduct.map(byte)),
            data: map.bytes()?.to_vec(),
            response,
        })
    }

    /// Runs the `Read Capacity (10)` command.
    pub fn read_capacity_10(
        &mut self,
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
        // SAFETY: the response contains only integers and byte arrays.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request, capacity, and response out-pointers are live.
        let code = unsafe {
            sys::OH_ScsiPeripheral_ReadCapacity10(
                self.raw.as_ptr(),
                &mut request,
                &mut capacity,
                &mut raw,
            )
        };
        ScsiPeripheralError::check(code)?;
        Response::from_raw(&raw, None)?;
        Ok(CapacityInfo {
            lb_address: capacity.lbAddress,
            lb_length: capacity.lbLength,
        })
    }

    /// Runs the `Read (10)` command, filling `buffer` with device data.
    ///
    /// Returns the number of bytes transferred into `buffer`.
    pub fn read_10(&mut self, request: Read10Request, buffer: &mut [u8]) -> Result<u32> {
        let device = self.raw.as_ptr();
        let map = Mapping::create(self, buffer.len())?;
        let mut request = sys::ScsiPeripheral_IORequest {
            lbAddress: request.lb_address,
            transferLength: request.transfer_length,
            control: request.control,
            byte1: request.byte1,
            byte6: request.byte6,
            data: map.raw.as_ptr(),
            timeout: request.timeout,
        };
        // SAFETY: the response contains only integers and byte arrays.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request and response out-pointers are live and
        // `request.data` points to the memory map created above.
        let code = unsafe { sys::OH_ScsiPeripheral_Read10(device, &mut request, &mut raw) };
        ScsiPeripheralError::check(code)?;
        Response::from_raw(&raw, None)?;
        map.copy_to(buffer)
    }

    /// Runs the `Request Sense` command.
    pub fn request_sense(
        &mut self,
        allocation_length: u8,
        control: u8,
        byte1: u8,
        timeout: u32,
    ) -> Result<Response> {
        if allocation_length == 0
            || u32::from(allocation_length) > sys::SCSIPERIPHERAL_MAX_SENSE_DATA_LEN
        {
            return Err(ScsiPeripheralError::InvalidArgument(
                "invalid sense allocation length",
            ));
        }
        let mut request = sys::ScsiPeripheral_RequestSenseRequest {
            allocationLength: allocation_length,
            control,
            byte1,
            timeout,
        };
        // SAFETY: the response contains only integers and byte arrays.
        let mut raw: sys::ScsiPeripheral_Response = unsafe { std::mem::zeroed() };
        // SAFETY: the request and response out-pointers are live.
        let code = unsafe {
            sys::OH_ScsiPeripheral_RequestSense(self.raw.as_ptr(), &mut request, &mut raw)
        };
        ScsiPeripheralError::check(code)?;
        Response::from_raw(&raw, Some(allocation_length))
    }

    /// Sends a command descriptor block. The caller chooses the command and
    /// direction. Some device commands can permanently change device data.
    pub fn send_request_by_cdb(
        &mut self,
        cdb: &[u8],
        transfer: Transfer<'_>,
        timeout: u32,
    ) -> Result<CdbResponse> {
        let mut block = [0; sys::SCSIPERIPHERAL_MAX_CMD_DESC_BLOCK_LEN as usize];
        if cdb.is_empty() || cdb.len() > block.len() {
            return Err(ScsiPeripheralError::InvalidArgument(
                "CDB length must be between 1 and 16 bytes",
            ));
        }
        block[..cdb.len()].copy_from_slice(cdb);
        // Native validation requires a nonempty mapping even for SG_DXFER_NONE.
        let (direction, len) = match &transfer {
            Transfer::None => (-1, 1),
            Transfer::ToDevice(data) => (-2, data.len()),
            Transfer::FromDevice(data) => (-3, data.len()),
            Transfer::Bidirectional(data) => (-4, data.len()),
        };
        let device = self.raw.as_ptr();
        let mut map = Mapping::create(self, len)?;
        match &transfer {
            Transfer::ToDevice(data) => map.write(data),
            Transfer::Bidirectional(data) => map.write(data),
            Transfer::None | Transfer::FromDevice(_) => {}
        }
        let mut request = sys::ScsiPeripheral_Request {
            commandDescriptorBlock: block,
            cdbLength: cdb.len() as u8,
            dataTransferDirection: direction,
            data: map.raw.as_ptr(),
            timeout,
        };
        // SAFETY: the response contains only integers and byte arrays.
        let mut raw = unsafe { std::mem::zeroed() };
        // SAFETY: the request, response, device and exclusive mapping are live.
        ScsiPeripheralError::check(unsafe {
            sys::OH_ScsiPeripheral_SendRequestByCdb(device, &mut request, &mut raw)
        })?;
        let response = Response::from_raw(&raw, None)?;
        let transferred_length = match transfer {
            Transfer::None => 0,
            Transfer::ToDevice(_) => map.transferred()?,
            Transfer::FromDevice(data) | Transfer::Bidirectional(data) => map.copy_to(data)?,
        };
        Ok(CdbResponse {
            response,
            transferred_length,
        })
    }
}

impl Drop for Device<'_> {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.close_once();
        }
    }
}
