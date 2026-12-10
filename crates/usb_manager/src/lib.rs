//! Safe Rust bindings for the OpenHarmony **USB Manager** C API
//! (`libohusb_manager.so`).
//!
//! Wraps device enumeration (`usb_devices`), permission handling
//! (`has_permission` / `request_permission`), connection management
//! (`connect_device`, `UsbPipe`), and file-descriptor access. All items require
//! the `api-26` feature and the `ohos.permission.ACCESS_DDK_USB` permission.
//!
//! Raw FFI declarations remain accessible via [`sys`].

pub use ohos_usb_manager_sys as sys;

mod error;

pub use error::{Result, UsbManagerError};

#[cfg(feature = "api-26")]
use std::ffi::{c_char, c_void, CStr, CString};
#[cfg(feature = "api-26")]
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Device-level information from `OH_UsbManager_UsbDevice`.
///
/// Strings and the nested configuration/interface/endpoint tree are copied out
/// of the native list; only the fields required by [`connect_device`] are kept.
#[cfg(feature = "api-26")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDeviceInfo {
    /// Bus number of the device.
    pub bus_num: u8,
    /// Device address on the bus.
    pub dev_address: u8,
    /// Device name in the `<bus>-<address>` format.
    pub name: String,
    /// Manufacturer name.
    pub manufacturer_name: String,
    /// Product name.
    pub product_name: String,
    /// Device version.
    pub version: String,
    /// Vendor ID.
    pub vendor_id: u16,
    /// Product ID.
    pub product_id: u16,
    /// Device class.
    pub class: u8,
    /// Device subclass.
    pub subclass: u8,
    /// Device protocol.
    pub protocol: u8,
    /// Number of configurations reported by the service.
    pub config_count: u32,
}

/// Enumerates the connected USB devices.
#[cfg(feature = "api-26")]
pub fn usb_devices() -> Result<Vec<UsbDeviceInfo>> {
    struct DeviceList(*mut sys::OH_UsbManager_UsbDevice, u32);

    impl Drop for DeviceList {
        fn drop(&mut self) {
            // SAFETY: the list was returned by `OH_UsbManager_GetUsbDeviceList`.
            unsafe { sys::OH_UsbManager_FreeUsbDeviceList(self.0, self.1) };
        }
    }

    let mut pointers = std::ptr::null_mut();
    let mut count = 0;
    // SAFETY: both out-pointers are valid, writable locals.
    let code = unsafe { sys::OH_UsbManager_GetUsbDeviceList(&mut pointers, &mut count) };
    if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
        return Err(UsbManagerError::Native(code));
    }
    let list = DeviceList(pointers, count);
    if list.0.is_null() || list.1 == 0 {
        return Ok(Vec::new());
    }

    fn c_str(ptr: *const c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: the service fills these pointers with NUL-terminated strings.
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    // SAFETY: the service returned `list.1` initialized devices behind `list.0`,
    // and `list` keeps them alive for the duration of the iteration.
    let devices = unsafe { std::slice::from_raw_parts(list.0, list.1 as usize) };
    Ok(devices
        .iter()
        .map(|raw| UsbDeviceInfo {
            bus_num: raw.busNum,
            dev_address: raw.devAddress,
            name: c_str(raw.name),
            manufacturer_name: c_str(raw.manufacturerName),
            product_name: c_str(raw.productName),
            version: c_str(raw.version),
            vendor_id: raw.vendorId,
            product_id: raw.productId,
            class: raw.clazz,
            subclass: raw.subClass,
            protocol: raw.protocol,
            config_count: raw.configCount,
        })
        .collect())
}

/// An open USB device pipe (`OH_UsbManager_UsbPipe`).
#[cfg(feature = "api-26")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UsbPipe {
    bus_num: u8,
    dev_address: u8,
}

#[cfg(feature = "api-26")]
impl UsbPipe {
    /// Bus number of the connected device.
    pub const fn bus_num(&self) -> u8 {
        self.bus_num
    }

    /// Device address of the connected device.
    pub const fn dev_address(&self) -> u8 {
        self.dev_address
    }

