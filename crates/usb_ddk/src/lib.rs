//! Safe Rust bindings for OpenHarmony **USB DDK** (`libusb_ndk.z.so`).
//!
//! Wraps DDK lifecycle (`init` / `release`), device enumeration
//! (`get_devices`, `api-18`), configuration descriptors (`ConfigDescriptor`),
//! interface claiming (`InterfaceHandle`), and USB control transfers
//! (`control_transfer`, `api-26`). The DDK requires the
//! `ohos.permission.ACCESS_DDK_USB` permission.
//!
//! Raw FFI declarations remain accessible via [`sys`].

pub use ohos_usb_ddk_sys as sys;

mod error;

pub use error::{Result, UsbDdkError};

/// Initializes the USB DDK.
pub fn init() -> Result<()> {
    // SAFETY: `OH_Usb_Init` takes no arguments.
    let code = unsafe { sys::OH_Usb_Init() };
    if code != sys::UsbDdkErrCode_USB_DDK_SUCCESS {
        return Err(UsbDdkError::Native(code));
    }
    Ok(())
}

/// Releases the USB DDK.
pub fn release() {
    // SAFETY: `OH_Usb_Release` takes no arguments.
    unsafe { sys::OH_Usb_Release() };
}

/// Enumerates connected USB device IDs into `buffer`.
///
/// Returns the number of IDs written. A buffer of up to 128 entries is
/// recommended by the native API.
#[cfg(feature = "api-18")]
pub fn get_devices(buffer: &mut [u64]) -> Result<usize> {
    if buffer.is_empty() {
        return Err(UsbDdkError::InvalidArgument(
            "device id buffer must be non-empty",
        ));
    }
    let mut array = sys::Usb_DeviceArray {
        deviceIds: buffer.as_mut_ptr(),
        num: buffer.len() as u32,
    };
    // SAFETY: `array` describes the writable `buffer`.
    let code = unsafe { sys::OH_Usb_GetDevices(&mut array) };
    if code != sys::UsbDdkErrCode_USB_DDK_SUCCESS {
        return Err(UsbDdkError::Native(code));
    }
    Ok((array.num as usize).min(buffer.len()))
}

/// Standard configuration descriptor summary (`UsbConfigDescriptor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConfigInfo {
    /// Descriptor size, in bytes.
    pub length: u8,
    /// Descriptor type.
    pub descriptor_type: u8,
    /// Total length of the full descriptor tree, in bytes.
    pub total_length: u16,
    /// Number of interfaces supported by the configuration.
    pub num_interfaces: u8,
    /// Value used to select the configuration.
    pub configuration_value: u8,
    /// Index of the configuration string descriptor.
    pub configuration_index: u8,
    /// Configuration attributes.
    pub attributes: u8,
    /// Maximum bus power, in 2 mA units.
    pub max_power: u8,
}

/// Owned configuration descriptor (`UsbDdkConfigDescriptor`).
///
/// Released automatically with `OH_Usb_FreeConfigDescriptor`.
pub struct ConfigDescriptor {
    raw: *mut sys::UsbDdkConfigDescriptor,
}

impl ConfigDescriptor {
    /// Obtains the configuration descriptor for `config_index` on `device_id`.
    pub fn get(device_id: u64, config_index: u8) -> Result<Self> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: `raw` is a valid out-pointer for the descriptor handle.
        let code = unsafe { sys::OH_Usb_GetConfigDescriptor(device_id, config_index, &mut raw) };
        if code != sys::UsbDdkErrCode_USB_DDK_SUCCESS {
            return Err(UsbDdkError::Native(code));
        }
        Ok(Self { raw })
    }

    /// Returns the standard configuration descriptor fields.
    pub fn info(&self) -> ConfigInfo {
        // SAFETY: `self.raw` is a live descriptor owned by this value.
        let desc = unsafe { (*self.raw).configDescriptor };
        ConfigInfo {
            length: desc.bLength,
            descriptor_type: desc.bDescriptorType,
            total_length: desc.wTotalLength,
            num_interfaces: desc.bNumInterfaces,
            configuration_value: desc.bConfigurationValue,
            configuration_index: desc.iConfiguration,
            attributes: desc.bmAttributes,
            max_power: desc.bMaxPower,
        }
    }

    /// Returns the raw descriptor pointer for use with [`sys`].
    pub const fn as_raw(&self) -> *const sys::UsbDdkConfigDescriptor {
        self.raw
    }
}

