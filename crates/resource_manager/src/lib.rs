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
    OH_ResourceManager_RemoveResource, ResourceManager_ErrorCode,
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

fn to_cstring(label: &str, value: &str) -> Result<CString, RawFileError> {
    CString::new(value).map_err(|_| RawFileError::FfiInnerError(format!("{label} contains NUL")))
}

struct OwnedBufferGuard<T, R: FnOnce(*mut T)> {
    ptr: *mut T,
    release: Option<R>,
}

impl<T, R: FnOnce(*mut T)> Drop for OwnedBufferGuard<T, R> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            if let Some(release) = self.release.take() {
                release(self.ptr);
            }
        }
    }
}

fn read_owned_bytes_with<T, Q, R>(
    operation: &str,
    query: Q,
    release: R,
) -> Result<Vec<u8>, RawFileError>
where
    Q: FnOnce(&mut *mut T, &mut u64) -> ResourceManager_ErrorCode,
    R: FnOnce(*mut T),
{
    let mut raw: *mut T = ptr::null_mut();
    let mut len: u64 = 0;
    let code = query(&mut raw, &mut len);
    let guard = OwnedBufferGuard {
        ptr: raw,
        release: Some(release),
    };
    if code != ResourceManager_ErrorCode_SUCCESS {
        return Err(RawFileError::FfiInnerError(format!(
            "{operation} failed: {code}"
        )));
    }
    let len = usize::try_from(len)
        .map_err(|_| RawFileError::FfiInnerError(format!("{operation} length overflow: {len}")))?;
    if len == 0 {
        return Ok(Vec::new());
    }
    if guard.ptr.is_null() {
        return Err(RawFileError::FfiInnerError(format!(
            "{operation} returned null buffer for non-zero length {len}"
        )));
    }
    // SAFETY: `query` succeeded and populated `guard.ptr` with `len` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(guard.ptr.cast::<u8>(), len) }.to_vec();
    drop(guard);
    Ok(bytes)
}

fn read_owned_string_with<Q, R>(
    operation: &str,
    query: Q,
    release: R,
) -> Result<String, RawFileError>
where
    Q: FnOnce(&mut *mut c_char) -> ResourceManager_ErrorCode,
    R: FnOnce(*mut c_char),
{
    let mut raw: *mut c_char = ptr::null_mut();
    let code = query(&mut raw);
    let guard = OwnedBufferGuard {
        ptr: raw,
        release: Some(release),
    };
    if code != ResourceManager_ErrorCode_SUCCESS {
        return Err(RawFileError::FfiInnerError(format!(
            "{operation} failed: {code}"
        )));
    }
    if guard.ptr.is_null() {
        return Ok(String::new());
    }
    // SAFETY: `query` succeeded and populated `guard.ptr` with a NUL-terminated C string.
    let text = unsafe { CStr::from_ptr(guard.ptr) }
        .to_string_lossy()
        .into_owned();
    drop(guard);
    Ok(text)
}

struct OwnedStringArrayGuard<R: FnOnce(&mut *mut *mut c_char, u32)> {
    ptr: *mut *mut c_char,
    len: u32,
    release: Option<R>,
}

impl<R: FnOnce(&mut *mut *mut c_char, u32)> Drop for OwnedStringArrayGuard<R> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            if let Some(release) = self.release.take() {
                release(&mut self.ptr, self.len);
            }
        }
    }
}