    /// Obtains the file descriptor of this pipe for low-level ioctl transfers.
    pub fn file_descriptor(&self) -> Result<i32> {
        let pipe = sys::OH_UsbManager_UsbPipe {
            busNum: self.bus_num,
            devAddress: self.dev_address,
        };
        let mut fd = -1;
        // SAFETY: `pipe` is a valid value and `fd` is a writable out-pointer.
        let code = unsafe { sys::OH_UsbManager_GetFileDescriptor(&pipe, &mut fd) };
        if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
            return Err(UsbManagerError::Native(code));
        }
        Ok(fd)
    }

    /// Closes the pipe and releases the underlying native resources.
    pub fn close(self) -> Result<()> {
        let pipe = sys::OH_UsbManager_UsbPipe {
            busNum: self.bus_num,
            devAddress: self.dev_address,
        };
        // SAFETY: `pipe` was returned by `OH_UsbManager_ConnectDevice`.
        let code = unsafe { sys::OH_UsbManager_ClosePipe(&pipe) };
        if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
            return Err(UsbManagerError::Native(code));
        }
        Ok(())
    }
}

/// Connects to `device` and opens a pipe for communication.
#[cfg(feature = "api-26")]
pub fn connect_device(device: &UsbDeviceInfo) -> Result<UsbPipe> {
    let device = sys::OH_UsbManager_UsbDevice {
        busNum: device.bus_num,
        devAddress: device.dev_address,
        name: std::ptr::null(),
        manufacturerName: std::ptr::null(),
        productName: std::ptr::null(),
        version: std::ptr::null(),
        vendorId: 0,
        productId: 0,
        clazz: 0,
        subClass: 0,
        protocol: 0,
        configs: std::ptr::null_mut(),
        configCount: 0,
    };
    let mut pipe = sys::OH_UsbManager_UsbPipe {
        busNum: 0,
        devAddress: 0,
    };
    // SAFETY: `device` is a valid value and `pipe` is a writable out-pointer.
    let code = unsafe { sys::OH_UsbManager_ConnectDevice(&device, &mut pipe) };
    if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
        return Err(UsbManagerError::Native(code));
    }
    Ok(UsbPipe {
        bus_num: pipe.busNum,
        dev_address: pipe.devAddress,
    })
}

/// Checks whether the application may access the named device.
#[cfg(feature = "api-26")]
pub fn has_permission(device_name: &str) -> Result<bool> {
    let name = CString::new(device_name).map_err(|_| UsbManagerError::InteriorNul)?;
    let mut result = false;
    // SAFETY: `name` is a NUL-terminated string and `result` is writable.
    let code = unsafe { sys::OH_UsbManager_HasPermission(name.as_ptr(), &mut result) };
    if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
        return Err(UsbManagerError::Native(code));
    }
    Ok(result)
}

/// Asynchronously requests access permission for the named device.
///
/// The system may show a permission dialog. `callback` is invoked once with
/// `Ok(result)` on success or with the native error code.
#[cfg(feature = "api-26")]
pub fn request_permission<F>(device_name: &str, callback: F) -> Result<()>
where
    F: FnOnce(Result<bool>) + Send + 'static,
{
    struct CallbackContext<F> {
        callback: Option<F>,
    }

    unsafe extern "C" fn trampoline<F>(
        code: sys::OH_UsbManager_ErrorCode,
        result: bool,
        context: *mut c_void,
    ) where
        F: FnOnce(Result<bool>) + Send + 'static,
    {
        if context.is_null() {
            return;
        }
        // SAFETY: `context` was allocated by `request_permission` for this
        // monomorphization and is reclaimed exactly once here.
        let mut context = unsafe { Box::from_raw(context as *mut CallbackContext<F>) };
        if let Some(callback) = context.callback.take() {
            let outcome = if code == sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
                Ok(result)
            } else {
                Err(UsbManagerError::Native(code))
            };
            let _ = catch_unwind(AssertUnwindSafe(|| callback(outcome)));
        }
    }

    let name = CString::new(device_name).map_err(|_| UsbManagerError::InteriorNul)?;
    let context = Box::into_raw(Box::new(CallbackContext {
        callback: Some(callback),
    }));
    // SAFETY: `name` is NUL-terminated, `trampoline` matches the callback type,
    // and `context` is a heap pointer owned by the callback.
    let code = unsafe {
        sys::OH_UsbManager_RequestPermission(name.as_ptr(), Some(trampoline::<F>), context.cast())
    };
    if code != sys::OH_UsbManager_ErrorCode_OH_USBMANAGER_SUCCESS {
        // SAFETY: the native call did not take ownership of `context`.
        drop(unsafe { Box::from_raw(context) });
        return Err(UsbManagerError::Native(code));
    }
    Ok(())
}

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
