use crate::{sys, Result, UsbDdk, UsbDdkError};

/// Setup packet for a USB control transfer (`UsbControlRequestSetup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ControlRequest {
    /// Request type, including direction, type, and recipient.
    pub request_type: u8,
    /// Specific request.
    pub request: u8,
    /// `wValue`, whose meaning depends on the request.
    pub value: u16,
    /// `wIndex`, usually an index or offset.
    pub index: u16,
    /// `wLength`, the number of bytes to transfer.
    pub length: u16,
}

impl UsbDdk {
    /// Performs a synchronous control transfer of at most 1024 bytes (API 26.0.0).
    /// Only the first `setup.length` bytes of `data` participate.
    /// A result of 201 or 401 within the requested range is ambiguous. Inspect
    /// the device state before retrying a potentially non-idempotent write.
    pub fn control_transfer(
        &self,
        device_id: u64,
        setup: &ControlRequest,
        data: &mut [u8],
        timeout: u32,
    ) -> Result<usize> {
        let len = usize::from(setup.length);
        if len > 1024 || len > data.len() {
            return Err(UsbDdkError::InvalidArgument(
                "wLength exceeds 1024 or the supplied buffer",
            ));
        }
        let setup = sys::UsbControlRequestSetup {
            bmRequestType: setup.request_type,
            bRequest: setup.request,
            wValue: setup.value,
            wIndex: setup.index,
            wLength: setup.length,
        };
        // The DDK rejects null even for a setup-only transfer.
        let mut dummy = 0u8;
        let ptr = if len == 0 {
            &mut dummy
        } else {
            data.as_mut_ptr()
        };
        // SAFETY: the setup and non-null buffer cover the entire synchronous call.
        let n = unsafe { sys::OH_Usb_ControlTransfer(device_id, &setup, ptr, timeout) };
        if n < 0 || n > i32::from(setup.wLength) {
            return Err(UsbDdkError::Native(n));
        }
        if matches!(
            n,
            sys::UsbDdkErrCode_USB_DDK_NO_PERM | sys::UsbDdkErrCode_USB_DDK_INVALID_PARAMETER
        ) {
            return Err(UsbDdkError::AmbiguousTransfer(n));
        }
        Ok(n as usize)
    }
}
