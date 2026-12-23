//! API 23 generic values and store snapshots.
use super::{copy_pairs, copy_value, Value};
use crate::{error::check, sys::*, Preferences, PreferencesError, Result};
use std::ffi::CString;
use std::ptr::{self, NonNull};

struct NativeValue(NonNull<OH_PreferencesValue>);

impl NativeValue {
    fn new() -> Result<Self> {
        NonNull::new(unsafe { OH_PreferencesValue_Create() })
            .map(Self)
            .ok_or(PreferencesError::InvalidOutput("null value"))
    }

    fn set(&self, value: &Value) -> Result<()> {
        let raw = self.0.as_ptr();
        unsafe {
            check(match value {
                Value::Int(n) => OH_PreferencesValue_SetInt(raw, *n),
                Value::Bool(b) => OH_PreferencesValue_SetBool(raw, *b),
                Value::String(s) => {
                    OH_PreferencesValue_SetString(raw, CString::new(s.as_str())?.as_ptr())
                }
                Value::Int64(n) => OH_PreferencesValue_SetInt64(raw, *n),
                Value::Double(n) => OH_PreferencesValue_SetDouble(raw, *n),
                Value::IntArray(v) => OH_PreferencesValue_SetIntArray(raw, v.as_ptr(), count(v)?),
                Value::BoolArray(v) => OH_PreferencesValue_SetBoolArray(raw, v.as_ptr(), count(v)?),
                Value::Int64Array(v) => {
                    OH_PreferencesValue_SetInt64Array(raw, v.as_ptr(), count(v)?)
                }
                Value::DoubleArray(v) => {
                    OH_PreferencesValue_SetDoubleArray(raw, v.as_ptr(), count(v)?)
                }
                Value::Blob(v) => OH_PreferencesValue_SetBlob(raw, v.as_ptr(), count(v)?),
                Value::StringArray(v) => {
                    let len = count(v)?;
                    let strings = v
                        .iter()
                        .map(|s| CString::new(s.as_str()))
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    let mut ptrs: Vec<_> = strings.iter().map(|s| s.as_ptr()).collect();
                    OH_PreferencesValue_SetStringArray(raw, ptrs.as_mut_ptr(), len)
                }
            })
        }
    }
}

fn count<T>(values: &[T]) -> Result<u32> {
    values
        .len()
        .try_into()
        .map_err(|_| PreferencesError::TooManyElements)
}

impl Drop for NativeValue {
    fn drop(&mut self) {
        unsafe { OH_PreferencesValue_Destroy(self.0.as_ptr()) }
    }
}

struct NativePairs(*mut OH_PreferencesPair, u32);

impl Drop for NativePairs {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { OH_PreferencesPair_Destroy(self.0, self.1) }
        }
    }
}

impl Preferences {
    pub fn set_value(&self, key: &str, value: &Value) -> Result<()> {
        let key = CString::new(key)?;
        let native = NativeValue::new()?;
        native.set(value)?;
        check(unsafe { OH_Preferences_SetValue(self.0.as_ptr(), key.as_ptr(), native.0.as_ptr()) })
    }

    pub fn get_value(&self, key: &str) -> Result<Value> {
        let key = CString::new(key)?;
        // GetValue writes into a caller-created value through a double pointer.
        let native = NativeValue::new()?;
        let mut out = native.0.as_ptr();
        check(unsafe { OH_Preferences_GetValue(self.0.as_ptr(), key.as_ptr(), &mut out) })?;
        unsafe { copy_value(out) }
    }

    pub fn get_all(&self) -> Result<Vec<(String, Value)>> {
        let mut pairs = ptr::null_mut();
        let mut len = 0;
        check(unsafe { OH_Preferences_GetAll(self.0.as_ptr(), &mut pairs, &mut len) })?;
        let owned = NativePairs(pairs, len);
        unsafe { copy_pairs(owned.0, owned.1) }
    }
}

// OpenHarmony's CopyArrayOut and GetStringArray allocate with malloc.
// Copy before freeing, including the individual strings of a string array.
pub(super) unsafe fn read_array<T: Copy>(
    raw: *const OH_PreferencesValue,
    get: unsafe extern "C" fn(*const OH_PreferencesValue, *mut *mut T, *mut u32) -> i32,
) -> Result<Vec<T>> {
    let mut data = ptr::null_mut();
    let mut len = 0;
    check(unsafe { get(raw, &mut data, &mut len) })?;
    let result = if len == 0 {
        Ok(Vec::new())
    } else if data.is_null() || len as usize > isize::MAX as usize / size_of::<T>() {
        Err(PreferencesError::InvalidOutput("invalid array"))
    } else {
        Ok(unsafe { std::slice::from_raw_parts(data, len as usize) }.to_vec())
    };
    unsafe { libc::free(data.cast()) };
    result
}
