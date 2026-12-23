use crate::{enums::ValueType, error::check, sys, PreferencesError, Result};
use std::ffi::{c_char, CStr};
use std::ptr;

#[cfg(feature = "api-23")]
mod extended;

/// An owned value copied from a change notification or a store.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    Int(i32),
    Bool(bool),
    String(String),
    #[cfg(feature = "api-23")]
    Int64(i64),
    #[cfg(feature = "api-23")]
    Double(f64),
    #[cfg(feature = "api-23")]
    IntArray(Vec<i32>),
    #[cfg(feature = "api-23")]
    BoolArray(Vec<bool>),
    #[cfg(feature = "api-23")]
    StringArray(Vec<String>),
    #[cfg(feature = "api-23")]
    Int64Array(Vec<i64>),
    #[cfg(feature = "api-23")]
    DoubleArray(Vec<f64>),
    #[cfg(feature = "api-23")]
    Blob(Vec<u8>),
}

// On success the getter must return a buffer of the reported length owned
// by the caller and releasable with OH_Preferences_FreeString.
pub(super) unsafe fn read_string(
    get: impl FnOnce(&mut *mut c_char, &mut u32) -> i32,
) -> Result<String> {
    let mut data = ptr::null_mut();
    let mut len = 0;
    check(get(&mut data, &mut len))?;
    if data.is_null() {
        return Err(PreferencesError::InvalidOutput("null string"));
    }
    // Both native getters include the trailing NUL in the returned size.
    let result = if len == 0 || len as usize > isize::MAX as usize {
        Err(PreferencesError::InvalidOutput("invalid string length"))
    } else {
        let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len as usize) };
        bytes
            .strip_suffix(&[0])
            .ok_or(PreferencesError::InvalidOutput("unterminated string"))
            .and_then(decode)
    };
    unsafe { sys::OH_Preferences_FreeString(data) };
    result
}

fn decode(bytes: &[u8]) -> Result<String> {
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| PreferencesError::InvalidOutput("invalid UTF-8"))
}

unsafe fn copy_string(data: *const c_char) -> Result<String> {
    if data.is_null() {
        return Err(PreferencesError::InvalidOutput("null string"));
    }
    decode(unsafe { CStr::from_ptr(data) }.to_bytes())
}

// Pairs are borrowed for the duration of a callback or owned by GetAll.
// Never take ownership of the individual keys or values.
pub(super) unsafe fn copy_pairs(
    pairs: *const sys::OH_PreferencesPair,
    count: u32,
) -> Result<Vec<(String, Value)>> {
    if pairs.is_null() && count != 0 {
        return Err(PreferencesError::InvalidOutput("null pairs"));
    }
    (0..count)
        .map(|i| unsafe {
            let key = copy_string(sys::OH_PreferencesPair_GetKey(pairs, i))?;
            let value = copy_value(sys::OH_PreferencesPair_GetPreferencesValue(pairs, i))?;
            Ok((key, value))
        })
        .collect()
}

unsafe fn copy_value(raw: *const sys::OH_PreferencesValue) -> Result<Value> {
    use sys::*;
    if raw.is_null() {
        return Err(PreferencesError::InvalidOutput("null value"));
    }
    unsafe {
        let tag = OH_PreferencesValue_GetValueType(raw);
        match ValueType::try_from_raw(tag).ok_or(PreferencesError::UnsupportedValueType(tag))? {
            ValueType::Int => {
                let mut n = 0;
                check(OH_PreferencesValue_GetInt(raw, &mut n))?;
                Ok(Value::Int(n))
            }
            ValueType::Bool => {
                let mut b = false;
                check(OH_PreferencesValue_GetBool(raw, &mut b))?;
                Ok(Value::Bool(b))
            }
            ValueType::String => {
                read_string(|out, len| OH_PreferencesValue_GetString(raw, out, len))
                    .map(Value::String)
            }
            #[cfg(feature = "api-23")]
            ValueType::Int64 => {
                let mut n = 0;
                check(OH_PreferencesValue_GetInt64(raw, &mut n))?;
                Ok(Value::Int64(n))
            }
            #[cfg(feature = "api-23")]
            ValueType::Double => {
                let mut n = 0.0;
                check(OH_PreferencesValue_GetDouble(raw, &mut n))?;
                Ok(Value::Double(n))
            }
            #[cfg(feature = "api-23")]
            ValueType::IntArray => {
                extended::read_array(raw, OH_PreferencesValue_GetIntArray).map(Value::IntArray)
            }
            #[cfg(feature = "api-23")]
            ValueType::BoolArray => {
                extended::read_array(raw, OH_PreferencesValue_GetBoolArray).map(Value::BoolArray)
            }
            #[cfg(feature = "api-23")]
            ValueType::Int64Array => {
                extended::read_array(raw, OH_PreferencesValue_GetInt64Array).map(Value::Int64Array)
            }
            #[cfg(feature = "api-23")]
            ValueType::DoubleArray => extended::read_array(raw, OH_PreferencesValue_GetDoubleArray)
                .map(Value::DoubleArray),
            #[cfg(feature = "api-23")]
            ValueType::Blob => {
                extended::read_array(raw, OH_PreferencesValue_GetBlob).map(Value::Blob)
            }
            #[cfg(feature = "api-23")]
            ValueType::StringArray => {
                let strings = extended::read_array(raw, OH_PreferencesValue_GetStringArray)?;
                let result = strings
                    .iter()
                    .map(|&s| copy_string(s))
                    .collect::<Result<_>>();
                for string in strings {
                    libc::free(string.cast());
                }
                result.map(Value::StringArray)
            }
        }
    }
}
