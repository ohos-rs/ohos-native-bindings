use crate::sys::*;
use ohos_enum_derive::EnumFrom;

/// Storage backends available starting at API 18.
#[cfg(feature = "api-18")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(
    Preferences_StorageType,
    "Preferences_StorageType_PREFERENCES_STORAGE_"
)]
pub enum StorageType {
    Xml,
    Gskv,
    #[fallback]
    Other(u32),
}

/// Native type tags for decoding the payload of a Preferences value.
#[derive(EnumFrom)]
#[config(Preference_ValueType, "Preference_ValueType_PREFERENCE_TYPE_")]
pub(super) enum ValueType {
    Int,
    Bool,
    String,
    #[cfg(feature = "api-23")]
    #[suffix("INT64")]
    Int64,
    #[cfg(feature = "api-23")]
    Double,
    #[cfg(feature = "api-23")]
    IntArray,
    #[cfg(feature = "api-23")]
    BoolArray,
    #[cfg(feature = "api-23")]
    StringArray,
    #[cfg(feature = "api-23")]
    #[suffix("INT64_ARRAY")]
    Int64Array,
    #[cfg(feature = "api-23")]
    DoubleArray,
    #[cfg(feature = "api-23")]
    Blob,
}
