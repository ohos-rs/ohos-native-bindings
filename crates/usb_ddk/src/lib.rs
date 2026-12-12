#![cfg_attr(feature = "api-26.0.0", doc = include_str!("../README.md"))]
#![cfg_attr(
    not(feature = "api-26.0.0"),
    doc = "USB DDK bindings for OpenHarmony. Enumeration requires API 18 and control transfers require 26.0.0."
)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

pub use ohos_usb_ddk_sys as sys;

#[cfg(feature = "api-26.0.0")]
mod control;
mod descriptor;
mod error;
#[cfg(feature = "api-26.0.0")]
pub use control::ControlRequest;
pub use descriptor::{ConfigDescriptor, ConfigInfo};
pub use error::{Result, UsbDdkError};

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Exclusive, thread-confined owner of the process-wide USB DDK. Dropping the
/// owner releases the DDK after its descriptors and interfaces have gone away.
#[derive(Debug)]
pub struct UsbDdk {
    _thread: PhantomData<*mut ()>,
}

impl UsbDdk {
    /// Initializes the DDK. A second live session is rejected.
    pub fn init() -> Result<Self> {
        if ACTIVE.swap(true, Ordering::AcqRel) {
            return Err(UsbDdkError::AlreadyInitialized);
        }
        // SAFETY: only the exclusive session may initialize or release the global DDK.
        if let Err(error) = UsbDdkError::check(unsafe { sys::OH_Usb_Init() }) {
            ACTIVE.store(false, Ordering::Release);
            return Err(error);
        }
        Ok(Self {
            _thread: PhantomData,
        })
    }

    /// Enumerates devices matching the driver's vendor filters, returning the count written.
    ///
    /// # Safety
    /// The caller must guarantee that the number of matching devices cannot
    /// exceed `buffer.len()` during this call, including hotplug. The DDK treats
    /// `num` as output only. The SDK's recommended 128 entries are not a bound.
    /// Prefer a device ID supplied by the driver framework when no bound is known.
    ///
    /// ```compile_fail,E0133
    /// use ohos_usb_ddk_binding::UsbDdk;
    /// let ddk = UsbDdk::init().unwrap();
    /// ddk.get_devices(&mut [0; 1]).unwrap();
    /// ```
    #[cfg(feature = "api-18")]
    pub unsafe fn get_devices(&self, buffer: &mut [u64]) -> Result<usize> {
        if buffer.is_empty() {
            return Err(UsbDdkError::InvalidArgument(
                "device ID buffer must be non-empty",
            ));
        }
        let mut array = sys::Usb_DeviceArray {
            deviceIds: buffer.as_mut_ptr(),
            num: u32::try_from(buffer.len())
                .map_err(|_| UsbDdkError::InvalidArgument("device count exceeds u32"))?,
        };
        // SAFETY: the caller guarantees storage for every returned ID.
        UsbDdkError::check(unsafe { sys::OH_Usb_GetDevices(&mut array) })?;
        if array.num as usize > buffer.len() {
            return Err(UsbDdkError::InvalidOutput("invalid device count"));
        }
        Ok(array.num as usize)
    }

    /// Gets a configuration by its bConfigurationValue.
    pub fn config_descriptor(
        &self,
        device_id: u64,
        config_index: u8,
    ) -> Result<ConfigDescriptor<'_>> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: the out-pointer is writable and the DDK is initialized.
        UsbDdkError::check(unsafe {
            sys::OH_Usb_GetConfigDescriptor(device_id, config_index, &mut raw)
        })?;
        Ok(ConfigDescriptor {
            raw: NonNull::new(raw)
                .ok_or(UsbDdkError::InvalidOutput("null configuration descriptor"))?,
            _ddk: self,
        })
    }

    /// Claims an interface until the returned guard is released.
    ///
    /// ```compile_fail,E0505
    /// use ohos_usb_ddk_binding::UsbDdk;
    /// let ddk = UsbDdk::init().unwrap();
    /// let interface = ddk.claim_interface(1, 0).unwrap();
    /// drop(ddk);
    /// interface.release().unwrap();
    /// ```
    pub fn claim_interface(
        &self,
        device_id: u64,
        interface_index: u8,
    ) -> Result<InterfaceHandle<'_>> {
        let mut handle = 0;
        // SAFETY: the out-pointer is writable and the DDK is initialized.
        UsbDdkError::check(unsafe {
            sys::OH_Usb_ClaimInterface(device_id, interface_index, &mut handle)
        })?;
        Ok(InterfaceHandle {
            handle,
            _ddk: self,
            released: false,
        })
    }
}

impl Drop for UsbDdk {
    fn drop(&mut self) {
        // SAFETY: this session is the exclusive owner, and no child can still be used.
        unsafe { sys::OH_Usb_Release() };
        ACTIVE.store(false, Ordering::Release);
    }
}

/// A claimed interface. Drop releases it, or call [`Self::release`] to check the result.
pub struct InterfaceHandle<'a> {
    handle: u64,
    _ddk: &'a UsbDdk,
    released: bool,
}

impl InterfaceHandle<'_> {
    pub const fn value(&self) -> u64 {
        self.handle
    }

    pub fn release(mut self) -> Result<()> {
        self.release_once()
    }

    fn release_once(&mut self) -> Result<()> {
        self.released = true;
        // SAFETY: the live parent session owns this unreleased claim.
        UsbDdkError::check(unsafe { sys::OH_Usb_ReleaseInterface(self.handle) })
    }
}

impl Drop for InterfaceHandle<'_> {
    fn drop(&mut self) {
        if !self.released {
            let _ = self.release_once();
        }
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
