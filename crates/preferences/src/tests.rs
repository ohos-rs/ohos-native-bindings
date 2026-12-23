//! Statically linked substitutes for host tests.
#![allow(non_snake_case)]

use super::*;
use std::cell::Cell;
use std::ffi::{c_char, c_void, CStr};
use std::ptr;

thread_local! {
    static LANGUAGE: std::cell::RefCell<CString> = std::cell::RefCell::default();
    static OPTIONS: Cell<i32> = const { Cell::new(0) };
    static CLOSES: Cell<u32> = const { Cell::new(0) };
    static FREES: Cell<u32> = const { Cell::new(0) };
    static OBSERVER: Cell<(sys::OH_PreferencesDataObserver, *mut c_void)> =
        const { Cell::new((None, ptr::null_mut())) };
}

#[no_mangle]
extern "C" fn OH_PreferencesOption_Create() -> *mut sys::OH_PreferencesOption {
    OPTIONS.set(OPTIONS.get() + 1);
    ptr::dangling_mut()
}

#[no_mangle]
unsafe extern "C" fn OH_PreferencesOption_SetFileName(
    _: *mut sys::OH_PreferencesOption,
    name: *const c_char,
) -> i32 {
    if CStr::from_ptr(name).is_empty() {
        401
    } else {
        0
    }
}

#[no_mangle]
extern "C" fn OH_PreferencesOption_Destroy(_: *mut sys::OH_PreferencesOption) -> i32 {
    OPTIONS.set(OPTIONS.get() - 1);
    0
}

#[no_mangle]
extern "C" fn OH_Preferences_Open(
    _: *mut sys::OH_PreferencesOption,
    _: *mut i32,
) -> *mut sys::OH_Preferences {
    ptr::dangling_mut()
}

#[no_mangle]
extern "C" fn OH_Preferences_Close(_: *mut sys::OH_Preferences) -> i32 {
    CLOSES.set(CLOSES.get() + 1);
    801
}

#[test]
fn releases_options_on_error_and_closes_exactly_once() {
    assert!(matches!(
        Preferences::open(""),
        Err(PreferencesError::Native(401))
    ));
    assert!(matches!(
        Preferences::open("bad\0name"),
        Err(PreferencesError::InteriorNul)
    ));
    let store = Preferences::open("settings").unwrap();
    assert_eq!(OPTIONS.get(), 0);
    assert_eq!(store.close().unwrap_err().code(), Some(801));
    assert_eq!(CLOSES.get(), 1);
    drop(Preferences::open("other").unwrap());
    assert_eq!(CLOSES.get(), 2);
}

#[no_mangle]
unsafe extern "C" fn OH_Preferences_SetString(
    _: *mut sys::OH_Preferences,
    key: *const c_char,
    value: *const c_char,
) -> i32 {
    if CStr::from_ptr(key) != c"lang" {
        return 401;
    }
    LANGUAGE.set(CStr::from_ptr(value).to_owned());
    0
}

#[no_mangle]
unsafe extern "C" fn OH_Preferences_GetString(
    _: *mut sys::OH_Preferences,
    key: *const c_char,
    data: *mut *mut c_char,
    len: *mut u32,
) -> i32 {
    let s = match CStr::from_ptr(key).to_bytes() {
        b"native-error" => return -12345,
        b"null" => return 0,
        b"invalid" => c"\xff".to_owned(),
        b"empty" => CString::default(),
        _ => LANGUAGE.with_borrow(Clone::clone),
    };
    *len = s.to_bytes_with_nul().len() as u32;
    *data = s.into_raw();
    0
}

#[no_mangle]
unsafe extern "C" fn OH_Preferences_FreeString(data: *mut c_char) {
    drop(CString::from_raw(data));
    FREES.set(FREES.get() + 1);
}

#[test]
fn copies_strings_and_frees_invalid_utf8() {
    let store = Preferences::open("settings").unwrap();
    store.set_string("lang", "中文").unwrap();
    assert_eq!(
        store.set_string("lang", "a\0b"),
        Err(PreferencesError::InteriorNul)
    );
    assert_eq!(store.get_string("lang").unwrap(), "中文");
    assert_eq!(store.get_string("empty").unwrap(), "");
    assert_eq!(
        store.get_string("native-error").unwrap_err().code(),
        Some(-12345)
    );
    assert_eq!(PreferencesError::InteriorNul.code(), None);
    assert_eq!(store.get_string("x\0y"), Err(PreferencesError::InteriorNul));
    for key in ["null", "invalid"] {
        assert!(matches!(
            store.get_string(key),
            Err(PreferencesError::InvalidOutput(_))
        ));
    }
    assert_eq!(FREES.get(), 3);
}

