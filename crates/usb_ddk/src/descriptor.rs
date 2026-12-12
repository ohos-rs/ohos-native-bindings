use std::ptr::NonNull;

use crate::{sys, UsbDdk};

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

/// Configuration tree owned by the DDK and kept alive by this guard.
pub struct ConfigDescriptor<'a> {
    pub(crate) raw: NonNull<sys::UsbDdkConfigDescriptor>,
    pub(crate) _ddk: &'a UsbDdk,
}

impl ConfigDescriptor<'_> {
    /// Returns the standard configuration descriptor fields.
    pub fn info(&self) -> ConfigInfo {
        // SAFETY: `self.raw` is a live descriptor owned by this value.
        let desc = unsafe { self.raw.as_ref().configDescriptor };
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
        self.raw.as_ptr()
    }
}

impl Drop for ConfigDescriptor<'_> {
    fn drop(&mut self) {
        // SAFETY: this guard uniquely owns the descriptor until drop.
        unsafe { sys::OH_Usb_FreeConfigDescriptor(self.raw.as_ptr()) };
    }
}