impl Drop for ConfigDescriptor {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: the descriptor was returned by the DDK and is not freed yet.
            unsafe {
                sys::OH_Usb_FreeConfigDescriptor(self.raw);
            }
        }
    }
}

/// Claimed USB interface handle (`OH_Usb_ClaimInterface`).
pub struct InterfaceHandle {
    handle: u64,
    released: bool,
}

impl InterfaceHandle {
    /// Claims the interface at `interface_index` on `device_id`.
    pub fn claim(device_id: u64, interface_index: u8) -> Result<Self> {
        let mut handle = 0;
        // SAFETY: `handle` is a valid out-pointer for the interface handle.
        let code = unsafe { sys::OH_Usb_ClaimInterface(device_id, interface_index, &mut handle) };
        if code != sys::UsbDdkErrCode_USB_DDK_SUCCESS {
            return Err(UsbDdkError::Native(code));
        }
        Ok(Self {
            handle,
            released: false,
        })
    }

    /// Returns the raw interface handle.
    pub const fn value(&self) -> u64 {
        self.handle
    }

    /// Releases the claimed interface.
    pub fn release(mut self) -> Result<()> {
        self.released = true;
        // SAFETY: the handle was returned by `OH_Usb_ClaimInterface`.
        let code = unsafe { sys::OH_Usb_ReleaseInterface(self.handle) };
        if code != sys::UsbDdkErrCode_USB_DDK_SUCCESS {
            return Err(UsbDdkError::Native(code));
        }
        Ok(())
    }
}

impl Drop for InterfaceHandle {
    fn drop(&mut self) {
        if !self.released {
            // SAFETY: the handle was claimed and is not released yet.
            unsafe {
                sys::OH_Usb_ReleaseInterface(self.handle);
            }
        }
    }
}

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

/// Performs a synchronous USB control transfer.
///
/// `data` must be at least `setup.length` bytes and is used as the input or
/// output buffer according to the direction bits in `request_type`. Returns the
/// number of bytes actually transferred.
#[cfg(feature = "api-26")]
pub fn control_transfer(
    device_id: u64,
    setup: &ControlRequest,
    data: &mut [u8],
    timeout: u32,
) -> Result<usize> {
    if data.len() < usize::from(setup.length) {
        return Err(UsbDdkError::InvalidArgument(
            "data buffer is smaller than wLength",
        ));
    }
    let setup = sys::UsbControlRequestSetup {
        bmRequestType: setup.request_type,
        bRequest: setup.request,
        wValue: setup.value,
        wIndex: setup.index,
        wLength: setup.length,
    };
    let data_ptr = if data.is_empty() {
        std::ptr::null_mut()
    } else {
        data.as_mut_ptr()
    };
    // SAFETY: `setup` is a valid setup packet and `data_ptr` covers `wLength`
    // bytes (or is null for a zero-length transfer).
    let transferred = unsafe { sys::OH_Usb_ControlTransfer(device_id, &setup, data_ptr, timeout) };
    if transferred < 0 {
        Err(UsbDdkError::Native(transferred))
    } else {
        Ok(transferred as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_and_display() {
        let native = UsbDdkError::Native(401);
        assert_eq!(native.code(), Some(401));
        assert!(native.to_string().contains("401"));

        let invalid = UsbDdkError::InvalidArgument("wLength");
        assert_eq!(invalid.code(), None);
        assert!(invalid.to_string().contains("wLength"));
    }
}
