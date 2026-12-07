use ohos_resource_manager_sys::{
    ArkUI_DrawableDescriptor, OH_ResourceManager_AddResource, OH_ResourceManager_GetBool,
    OH_ResourceManager_GetBoolByName, OH_ResourceManager_GetColor,
    OH_ResourceManager_GetColorByName, OH_ResourceManager_GetConfiguration,
    OH_ResourceManager_GetDrawableDescriptor, OH_ResourceManager_GetDrawableDescriptorByName,
    OH_ResourceManager_GetFloat, OH_ResourceManager_GetFloatByName, OH_ResourceManager_GetInt,
    OH_ResourceManager_GetIntByName, OH_ResourceManager_GetLocalesData,
    OH_ResourceManager_GetMedia, OH_ResourceManager_GetMediaBase64,
    OH_ResourceManager_GetMediaBase64ByName, OH_ResourceManager_GetMediaByName,
    OH_ResourceManager_GetString, OH_ResourceManager_GetStringArray,
    OH_ResourceManager_GetStringArrayByName, OH_ResourceManager_GetStringByName,
    OH_ResourceManager_GetSymbol, OH_ResourceManager_GetSymbolByName,
    OH_ResourceManager_ReleaseConfiguration, OH_ResourceManager_ReleaseStringArray,
    OH_ResourceManager_RemoveResource, ResourceManager_Configuration,
    ResourceManager_ErrorCode_SUCCESS,
};
use std::ffi::{c_char, CStr, CString};
use std::ptr;
use std::ptr::NonNull;

#[cfg(feature = "napi")]
use napi_ohos::{bindgen_prelude::Object, Env, JsValue};
#[cfg(feature = "napi")]
use ohos_resource_manager_sys::OH_ResourceManager_InitNativeResourceManager;

use ohos_resource_manager_sys::{
    NativeResourceManager, OH_ResourceManager_IsRawDir,
    OH_ResourceManager_ReleaseNativeResourceManager,
};

mod bounded_read;
mod configuration;
mod error;
mod info;
mod raw_dir;

pub use configuration::*;
pub use error::*;
pub use info::*;
pub use raw_dir::*;

/// Resource Manager
pub struct ResourceManager {
    pub resource_manager: NonNull<NativeResourceManager>,
}

impl ResourceManager {
    /// Opens a HAP raw resource (API 8), rejecting NULs and absent resources.
    pub fn open_raw_file(&self, path: &str) -> Result<RawFile, RawFileError> {
        let path = CString::new(path)
            .map_err(|_| RawFileError::FfiInnerError("raw resource path contains NUL".into()))?;
        // SAFETY: this manager and the terminated path remain live during the call.
        let raw = unsafe {
            ohos_resource_manager_sys::OH_ResourceManager_OpenRawFile(
                self.resource_manager.as_ptr(),
                path.as_ptr(),
            )
        };
        if raw.is_null() {
            return Err(RawFileError::FfiInnerError(
                "raw resource does not exist".into(),
            ));
        }
        Ok(RawFile::from_raw(raw))
    }

    /// Converts an ArkTS resource manager during its active N-API callback.
    /// The ArkTS value is not retained; null native results are reported as errors.
    #[cfg(feature = "napi")]
    pub fn from_napi_value(
        value: napi_ohos::bindgen_prelude::Unknown<'_>,
    ) -> napi_ohos::Result<Self> {
        let value = value.value();
        let raw = unsafe { OH_ResourceManager_InitNativeResourceManager(value.env, value.value) };
        let resource_manager = NonNull::new(raw).ok_or_else(|| {
            napi_ohos::Error::from_reason("Failed to initialize native resource manager")
        })?;
        Ok(Self { resource_manager })
    }

    /// Use the resource manager from arkts to create a raw file manager.
    /// Be aware that none of these methods are thread-safe.
    /// ### Example
    /// ```no_run
    /// use napi_derive_ohos::napi;
    /// use napi_ohos::{bindgen_prelude::Object, Env};
    /// use ohos_raw_binding::Raw;
    ///
    /// #[napi]
    /// pub fn raw_example(
    ///     env: Env,
    ///     #[napi(ts_arg_type = "resourceManager.ResourceManager")] resource_manager: Object,
    /// ) -> i32 {
    ///     let raw_manager = Raw::new(env, resource_manager);
    ///     let raw_dir = raw_manager.open_dir("");
    ///     let count = raw_dir.count();
    ///     count
    /// }
    /// ```
    #[cfg(feature = "napi")]
    pub fn new(env: Env, resource_manager: Object) -> Self {
        let raw = unsafe {
            OH_ResourceManager_InitNativeResourceManager(env.raw(), resource_manager.raw())
        };

        #[cfg(debug_assertions)]
        assert!(!raw.is_null(), "Raw is null");

        ResourceManager {
            resource_manager: unsafe { NonNull::new_unchecked(raw) },
        }
    }