#[no_mangle]
extern "C" fn OH_Preferences_RegisterDataObserver(
    _: *mut sys::OH_Preferences,
    context: *mut c_void,
    callback: sys::OH_PreferencesDataObserver,
    _: *mut *const c_char,
    count: u32,
) -> i32 {
    OBSERVER.set((callback, context));
    if count == 0 {
        401
    } else {
        0
    }
}

#[no_mangle]
extern "C" fn OH_Preferences_UnregisterDataObserver(
    _: *mut sys::OH_Preferences,
    context: *mut c_void,
    _: sys::OH_PreferencesDataObserver,
    keys: *mut *const c_char,
    count: u32,
) -> i32 {
    if context == OBSERVER.get().1 && !keys.is_null() && count == 0 {
        0
    } else {
        401
    }
}

#[no_mangle]
extern "C" fn OH_PreferencesPair_GetKey(
    _: *const sys::OH_PreferencesPair,
    _: u32,
) -> *const c_char {
    c"volume".as_ptr()
}

#[no_mangle]
extern "C" fn OH_PreferencesPair_GetPreferencesValue(
    pairs: *const sys::OH_PreferencesPair,
    _: u32,
) -> *const sys::OH_PreferencesValue {
    pairs.cast()
}

#[no_mangle]
unsafe extern "C" fn OH_PreferencesValue_GetValueType(raw: *const sys::OH_PreferencesValue) -> u32 {
    *raw.cast::<u32>()
}

#[no_mangle]
unsafe extern "C" fn OH_PreferencesValue_GetInt(
    _: *const sys::OH_PreferencesValue,
    out: *mut i32,
) -> i32 {
    *out = 42;
    0
}

// Other branches in the value decoder must link even when the test only reads an integer.
macro_rules! unused_getter {
    ($name:ident, $out:ty $(, $len:ty)?) => {
        #[no_mangle]
        extern "C" fn $name(_: *const sys::OH_PreferencesValue, _: *mut $out $(, _: $len)?) -> i32 { 401 }
    };
}
unused_getter!(OH_PreferencesValue_GetBool, bool);
unused_getter!(OH_PreferencesValue_GetString, *mut c_char, *mut u32);

#[test]
fn copies_callback_data_and_ignores_late_notifications() {
    let store = Preferences::open("settings").unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let subscription = store
        .observe(&["volume"], move |changes| tx.send(changes).unwrap())
        .unwrap();
    let (callback, context) = OBSERVER.get();
    let notify = || unsafe {
        let kind = sys::Preference_ValueType_PREFERENCE_TYPE_INT;
        callback.unwrap()(context, ptr::from_ref(&kind).cast(), 1);
    };
    notify();
    assert_eq!(
        rx.try_recv().unwrap().unwrap(),
        vec![("volume".into(), Value::Int(42))]
    );
    subscription.unsubscribe().unwrap();
    let _next = store.observe(&["volume"], |_| {}).unwrap();
    assert_ne!(OBSERVER.get().1, context);
    notify();
    assert!(matches!(
        rx.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Disconnected)
    ));
}

#[test]
fn registration_failure_releases_captures() {
    let store = Preferences::open("settings").unwrap();
    let marker = std::sync::Arc::new(());
    let capture = marker.clone();
    assert!(store
        .observe(&[], move |_| {
            let _ = &capture;
        })
        .is_err());
    assert_eq!(std::sync::Arc::strong_count(&marker), 1);
}

#[cfg(feature = "api-23")]
mod extended {
    use super::*;

    unused_getter!(OH_PreferencesValue_GetInt64, i64);
    unused_getter!(OH_PreferencesValue_GetDouble, f64);
    unused_getter!(OH_PreferencesValue_GetIntArray, *mut i32, *mut u32);
    unused_getter!(OH_PreferencesValue_GetBoolArray, *mut bool, *mut u32);
    unused_getter!(OH_PreferencesValue_GetInt64Array, *mut i64, *mut u32);
    unused_getter!(OH_PreferencesValue_GetDoubleArray, *mut f64, *mut u32);
    unused_getter!(OH_PreferencesValue_GetBlob, *mut u8, *mut u32);

