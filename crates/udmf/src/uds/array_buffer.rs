//! Typed binary records (API 13).

use std::ptr::NonNull;

use ohos_udmf_sys::{
    OH_UdsArrayBuffer, OH_UdsArrayBuffer_Create, OH_UdsArrayBuffer_Destroy,
    OH_UdsArrayBuffer_GetData, OH_UdsArrayBuffer_SetData,
};

use crate::UdmfError;

/// Owns a native UDS array buffer independent of its source record.
pub struct UdsArrayBuffer {
    pub(crate) raw: NonNull<OH_UdsArrayBuffer>,
}

impl UdsArrayBuffer {
    pub(crate) fn new() -> Result<Self, UdmfError> {
        // SAFETY: the returned handle belongs to this instance until Drop.
        NonNull::new(unsafe { OH_UdsArrayBuffer_Create() })
            .map(|raw| Self { raw })
            .ok_or_else(|| UdmfError::UdsInitError("OH_UdsArrayBuffer_Create returned null".into()))
    }

    /// Copies a nonempty slice into native storage. The SDK checks its size limit.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, UdmfError> {
        if bytes.is_empty() {
            return Err(UdmfError::EmptyEntry);
        }
        let len = u32::try_from(bytes.len()).map_err(|e| UdmfError::CommonError(e.to_string()))?;
        let buffer = Self::new()?;
        // SAFETY: SetData copies the slice into a native vector. Despite the
        // mutable C signature it neither writes to nor keeps the input pointer.
        UdmfError::check_status(unsafe {
            OH_UdsArrayBuffer_SetData(buffer.raw.as_ptr(), bytes.as_ptr().cast_mut(), len)
        })?;
        Ok(buffer)
    }

    /// Borrows the buffer's bytes without copying or transferring ownership.
    pub fn as_bytes(&self) -> Result<&[u8], UdmfError> {
        let mut data = std::ptr::null_mut();
        let mut len = 0;
        // SAFETY: both outputs are writable and the native handle is live.
        UdmfError::check_status(unsafe {
            OH_UdsArrayBuffer_GetData(self.raw.as_ptr(), &mut data, &mut len)
        })?;
        if len == 0 {
            return Ok(&[]);
        }
        if data.is_null() || len as usize > isize::MAX as usize {
            return Err(UdmfError::CommonError("invalid native array buffer".into()));
        }
        // SAFETY: GetData borrows the native vector. The buffer owns it and
        // operations that may change the buffer require exclusive access.
        Ok(unsafe { std::slice::from_raw_parts(data, len as usize) })
    }
}

impl Drop for UdsArrayBuffer {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns exactly one SDK handle.
        unsafe { OH_UdsArrayBuffer_Destroy(self.raw.as_ptr()) };
    }
}