    pub fn from_raw(raw: *mut NativeResourceManager) -> Self {
        #[cfg(debug_assertions)]
        assert!(!raw.is_null(), "Raw is null");

        ResourceManager {
            resource_manager: unsafe { NonNull::new_unchecked(raw) },
        }
    }

    /// get raw file dirs
    pub fn open_dir<S: AsRef<str>>(
        &self,
        path: S,
        recursive: bool,
    ) -> Result<RawDir, RawFileError> {
        Ok(RawDir::from_raw(
            self.resource_manager,
            path.as_ref().to_string(),
            recursive,
        ))
    }

    pub fn is_raw_dir<S: AsRef<str>>(&self, path: S) -> bool {
        let dir = CString::new(path.as_ref()).expect("Can't crate CString.");
        unsafe { OH_ResourceManager_IsRawDir(self.resource_manager.as_ptr(), dir.as_ptr().cast()) }
    }

    /// Obtains the device resource configuration via `OH_ResourceManager_GetConfiguration` (API 12+).
    ///
    /// Note: OpenHarmony deprecated `OH_ResourceManager_GetConfiguration` in API 20 in favor of
    /// [`Self::resource_configuration`] (`OH_ResourceManager_GetResourceConfiguration`), because
    /// the older API reports `screenDensity` as `dpi / 160` rounded to an integer rather than the
    /// [`ScreenDensity`] DPI bucket.
    pub fn configuration(&self) -> Result<Configuration, RawFileError> {
        let mut raw = ResourceManager_Configuration {
            direction: 0,
            locale: ptr::null_mut(),
            deviceType: 0,
            screenDensity: 0,
            colorMode: 0,
            mcc: 0,
            mnc: 0,
            reserved: [0; 20],
        };
        let code = unsafe {
            OH_ResourceManager_GetConfiguration(self.resource_manager.as_ptr(), &mut raw)
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetConfiguration failed: {code}"
            )));
        }
        let config = unsafe { Configuration::from_raw(&raw) };
        let _ = unsafe { OH_ResourceManager_ReleaseConfiguration(&mut raw) };
        Ok(config)
    }

    /// Obtains the device resource configuration via `OH_ResourceManager_GetResourceConfiguration`.
    ///
    /// Requires the `api-20` feature and API 20+ at runtime.
    #[cfg(feature = "api-20")]
    pub fn resource_configuration(&self) -> Result<Configuration, RawFileError> {
        let mut raw = ResourceManager_Configuration {
            direction: 0,
            locale: ptr::null_mut(),
            deviceType: 0,
            screenDensity: 0,
            colorMode: 0,
            mcc: 0,
            mnc: 0,
            reserved: [0; 20],
        };
        let code = unsafe {
            ohos_resource_manager_sys::OH_ResourceManager_GetResourceConfiguration(
                self.resource_manager.as_ptr(),
                &mut raw,
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetResourceConfiguration failed: {code}"
            )));
        }
        let config = unsafe { Configuration::from_raw(&raw) };
        let _ = unsafe { OH_ResourceManager_ReleaseConfiguration(&mut raw) };
        Ok(config)
    }

    /// Returns the list of locales supported by the application (API 12+).
    pub fn locales(&self, include_system: bool) -> Result<Vec<String>, RawFileError> {
        let mut raw: *mut *mut c_char = ptr::null_mut();
        let mut len: u32 = 0;
        let code = unsafe {
            OH_ResourceManager_GetLocalesData(
                self.resource_manager.as_ptr(),
                &mut raw,
                &mut len,
                include_system,
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetLocalesData failed: {code}"
            )));
        }
        if raw.is_null() {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(len as usize);
        for &item in unsafe { std::slice::from_raw_parts(raw, len as usize) } {
            if item.is_null() {
                out.push(String::new());
            } else {
                out.push(
                    unsafe { CStr::from_ptr(item) }
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
        let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
        Ok(out)
    }

    /// Obtains a plain string resource by resource ID (API 12+).
    pub fn string(&self, res_id: u32) -> Result<String, RawFileError> {
        let mut raw: *mut c_char = ptr::null_mut();
        let code = unsafe {
            OH_ResourceManager_GetString(self.resource_manager.as_ptr(), res_id, &mut raw)
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetString failed: {code}"
            )));
        }
        if raw.is_null() {
            return Ok(String::new());
        }
        let text = unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned();
        unsafe { libc::free(raw.cast()) };
        Ok(text)
    }

    /// Obtains a plain string resource by resource name (API 12+).
    pub fn string_by_name(&self, name: &str) -> Result<String, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut raw: *mut c_char = ptr::null_mut();
        let code = unsafe {
            OH_ResourceManager_GetStringByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut raw,
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetStringByName failed: {code}"
            )));
        }
        if raw.is_null() {
            return Ok(String::new());
        }
        let text = unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned();
        unsafe { libc::free(raw.cast()) };
        Ok(text)
    }

    /// Obtains a string array resource by resource ID (API 12+).
    pub fn string_array(&self, res_id: u32) -> Result<Vec<String>, RawFileError> {
        let mut raw: *mut *mut c_char = ptr::null_mut();
        let mut len: u32 = 0;
        let code = unsafe {
            OH_ResourceManager_GetStringArray(
                self.resource_manager.as_ptr(),
                res_id,
                &mut raw,
                &mut len,
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetStringArray failed: {code}"
            )));
        }
        if raw.is_null() {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(len as usize);
        for &item in unsafe { std::slice::from_raw_parts(raw, len as usize) } {
            if item.is_null() {
                out.push(String::new());
            } else {
                out.push(
                    unsafe { CStr::from_ptr(item) }
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
        let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
        Ok(out)
    }

    /// Obtains a string array resource by resource name (API 12+).
    pub fn string_array_by_name(&self, name: &str) -> Result<Vec<String>, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut raw: *mut *mut c_char = ptr::null_mut();
        let mut len: u32 = 0;
        let code = unsafe {
            OH_ResourceManager_GetStringArrayByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut raw,
                &mut len,
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetStringArrayByName failed: {code}"
            )));
        }
        if raw.is_null() {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(len as usize);
        for &item in unsafe { std::slice::from_raw_parts(raw, len as usize) } {
            if item.is_null() {
                out.push(String::new());
            } else {
                out.push(
                    unsafe { CStr::from_ptr(item) }
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
        let _ = unsafe { OH_ResourceManager_ReleaseStringArray(&mut raw, len) };
        Ok(out)
    }

    /// Obtains an ARGB color resource by resource ID (API 12+).
    pub fn color(&self, res_id: u32) -> Result<u32, RawFileError> {
        let mut value = 0u32;
        let code = unsafe {
            OH_ResourceManager_GetColor(self.resource_manager.as_ptr(), res_id, &mut value)
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetColor failed: {code}"
            )))
        }
    }

    /// Obtains an ARGB color resource by resource name (API 12+).
    pub fn color_by_name(&self, name: &str) -> Result<u32, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut value = 0u32;
        let code = unsafe {
            OH_ResourceManager_GetColorByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut value,
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetColorByName failed: {code}"
            )))
        }
    }

    /// Obtains an integer resource by resource ID (API 12+).
    pub fn int(&self, res_id: u32) -> Result<i32, RawFileError> {
        let mut value = 0i32;
        let code = unsafe {
            OH_ResourceManager_GetInt(self.resource_manager.as_ptr(), res_id, &mut value)
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetInt failed: {code}"
            )))
        }
    }

    /// Obtains an integer resource by resource name (API 12+).
    pub fn int_by_name(&self, name: &str) -> Result<i32, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut value = 0i32;
        let code = unsafe {
            OH_ResourceManager_GetIntByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut value,
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetIntByName failed: {code}"
            )))
        }
    }

    /// Obtains a floating-point resource by resource ID (API 12+).
    pub fn float(&self, res_id: u32) -> Result<f32, RawFileError> {
        let mut value = 0f32;
        let code = unsafe {
            OH_ResourceManager_GetFloat(self.resource_manager.as_ptr(), res_id, &mut value)
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetFloat failed: {code}"
            )))
        }
    }

    /// Obtains a floating-point resource by resource name (API 12+).
    pub fn float_by_name(&self, name: &str) -> Result<f32, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut value = 0f32;
        let code = unsafe {
            OH_ResourceManager_GetFloatByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut value,
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetFloatByName failed: {code}"
            )))
        }
    }

    /// Obtains a boolean resource by resource ID (API 12+).
    pub fn bool(&self, res_id: u32) -> Result<bool, RawFileError> {
        let mut value = false;
        let code = unsafe {
            OH_ResourceManager_GetBool(self.resource_manager.as_ptr(), res_id, &mut value)
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetBool failed: {code}"
            )))
        }
    }

    /// Obtains a boolean resource by resource name (API 12+).
    pub fn bool_by_name(&self, name: &str) -> Result<bool, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut value = false;
        let code = unsafe {
            OH_ResourceManager_GetBoolByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut value,
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetBoolByName failed: {code}"
            )))
        }
    }

    /// Obtains the Unicode code point of a symbol resource by resource ID (API 12+).
    pub fn symbol(&self, res_id: u32) -> Result<u32, RawFileError> {
        let mut value = 0u32;
        let code = unsafe {
            OH_ResourceManager_GetSymbol(self.resource_manager.as_ptr(), res_id, &mut value)
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetSymbol failed: {code}"
            )))
        }
    }

    /// Obtains the Unicode code point of a symbol resource by resource name (API 12+).
    pub fn symbol_by_name(&self, name: &str) -> Result<u32, RawFileError> {
        let name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut value = 0u32;
        let code = unsafe {
            OH_ResourceManager_GetSymbolByName(
                self.resource_manager.as_ptr(),
                name.as_ptr(),
                &mut value,
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(value)
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_GetSymbolByName failed: {code}"
            )))
        }
    }

    /// Loads an overlay resource package at `path` (API 12+).
    pub fn add_resource(&self, path: &str) -> Result<(), RawFileError> {
        let path = CString::new(path).map_err(|_| {
            RawFileError::FfiInnerError("overlay resource path contains NUL".into())
        })?;
        let code = unsafe {
            OH_ResourceManager_AddResource(self.resource_manager.as_ptr(), path.as_ptr())
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(())
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_AddResource failed: {code}"
            )))
        }
    }

    /// Removes a previously loaded overlay resource package at `path` (API 12+).
    pub fn remove_resource(&self, path: &str) -> Result<(), RawFileError> {
        let path = CString::new(path).map_err(|_| {
            RawFileError::FfiInnerError("overlay resource path contains NUL".into())
        })?;
        let code = unsafe {
            OH_ResourceManager_RemoveResource(self.resource_manager.as_ptr(), path.as_ptr())
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(())
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "OH_ResourceManager_RemoveResource failed: {code}"
            )))
        }
    }

    pub fn drawable_descriptor(
        &self,
        id: u32,
        density: Option<ScreenDensity>,
        icon_type: Option<IconType>,
    ) -> Result<*mut *mut ArkUI_DrawableDescriptor, RawFileError> {
        let use_density = density.unwrap_or_default();
        let use_icon = icon_type.unwrap_or_default();
        let mut raw: *mut ArkUI_DrawableDescriptor = ptr::null_mut();
        let code = unsafe {
            OH_ResourceManager_GetDrawableDescriptor(
                self.resource_manager.as_ptr(),
                id,
                &mut raw,
                use_density.into(),
                use_icon.into(),
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(Box::into_raw(Box::new(raw)))
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "Drawable descriptor failed: {}",
                code
            )))
        }
    }

    pub fn drawable_descriptor_by_name(
        &self,
        name: String,
        density: Option<ScreenDensity>,
        icon_type: Option<IconType>,
    ) -> Result<*mut *mut ArkUI_DrawableDescriptor, RawFileError> {
        let use_name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let use_density = density.unwrap_or_default();
        let use_icon = icon_type.unwrap_or_default();
        let mut raw: *mut ArkUI_DrawableDescriptor = ptr::null_mut();
        let code = unsafe {
            OH_ResourceManager_GetDrawableDescriptorByName(
                self.resource_manager.as_ptr(),
                use_name.as_ptr().cast(),
                &mut raw,
                use_density.into(),
                use_icon.into(),
            )
        };
        if code == ResourceManager_ErrorCode_SUCCESS {
            Ok(Box::into_raw(Box::new(raw)))
        } else {
            Err(RawFileError::FfiInnerError(format!(
                "Drawable descriptor by name failed: {}",
                code
            )))
        }
    }

    pub fn media(
        &self,
        res_id: u32,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let mut raw: *mut u8 = ptr::null_mut();
        let mut len: u64 = 0;
        let code = unsafe {
            OH_ResourceManager_GetMedia(
                self.resource_manager.as_ptr(),
                res_id,
                &mut raw,
                &mut len,
                use_density.into(),
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!("Media failed: {code}")));
        }
        if raw.is_null() {
            return if len == 0 {
                Ok(Vec::new())
            } else {
                Err(RawFileError::FfiInnerError(format!(
                    "Media returned null buffer for non-zero length {len}"
                )))
            };
        }
        let result = match usize::try_from(len) {
            Ok(0) => Ok(Vec::new()),
            Ok(byte_len) => Ok(unsafe { std::slice::from_raw_parts(raw, byte_len) }.to_vec()),
            Err(_) => Err(RawFileError::FfiInnerError(format!(
                "Media length overflow: {len}"
            ))),
        };
        unsafe { libc::free(raw.cast()) };
        result
    }

    pub fn media_base64(
        &self,
        res_id: u32,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let mut raw: *mut c_char = ptr::null_mut();
        let mut len: u64 = 0;
        let code = unsafe {
            OH_ResourceManager_GetMediaBase64(
                self.resource_manager.as_ptr(),
                res_id,
                &mut raw,
                &mut len,
                use_density.into(),
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "Media base64 failed: {code}"
            )));
        }
        if raw.is_null() {
            return if len == 0 {
                Ok(Vec::new())
            } else {
                Err(RawFileError::FfiInnerError(format!(
                    "Media base64 returned null buffer for non-zero length {len}"
                )))
            };
        }
        let result = match usize::try_from(len) {
            Ok(0) => Ok(Vec::new()),
            Ok(byte_len) => {
                Ok(unsafe { std::slice::from_raw_parts(raw.cast::<u8>(), byte_len) }.to_vec())
            }
            Err(_) => Err(RawFileError::FfiInnerError(format!(
                "Media base64 length overflow: {len}"
            ))),
        };
        unsafe { libc::free(raw.cast()) };
        result
    }

    pub fn media_by_name(
        &self,
        name: String,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let use_name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut raw: *mut u8 = ptr::null_mut();
        let mut len: u64 = 0;
        let code = unsafe {
            OH_ResourceManager_GetMediaByName(
                self.resource_manager.as_ptr(),
                use_name.as_ptr().cast(),
                &mut raw,
                &mut len,
                use_density.into(),
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "Media by name failed: {code}"
            )));
        }
        if raw.is_null() {
            return if len == 0 {
                Ok(Vec::new())
            } else {
                Err(RawFileError::FfiInnerError(format!(
                    "Media by name returned null buffer for non-zero length {len}"
                )))
            };
        }
        let result = match usize::try_from(len) {
            Ok(0) => Ok(Vec::new()),
            Ok(byte_len) => Ok(unsafe { std::slice::from_raw_parts(raw, byte_len) }.to_vec()),
            Err(_) => Err(RawFileError::FfiInnerError(format!(
                "Media by name length overflow: {len}"
            ))),
        };
        unsafe { libc::free(raw.cast()) };
        result
    }

    pub fn media_base64_by_name(
        &self,
        name: String,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let use_name = CString::new(name)
            .map_err(|_| RawFileError::FfiInnerError("resource name contains NUL".into()))?;
        let mut raw: *mut c_char = ptr::null_mut();
        let mut len: u64 = 0;
        let code = unsafe {
            OH_ResourceManager_GetMediaBase64ByName(
                self.resource_manager.as_ptr(),
                use_name.as_ptr().cast(),
                &mut raw,
                &mut len,
                use_density.into(),
            )
        };
        if code != ResourceManager_ErrorCode_SUCCESS {
            if !raw.is_null() {
                unsafe { libc::free(raw.cast()) };
            }
            return Err(RawFileError::FfiInnerError(format!(
                "Media base64 by name failed: {code}"
            )));
        }
        if raw.is_null() {
            return if len == 0 {
                Ok(Vec::new())
            } else {
                Err(RawFileError::FfiInnerError(format!(
                    "Media base64 by name returned null buffer for non-zero length {len}"
                )))
            };
        }
        let result = match usize::try_from(len) {
            Ok(0) => Ok(Vec::new()),
            Ok(byte_len) => {
                Ok(unsafe { std::slice::from_raw_parts(raw.cast::<u8>(), byte_len) }.to_vec())
            }
            Err(_) => Err(RawFileError::FfiInnerError(format!(
                "Media base64 by name length overflow: {len}"
            ))),
        };
        unsafe { libc::free(raw.cast()) };
        result
    }
}

unsafe impl Send for ResourceManager {}
unsafe impl Sync for ResourceManager {}

impl Drop for ResourceManager {
    fn drop(&mut self) {
        unsafe {
            OH_ResourceManager_ReleaseNativeResourceManager(self.resource_manager.as_ptr());
        }
    }
}
