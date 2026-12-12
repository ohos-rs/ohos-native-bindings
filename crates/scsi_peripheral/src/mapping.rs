use std::ptr::NonNull;

use crate::{sys, Device, Result, ScsiPeripheralError};

/// Scoped to one synchronous command. The DDK truncates the same backing
/// file on every allocation, so these mappings must never overlap.
pub(super) struct Mapping<'a> {
    pub(super) raw: NonNull<sys::ScsiPeripheral_DeviceMemMap>,
    address: NonNull<u8>,
    len: usize,
    _device: std::marker::PhantomData<&'a mut sys::ScsiPeripheral_Device>,
}

impl<'a> Mapping<'a> {
    pub(super) fn create(device: &'a mut Device<'_>, len: usize) -> Result<Self> {
        let length = u32::try_from(len)
            .map_err(|_| ScsiPeripheralError::InvalidArgument("transfer length exceeds u32"))?;
        if len == 0 || len > isize::MAX as usize {
            return Err(ScsiPeripheralError::InvalidArgument("invalid mapping size"));
        }
        let mut raw = std::ptr::null_mut();
        // SAFETY: the exclusive device borrow prevents any competing mapping.
        ScsiPeripheralError::check(unsafe {
            sys::OH_ScsiPeripheral_CreateDeviceMemMap(device.raw.as_ptr(), len, &mut raw)
        })?;
        let raw = NonNull::new(raw).ok_or(ScsiPeripheralError::InvalidOutput("null mapping"))?;
        // SAFETY: the successful call returned a live mapping descriptor.
        let desc = unsafe { &mut *raw.as_ptr() };
        let Some(address) =
            NonNull::new(desc.address).filter(|_| desc.size == len && desc.offset == 0)
        else {
            // SAFETY: this descriptor has not yet been handed to a guard.
            unsafe { sys::OH_ScsiPeripheral_DestroyDeviceMemMap(raw.as_ptr()) };
            return Err(ScsiPeripheralError::InvalidOutput(
                "invalid mapping address, offset or size",
            ));
        };
        desc.bufferLength = length;
        Ok(Self {
            raw,
            address,
            len,
            _device: std::marker::PhantomData,
        })
    }

    pub(super) fn transferred(&self) -> Result<u32> {
        // SAFETY: the synchronous operation is over and the mapping is live.
        let desc = unsafe { self.raw.as_ref() };
        if desc.transferredLength as usize > self.len || desc.offset != 0 {
            return Err(ScsiPeripheralError::InvalidOutput("invalid transfer range"));
        }
        Ok(desc.transferredLength)
    }

    pub(super) fn write(&mut self, data: &[u8]) {
        assert_eq!(data.len(), self.len);
        // SAFETY: the new mapping is private and spans the entire input.
        unsafe {
            self.address
                .as_ptr()
                .copy_from_nonoverlapping(data.as_ptr(), self.len)
        };
    }

    pub(super) fn bytes(&self) -> Result<&[u8]> {
        let len = self.transferred()? as usize;
        // SAFETY: only the reported, validated prefix is read before unmapping.
        Ok(unsafe { std::slice::from_raw_parts(self.address.as_ptr(), len) })
    }

    pub(super) fn copy_to(&self, dst: &mut [u8]) -> Result<u32> {
        let data = self.bytes()?;
        dst[..data.len()].copy_from_slice(data);
        Ok(data.len() as u32)
    }
}

impl Drop for Mapping<'_> {
    fn drop(&mut self) {
        // SAFETY: this is the only owner and no outstanding slice can outlive it.
        unsafe { sys::OH_ScsiPeripheral_DestroyDeviceMemMap(self.raw.as_ptr()) };
    }
}