fn read_string_array_with<Q, R>(
    operation: &str,
    query: Q,
    release: R,
) -> Result<Vec<String>, RawFileError>
where
    Q: FnOnce(&mut *mut *mut c_char, &mut u32) -> ResourceManager_ErrorCode,
    R: FnOnce(&mut *mut *mut c_char, u32),
{
    let mut raw: *mut *mut c_char = ptr::null_mut();
    let mut len: u32 = 0;
    let code = query(&mut raw, &mut len);
    let guard = OwnedStringArrayGuard {
        ptr: raw,
        len,
        release: Some(release),
    };
    if code != ResourceManager_ErrorCode_SUCCESS {
        return Err(RawFileError::FfiInnerError(format!(
            "{operation} failed: {code}"
        )));
    }
    if len == 0 || guard.ptr.is_null() {
        return Ok(Vec::new());
    }
    let slice = unsafe { std::slice::from_raw_parts(guard.ptr, len as usize) };
    let mut out = Vec::with_capacity(slice.len());
    for &item in slice {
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
    drop(guard);
    Ok(out)
}

fn free_malloc<T>(ptr: *mut T) {
    // SAFETY: `ptr` was allocated by `malloc()` in `libohresmgr`.
    unsafe { libc::free(ptr.cast()) };
}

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
        read_configuration_with(
            "OH_ResourceManager_GetConfiguration",
            |cfg| unsafe {
                OH_ResourceManager_GetConfiguration(self.resource_manager.as_ptr(), cfg)
            },
            |cfg| {
                let _ = unsafe { OH_ResourceManager_ReleaseConfiguration(cfg) };
            },
        )
    }

    /// Obtains the device resource configuration via `OH_ResourceManager_GetResourceConfiguration`.
    ///
    /// Requires the `api-20` feature and API 20+ at runtime.
    #[cfg(feature = "api-20")]
    pub fn resource_configuration(&self) -> Result<Configuration, RawFileError> {
        read_configuration_with(
            "OH_ResourceManager_GetResourceConfiguration",
            |cfg| unsafe {
                ohos_resource_manager_sys::OH_ResourceManager_GetResourceConfiguration(
                    self.resource_manager.as_ptr(),
                    cfg,
                )
            },
            |cfg| {
                let _ = unsafe { OH_ResourceManager_ReleaseConfiguration(cfg) };
            },
        )
    }

    /// Returns the list of locales supported by the application (API 12+).
    pub fn locales(&self, include_system: bool) -> Result<Vec<String>, RawFileError> {
        read_string_array_with(
            "OH_ResourceManager_GetLocalesData",
            |out, len| unsafe {
                OH_ResourceManager_GetLocalesData(
                    self.resource_manager.as_ptr(),
                    out,
                    len,
                    include_system,
                )
            },
            |out, len| {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(out, len) };
            },
        )
    }

    /// Obtains a plain string resource by resource ID (API 12+).
    pub fn string(&self, res_id: u32) -> Result<String, RawFileError> {
        read_owned_string_with(
            "OH_ResourceManager_GetString",
            |out| unsafe {
                OH_ResourceManager_GetString(self.resource_manager.as_ptr(), res_id, out)
            },
            free_malloc,
        )
    }

    /// Obtains a plain string resource by resource name (API 12+).
    pub fn string_by_name(&self, name: &str) -> Result<String, RawFileError> {
        let name = to_cstring("resource name", name)?;
        read_owned_string_with(
            "OH_ResourceManager_GetStringByName",
            |out| unsafe {
                OH_ResourceManager_GetStringByName(
                    self.resource_manager.as_ptr(),
                    name.as_ptr(),
                    out,
                )
            },
            free_malloc,
        )
    }

    /// Obtains a string array resource by resource ID (API 12+).
    pub fn string_array(&self, res_id: u32) -> Result<Vec<String>, RawFileError> {
        read_string_array_with(
            "OH_ResourceManager_GetStringArray",
            |out, len| unsafe {
                OH_ResourceManager_GetStringArray(self.resource_manager.as_ptr(), res_id, out, len)
            },
            |out, len| {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(out, len) };
            },
        )
    }

    /// Obtains a string array resource by resource name (API 12+).
    pub fn string_array_by_name(&self, name: &str) -> Result<Vec<String>, RawFileError> {
        let name = to_cstring("resource name", name)?;
        read_string_array_with(
            "OH_ResourceManager_GetStringArrayByName",
            |out, len| unsafe {
                OH_ResourceManager_GetStringArrayByName(
                    self.resource_manager.as_ptr(),
                    name.as_ptr(),
                    out,
                    len,
                )
            },
            |out, len| {
                let _ = unsafe { OH_ResourceManager_ReleaseStringArray(out, len) };
            },
        )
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
        let name = to_cstring("resource name", name)?;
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
        let name = to_cstring("resource name", name)?;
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
        let name = to_cstring("resource name", name)?;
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
        let name = to_cstring("resource name", name)?;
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
        let name = to_cstring("resource name", name)?;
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
        let path = to_cstring("overlay resource path", path)?;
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
        let path = to_cstring("overlay resource path", path)?;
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
        let use_name = to_cstring("resource name", &name)?;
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
        read_owned_bytes_with(
            "Media",
            |out, len| unsafe {
                OH_ResourceManager_GetMedia(
                    self.resource_manager.as_ptr(),
                    res_id,
                    out,
                    len,
                    use_density.into(),
                )
            },
            free_malloc,
        )
    }

    pub fn media_base64(
        &self,
        res_id: u32,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        read_owned_bytes_with(
            "Media base64",
            |out, len| unsafe {
                OH_ResourceManager_GetMediaBase64(
                    self.resource_manager.as_ptr(),
                    res_id,
                    out,
                    len,
                    use_density.into(),
                )
            },
            free_malloc,
        )
    }

    pub fn media_by_name(
        &self,
        name: String,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let use_name = to_cstring("resource name", &name)?;
        read_owned_bytes_with(
            "Media by name",
            |out, len| unsafe {
                OH_ResourceManager_GetMediaByName(
                    self.resource_manager.as_ptr(),
                    use_name.as_ptr().cast(),
                    out,
                    len,
                    use_density.into(),
                )
            },
            free_malloc,
        )
    }

    pub fn media_base64_by_name(
        &self,
        name: String,
        density: Option<ScreenDensity>,
    ) -> Result<Vec<u8>, RawFileError> {
        let use_density = density.unwrap_or_default();
        let use_name = to_cstring("resource name", &name)?;
        read_owned_bytes_with(
            "Media base64 by name",
            |out, len| unsafe {
                OH_ResourceManager_GetMediaBase64ByName(
                    self.resource_manager.as_ptr(),
                    use_name.as_ptr().cast(),
                    out,
                    len,
                    use_density.into(),
                )
            },
            free_malloc,
        )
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ohos_resource_manager_sys::ResourceManager_ErrorCode_ERROR_CODE_RES_ID_NOT_FOUND;

    use super::*;

    #[test]
    fn read_owned_bytes_copies_and_releases_buffer() {
        let mut backing = vec![1u8, 2, 3, 4];
        let backing_ptr = backing.as_mut_ptr();
        let backing_len = backing.len() as u64;
        let freed = AtomicUsize::new(0);
        let bytes = read_owned_bytes_with(
            "Media",
            |out, len| {
                *out = backing_ptr;
                *len = backing_len;
                ResourceManager_ErrorCode_SUCCESS
            },
            |ptr| {
                assert_eq!(ptr, backing_ptr);
                freed.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap();
        assert_eq!(bytes, vec![1, 2, 3, 4]);
        assert_eq!(freed.load(Ordering::SeqCst), 1);

        // Null pointer with non-zero length is rejected cleanly.
        let err = read_owned_bytes_with::<u8, _, _>(
            "Media",
            |out, len| {
                *out = ptr::null_mut();
                *len = 8;
                ResourceManager_ErrorCode_SUCCESS
            },
            |_| unreachable!("null pointer must not be released"),
        )
        .unwrap_err();
        assert!(err.to_string().contains("null buffer"));

        // Native error still frees any non-null buffer that was assigned.
        let err_freed = AtomicUsize::new(0);
        let err = read_owned_bytes_with(
            "Media",
            |out, _| {
                *out = backing_ptr;
                ResourceManager_ErrorCode_ERROR_CODE_RES_ID_NOT_FOUND
            },
            |_| {
                err_freed.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("Media failed"));
        assert_eq!(err_freed.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn read_owned_string_and_string_array_copy_and_release() {
        let text = CString::new("hello").unwrap();
        let freed = AtomicUsize::new(0);
        let s = read_owned_string_with(
            "GetString",
            |out| {
                *out = text.as_ptr() as *mut c_char;
                ResourceManager_ErrorCode_SUCCESS
            },
            |_| {
                freed.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap();
        assert_eq!(s, "hello");
        assert_eq!(freed.load(Ordering::SeqCst), 1);

        let item0 = CString::new("zh-Hans").unwrap();
        let item1 = CString::new("en-US").unwrap();
        let mut ptrs = [
            item0.as_ptr() as *mut c_char,
            ptr::null_mut(),
            item1.as_ptr() as *mut c_char,
        ];
        let arr_freed = AtomicUsize::new(0);
        let arr = read_string_array_with(
            "GetLocalesData",
            |out, len| {
                *out = ptrs.as_mut_ptr();
                *len = ptrs.len() as u32;
                ResourceManager_ErrorCode_SUCCESS
            },
            |out, len| {
                assert_eq!(len, 3);
                assert!(!(*out).is_null());
                arr_freed.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap();
        assert_eq!(arr, vec!["zh-Hans", "", "en-US"]);
        assert_eq!(arr_freed.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn to_cstring_rejects_embedded_nul() {
        assert!(to_cstring("resource name", "valid_name").is_ok());
        assert!(to_cstring("resource name", "bad\0name").is_err());
    }
}
