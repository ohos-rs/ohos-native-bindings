use std::ffi::{c_char, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::NonNull;

use crate::{sys, Result, UsbManagerError};

/// Device-level information from `OH_UsbManager_UsbDevice`.
///
/// The device-level fields are copied before freeing the native tree.
/// Only the bus number and address are used by [`Self::connect`].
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

struct DeviceList {
    ptr: NonNull<sys::OH_UsbManager_UsbDevice>,
    count: u32,
}

impl Drop for DeviceList {
    fn drop(&mut self) {
        // SAFETY: the whole tree is released once, using the original count.
        unsafe { sys::OH_UsbManager_FreeUsbDeviceList(self.ptr.as_ptr(), self.count) }
    }
}

struct PermissionContext<F> {
    callback: F,
}

unsafe extern "C" fn on_permission<F>(
    code: sys::OH_UsbManager_ErrorCode,
    granted: bool,
    data: *mut c_void,
) where
    F: FnOnce(Result<bool>) + Send + 'static,
{
    if data.is_null() {
        return;
    }
    // SAFETY: a successfully initiated request transfers one context to its
    // single completion. The callback is allowed to run on another thread.
    let context = unsafe { Box::from_raw(data.cast::<PermissionContext<F>>()) };
    let outcome = UsbManagerError::check(code).map(|()| granted);
    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| (context.callback)(outcome))) {
        // Even the destructor of a panic payload can panic across the ABI.
        std::mem::forget(payload);
    }
}

impl UsbDeviceInfo {
    /// Enumerate devices, copying all device-level fields into owned snapshots.
    pub fn list() -> Result<Vec<Self>> {
        let mut ptr = std::ptr::null_mut();
        let mut count = 0;
        // SAFETY: both output parameters are writable locals.
        UsbManagerError::check(unsafe {
            sys::OH_UsbManager_GetUsbDeviceList(&mut ptr, &mut count)
        })?;
        let Some(ptr) = NonNull::new(ptr) else {
            return if count == 0 {
                Ok(Vec::new())
            } else {
                Err(UsbManagerError::InvalidOutput(
                    "null device list with nonzero count",
                ))
            };
        };
        let list = DeviceList { ptr, count };
        let len = count as usize;
        if len > isize::MAX as usize / size_of::<sys::OH_UsbManager_UsbDevice>() {
            return Err(UsbManagerError::InvalidOutput("invalid device count"));
        }
        // SAFETY: a successful list call returns count initialized records and
        // their C strings. This guard owns the array throughout the copy.
        let devices = unsafe { std::slice::from_raw_parts(list.ptr.as_ptr(), len) };
        Ok(devices
            .iter()
            .map(|raw| {
                let string = |ptr: *const c_char| {
                    if ptr.is_null() {
                        return String::new();
                    }
                    // SAFETY: only called with strings from the live native list.
                    unsafe { CStr::from_ptr(ptr) }
                        .to_string_lossy()
                        .into_owned()
                };
                Self {
                    bus_num: raw.busNum,
                    dev_address: raw.devAddress,
                    name: string(raw.name),
                    manufacturer_name: string(raw.manufacturerName),
                    product_name: string(raw.productName),
                    version: string(raw.version),
                    vendor_id: raw.vendorId,
                    product_id: raw.productId,
                    class: raw.clazz,
                    subclass: raw.subClass,
                    protocol: raw.protocol,
                    config_count: raw.configCount,
                }
            })
            .collect())
    }

    /// Check the application's current permission for this device.
    pub fn has_permission(&self) -> Result<bool> {
        let name = CString::new(self.name.as_str()).map_err(|_| UsbManagerError::InteriorNul)?;
        let mut result = false;
        // SAFETY: the device name and output slot are live throughout the call.
        UsbManagerError::check(unsafe {
            sys::OH_UsbManager_HasPermission(name.as_ptr(), &mut result)
        })?;
        Ok(result)
    }

    /// Starts a one-shot request. The return value describes initiation.
    /// The callback receives the permission decision or service error.
    pub fn request_permission<F>(&self, callback: F) -> Result<()>
    where
        F: FnOnce(Result<bool>) + Send + 'static,
    {
        let name = CString::new(self.name.as_str()).map_err(|_| UsbManagerError::InteriorNul)?;
        let context = Box::into_raw(Box::new(PermissionContext { callback }));
        // SAFETY: name lives through initiation. The context is passed back
        // unchanged to the matching completion for F.
        let code = unsafe {
            sys::OH_UsbManager_RequestPermission(
                name.as_ptr(),
                Some(on_permission::<F>),
                context.cast(),
            )
        };
        if let Err(error) = UsbManagerError::check(code) {
            // SAFETY: a rejected request has no completion.
            drop(unsafe { Box::from_raw(context) });
            return Err(error);
        }
        Ok(())
    }
}