    #[no_mangle]
    extern "C" fn OH_Preferences_UnregisterMultiProcessDataObserver(
        _: *mut sys::OH_Preferences,
        _: *mut c_void,
        _: sys::OH_PreferencesDataObserver,
    ) -> i32 {
        0
    }

    thread_local! {
        static VALUES: Cell<i32> = const { Cell::new(0) };
        static PAIRS: Cell<i32> = const { Cell::new(0) };
    }

    #[no_mangle]
    extern "C" fn OH_PreferencesValue_Create() -> *mut sys::OH_PreferencesValue {
        VALUES.set(VALUES.get() + 1);
        Box::into_raw(Box::new(0u32)).cast()
    }

    #[no_mangle]
    unsafe extern "C" fn OH_PreferencesValue_Destroy(raw: *mut sys::OH_PreferencesValue) {
        drop(Box::from_raw(raw.cast::<u32>()));
        VALUES.set(VALUES.get() - 1);
    }

    #[no_mangle]
    unsafe extern "C" fn OH_Preferences_GetValue(
        _: *mut sys::OH_Preferences,
        key: *const c_char,
        out: *mut *mut sys::OH_PreferencesValue,
    ) -> i32 {
        if (*out).is_null() || CStr::from_ptr(key) != c"names" {
            return 401;
        }
        *(*out).cast::<u32>() = sys::Preference_ValueType_PREFERENCE_TYPE_STRING_ARRAY;
        0
    }

    #[no_mangle]
    unsafe extern "C" fn OH_PreferencesValue_GetStringArray(
        _: *const sys::OH_PreferencesValue,
        out: *mut *mut *mut c_char,
        len: *mut u32,
    ) -> i32 {
        *len = 2;
        *out = libc::malloc(size_of::<[*mut c_char; 2]>()).cast();
        **out = libc::strdup(c"alpha".as_ptr());
        *(*out).add(1) = libc::strdup(c"beta".as_ptr());
        0
    }

    #[test]
    fn preallocates_values_and_copies_string_arrays() {
        let store = Preferences::open("settings").unwrap();
        assert_eq!(
            store.get_value("names").unwrap(),
            Value::StringArray(vec!["alpha".into(), "beta".into()])
        );
        assert_eq!(store.get_value("bad"), Err(PreferencesError::Native(401)));
        assert_eq!(VALUES.get(), 0);
    }

    #[no_mangle]
    unsafe extern "C" fn OH_Preferences_GetAll(
        _: *mut sys::OH_Preferences,
        pairs: *mut *mut sys::OH_PreferencesPair,
        len: *mut u32,
    ) -> i32 {
        PAIRS.set(PAIRS.get() + 1);
        *pairs = Box::into_raw(Box::new(999u32)).cast();
        *len = 1;
        0
    }

    #[no_mangle]
    unsafe extern "C" fn OH_PreferencesPair_Destroy(
        pairs: *mut sys::OH_PreferencesPair,
        count: u32,
    ) {
        PAIRS.set(PAIRS.get() - count as i32);
        drop(Box::from_raw(pairs.cast::<u32>()));
    }

    #[test]
    fn destroys_snapshot_even_if_decoding_fails() {
        let store = Preferences::open("settings").unwrap();
        assert_eq!(
            store.get_all(),
            Err(PreferencesError::UnsupportedValueType(999))
        );
        assert_eq!(PAIRS.get(), 0);
    }
}

#[cfg(feature = "api-18")]
#[test]
fn storage_type_round_trips_sdk_values() {
    for (storage, raw) in [
        (
            StorageType::Xml,
            sys::Preferences_StorageType_PREFERENCES_STORAGE_XML,
        ),
        (
            StorageType::Gskv,
            sys::Preferences_StorageType_PREFERENCES_STORAGE_GSKV,
        ),
        (StorageType::Other(999), 999),
    ] {
        assert_eq!(u32::from(storage), raw);
        assert_eq!(StorageType::from(raw), storage);
    }
}
