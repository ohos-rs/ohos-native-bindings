#![doc = include_str!("../README.md")]

pub use ohos_preferences_sys as sys;

mod error;
mod observer;
mod value;

pub use error::{PreferencesError, Result};
pub use observer::Subscription;
pub use value::Value;

use error::check;
use std::{ffi::CString, ptr::NonNull};

/// Storage backends available starting at API 18.
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum StorageType {
    Xml = sys::Preferences_StorageType_PREFERENCES_STORAGE_XML,
    Gskv = sys::Preferences_StorageType_PREFERENCES_STORAGE_GSKV,
}

#[cfg(feature = "api-18")]
impl StorageType {
    pub fn is_supported(self) -> Result<bool> {
        let mut supported = false;
        check(unsafe { sys::OH_Preferences_IsStorageTypeSupported(self as u32, &mut supported) })?;
        Ok(supported)
    }
}

/// Native configuration, reusable across calls to open or delete a store.
pub struct PreferencesOptions(NonNull<sys::OH_PreferencesOption>);

impl PreferencesOptions {
    pub fn new(file_name: &str) -> Result<Self> {
        let name = CString::new(file_name)?;
        let options = Self(
            NonNull::new(unsafe { sys::OH_PreferencesOption_Create() })
                .ok_or(PreferencesError::InvalidOutput("null options"))?,
        );
        check(unsafe { sys::OH_PreferencesOption_SetFileName(options.0.as_ptr(), name.as_ptr()) })?;
        Ok(options)
    }

    pub fn set_bundle_name(&mut self, name: &str) -> Result<()> {
        let name = CString::new(name)?;
        check(unsafe { sys::OH_PreferencesOption_SetBundleName(self.0.as_ptr(), name.as_ptr()) })
    }

    pub fn set_data_group_id(&mut self, id: &str) -> Result<()> {
        let id = CString::new(id)?;
        check(unsafe { sys::OH_PreferencesOption_SetDataGroupId(self.0.as_ptr(), id.as_ptr()) })
    }

    #[cfg(feature = "api-18")]
    pub fn set_storage_type(&mut self, storage: StorageType) -> Result<()> {
        check(unsafe { sys::OH_PreferencesOption_SetStorageType(self.0.as_ptr(), storage as u32) })
    }

    pub fn open(&self) -> Result<Preferences> {
        let mut status = 0;
        let raw = unsafe { sys::OH_Preferences_Open(self.0.as_ptr(), &mut status) };
        check(status)?;
        NonNull::new(raw)
            .map(Preferences)
            .ok_or(PreferencesError::InvalidOutput("null store"))
    }

    /// Delete the entire store identified by these options. Close open handles first.
    #[cfg(feature = "api-23")]
    pub fn delete_preferences(&self) -> Result<()> {
        check(unsafe { sys::OH_Preferences_DeletePreferences(self.0.as_ptr()) })
    }
}

impl Drop for PreferencesOptions {
    fn drop(&mut self) {
        unsafe { sys::OH_PreferencesOption_Destroy(self.0.as_ptr()) };
    }
}

/// An open Preferences store. Dropping it closes the native handle.
pub struct Preferences(NonNull<sys::OH_Preferences>);

impl Preferences {
    pub fn open(file_name: &str) -> Result<Self> {
        PreferencesOptions::new(file_name)?.open()
    }

    /// Close once and report the native status, including any close error.
    pub fn close(self) -> Result<()> {
        let store = std::mem::ManuallyDrop::new(self);
        check(unsafe { sys::OH_Preferences_Close(store.0.as_ptr()) })
    }

    pub fn get_int(&self, key: &str) -> Result<i32> {
        let key = CString::new(key)?;
        let mut out = 0;
        check(unsafe { sys::OH_Preferences_GetInt(self.0.as_ptr(), key.as_ptr(), &mut out) })?;
        Ok(out)
    }

    pub fn get_bool(&self, key: &str) -> Result<bool> {
        let key = CString::new(key)?;
        let mut out = false;
        check(unsafe { sys::OH_Preferences_GetBool(self.0.as_ptr(), key.as_ptr(), &mut out) })?;
        Ok(out)
    }

    pub fn get_string(&self, key: &str) -> Result<String> {
        let key = CString::new(key)?;
        unsafe {
            value::read_string(|out, len| {
                sys::OH_Preferences_GetString(self.0.as_ptr(), key.as_ptr(), out, len)
            })
        }
    }

    pub fn set_int(&self, key: &str, value: i32) -> Result<()> {
        let key = CString::new(key)?;
        check(unsafe { sys::OH_Preferences_SetInt(self.0.as_ptr(), key.as_ptr(), value) })
    }

    pub fn set_bool(&self, key: &str, value: bool) -> Result<()> {
        let key = CString::new(key)?;
        check(unsafe { sys::OH_Preferences_SetBool(self.0.as_ptr(), key.as_ptr(), value) })
    }

    pub fn set_string(&self, key: &str, value: &str) -> Result<()> {
        let key = CString::new(key)?;
        let value = CString::new(value)?;
        check(unsafe {
            sys::OH_Preferences_SetString(self.0.as_ptr(), key.as_ptr(), value.as_ptr())
        })
    }

    /// Delete a single key.
    pub fn delete(&self, key: &str) -> Result<()> {
        let key = CString::new(key)?;
        check(unsafe { sys::OH_Preferences_Delete(self.0.as_ptr(), key.as_ptr()) })
    }

    #[cfg(feature = "api-23")]
    pub fn has_key(&self, key: &str) -> Result<bool> {
        let key = CString::new(key)?;
        Ok(unsafe { sys::OH_Preferences_HasKey(self.0.as_ptr(), key.as_ptr()) })
    }

    /// Persist the XML cache to disk.
    #[cfg(feature = "api-23")]
    pub fn flush(&self) -> Result<()> {
        check(unsafe { sys::OH_Preferences_Flush(self.0.as_ptr()) })
    }

    /// Remove all values from the store's cache.
    #[cfg(feature = "api-23")]
    pub fn clear_cache(&self) -> Result<()> {
        check(unsafe { sys::OH_Preferences_ClearCache(self.0.as_ptr()) })
    }
}

impl Drop for Preferences {
    fn drop(&mut self) {
        unsafe { sys::OH_Preferences_Close(self.0.as_ptr()) };
    }
}

#[cfg(all(test, not(target_env = "ohos")))]
mod tests;
