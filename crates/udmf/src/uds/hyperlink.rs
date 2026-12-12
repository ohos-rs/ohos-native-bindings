//! Hyperlink records (API 12).

use std::{
    ffi::{CStr, CString},
    os::raw::c_char,
    ptr::NonNull,
};

use ohos_udmf_sys::{
    OH_UdsHyperlink, OH_UdsHyperlink_Create, OH_UdsHyperlink_Destroy,
    OH_UdsHyperlink_GetDescription, OH_UdsHyperlink_GetUrl, OH_UdsHyperlink_SetDescription,
    OH_UdsHyperlink_SetUrl,
};

use crate::{UdmfError, UdmfMeta, UdsValue};

/// Owns an SDK hyperlink handle. Its URL and description are copied on read.
pub struct UdsHyperlink {
    pub(crate) raw: NonNull<OH_UdsHyperlink>,
}

impl UdsHyperlink {
    /// Creates a hyperlink with an empty URL and description.
    pub fn new() -> Result<Self, UdmfError> {
        // SAFETY: the returned handle belongs to this instance until Drop.
        NonNull::new(unsafe { OH_UdsHyperlink_Create() })
            .map(|raw| Self { raw })
            .ok_or_else(|| UdmfError::UdsInitError("OH_UdsHyperlink_Create returned null".into()))
    }

    pub fn set_url(&self, url: &str) -> Result<(), UdmfError> {
        let url = CString::new(url).map_err(|e| UdmfError::CommonError(e.to_string()))?;
        // SAFETY: the SDK copies the string during this call.
        UdmfError::check_status(unsafe { OH_UdsHyperlink_SetUrl(self.raw.as_ptr(), url.as_ptr()) })
    }

    pub fn set_description(&self, description: &str) -> Result<(), UdmfError> {
        let description =
            CString::new(description).map_err(|e| UdmfError::CommonError(e.to_string()))?;
        // SAFETY: the SDK copies the string during this call.
        UdmfError::check_status(unsafe {
            OH_UdsHyperlink_SetDescription(self.raw.as_ptr(), description.as_ptr())
        })
    }

    pub fn url(&self) -> Result<String, UdmfError> {
        self.read_string(OH_UdsHyperlink_GetUrl)
    }

    pub fn description(&self) -> Result<String, UdmfError> {
        self.read_string(OH_UdsHyperlink_GetDescription)
    }

    fn read_string(
        &self,
        get: unsafe extern "C" fn(*mut OH_UdsHyperlink) -> *const c_char,
    ) -> Result<String, UdmfError> {
        // SAFETY: both SDK getters accept this live handle and return a
        // handle-owned C string. Copy it before the next native call.
        let value = unsafe { get(self.raw.as_ptr()) };
        if value.is_null() {
            return Err(UdmfError::CommonError(
                "null native hyperlink string".into(),
            ));
        }
        unsafe { CStr::from_ptr(value) }
            .to_str()
            .map(str::to_owned)
            .map_err(|e| UdmfError::CommonError(e.to_string()))
    }
}

impl UdsValue for UdsHyperlink {
    fn get_type(&self) -> Result<UdmfMeta, UdmfError> {
        Ok(UdmfMeta::Hyperlink)
    }
}

impl Drop for UdsHyperlink {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns exactly one SDK handle.
        unsafe { OH_UdsHyperlink_Destroy(self.raw.as_ptr()) }
    }
}
