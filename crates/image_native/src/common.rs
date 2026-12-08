use std::{
    ffi::{c_void, CString},
    ptr::NonNull,
};

use napi_sys_ohos::napi_value;

use crate::{
    error::{check_status, ImageNativeError, ImageNativeResult},
    sys,
};

/// Owned wrapper for `Image_String`.
///
/// Always backed by Rust-owned memory (never retains a foreign `malloc` pointer).
pub struct ImageString {
    raw: sys::Image_String,
    _owned: Option<Box<[u8]>>,
}

impl Default for ImageString {
    fn default() -> Self {
        Self::empty()
    }
}

impl ImageString {
    /// Creates an empty string for output parameters.
    pub fn empty() -> Self {
        Self {
            raw: sys::Image_String {
                data: std::ptr::null_mut(),
                size: 0,
            },
            _owned: None,
        }
    }

    /// Creates a string from a Rust `&str`.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(value: &str) -> ImageNativeResult<Self> {
        let owned = CString::new(value).map_err(|_| ImageNativeError {
            code: sys::Image_ErrorCode_IMAGE_BAD_PARAMETER,
        })?;
        let size = owned.as_bytes().len();
        let mut owned = owned.into_bytes_with_nul().into_boxed_slice();
        let data = owned.as_mut_ptr().cast::<std::ffi::c_char>();
        Ok(Self {
            raw: sys::Image_String { data, size },
            _owned: Some(owned),
        })
    }

    /// Copies arbitrary bytes into a Rust-owned, NUL-terminated `ImageString`.
    pub(crate) fn from_copied_bytes(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return Self::empty();
        }
        let mut buf = Vec::with_capacity(bytes.len() + 1);
        buf.extend_from_slice(bytes);
        buf.push(0);
        let mut owned = buf.into_boxed_slice();
        let data = owned.as_mut_ptr().cast::<std::ffi::c_char>();
        Self {
            raw: sys::Image_String {
                data,
                size: bytes.len(),
            },
            _owned: Some(owned),
        }
    }

    /// Returns the wrapped raw string.
    pub fn as_raw(&self) -> sys::Image_String {
        self.raw
    }

    /// Returns the mutable raw pointer used by sys output parameters.
    pub fn as_mut_ptr(&mut self) -> *mut sys::Image_String {
        &mut self.raw
    }

    /// Returns the string contents as UTF-8-lossy text.
    pub fn to_string_lossy(&self) -> Option<String> {
        if self.raw.data.is_null() || self.raw.size == 0 {
            None
        } else {
            let bytes =
                unsafe { std::slice::from_raw_parts(self.raw.data.cast::<u8>(), self.raw.size) };
            Some(String::from_utf8_lossy(bytes).into_owned())
        }
    }
}

impl std::str::FromStr for ImageString {
    type Err = ImageNativeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str(s)
    }
}

/// Calls a native getter whose output `Image_String.data` is freshly heap-allocated
/// for the caller to release with `free()`, copies the bytes into a Rust-owned
/// `ImageString`, and immediately frees the native buffer once on success.
pub(crate) fn output_string<F>(f: F) -> ImageNativeResult<ImageString>
where
    F: FnOnce(*mut sys::Image_String) -> sys::Image_ErrorCode,
{
    let mut raw = sys::Image_String {
        data: std::ptr::null_mut(),
        size: 0,
    };
    check_status(f(&mut raw))?;
    let copied = if raw.data.is_null() || raw.size == 0 {
        ImageString::empty()
    } else {
        let bytes = unsafe { std::slice::from_raw_parts(raw.data.cast::<u8>(), raw.size) };
        ImageString::from_copied_bytes(bytes)
    };
    if !raw.data.is_null() {
        unsafe { libc::free(raw.data.cast()) };
    }
    Ok(copied)
}

/// Calls a native getter whose output `Image_String.data` is borrowed from a
/// parent native object (such as `OH_ImageSourceInfo_GetMimeType`, whose buffer
/// is owned and freed by `OH_ImageSourceInfo_Release`) and immediately copies
/// the bytes into a Rust-owned `ImageString`.
///
/// The borrowed pointer is never passed to `libc::free`, and the returned
/// `ImageString` stays valid even after the parent object is dropped.
#[cfg(any(feature = "api-20", test))]
pub(crate) fn borrowed_output_string<F>(f: F) -> ImageNativeResult<ImageString>
where
    F: FnOnce(*mut sys::Image_String) -> sys::Image_ErrorCode,
{
    let mut raw = sys::Image_String {
        data: std::ptr::null_mut(),
        size: 0,
    };
    check_status(f(&mut raw))?;
    if raw.data.is_null() || raw.size == 0 {
        Ok(ImageString::empty())
    } else {
        let bytes = unsafe { std::slice::from_raw_parts(raw.data.cast::<u8>(), raw.size) };
        Ok(ImageString::from_copied_bytes(bytes))
    }
}

pub(crate) fn non_null<T>(
    raw: *mut T,
    code: sys::Image_ErrorCode,
) -> ImageNativeResult<NonNull<T>> {
    NonNull::new(raw).ok_or(ImageNativeError { code })
}

pub(crate) fn maybe_non_null<T>(raw: *mut T) -> Option<NonNull<T>> {
    NonNull::new(raw)
}

/// Copies a native-owned array of `Image_MimeType` values into Rust strings.
///
/// Both `OH_ImageSourceNative_GetSupportedFormats` and
/// `OH_ImagePackerNative_GetSupportedFormats` return pointers to process-wide
/// static caches managed by ImageKit (`IMAGE_SOURCE_SUPPORTED_FORMATS` and
/// `IMAGE_PACKER_SUPPORTED_FORMATS`). Neither the array nor its element buffers
/// may be freed by callers.
#[cfg(any(feature = "api-20", test))]
pub(crate) fn collect_mime_types(ptr: *mut sys::Image_MimeType, length: usize) -> Vec<String> {
    if ptr.is_null() || length == 0 {
        return Vec::new();
    }
    let values = unsafe { std::slice::from_raw_parts(ptr, length) };
    let mut result = Vec::with_capacity(length);
    for value in values {
        if !value.data.is_null() && value.size > 0 {
            let bytes = unsafe { std::slice::from_raw_parts(value.data.cast::<u8>(), value.size) };
            result.push(String::from_utf8_lossy(bytes).into_owned());
        } else {
            result.push(String::new());
        }
    }
    result
}

/// Borrowed handle for `OH_NativeBuffer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeBufferHandle {
    raw: NonNull<ohos_native_buffer_sys::OH_NativeBuffer>,
}

impl NativeBufferHandle {
    /// Creates a handle from a raw native-buffer pointer.
    pub fn from_raw(raw: *mut ohos_native_buffer_sys::OH_NativeBuffer) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self { raw })
    }

    /// Returns the wrapped raw pointer.
    pub fn as_raw(&self) -> *mut ohos_native_buffer_sys::OH_NativeBuffer {
        self.raw.as_ptr()
    }
}

/// Borrowed handle for `OH_NativeColorSpaceManager`.
#[cfg(feature = "api-13")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeColorSpaceManagerHandle {
    raw: NonNull<sys::OH_NativeColorSpaceManager>,
}

#[cfg(feature = "api-13")]
impl NativeColorSpaceManagerHandle {
    /// Creates a handle from a raw color-space pointer.
    pub fn from_raw(raw: *mut sys::OH_NativeColorSpaceManager) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self { raw })
    }

    /// Returns the wrapped raw pointer.
    pub fn as_raw(&self) -> *mut sys::OH_NativeColorSpaceManager {
        self.raw.as_ptr()
    }
}

/// Borrowed non-null handle for native pixel-map objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelMapNativeHandle {
    raw: NonNull<c_void>,
}

impl PixelMapNativeHandle {
    /// Creates a handle from a raw native pixel-map pointer.
    pub fn from_raw(raw: *mut sys::OH_PixelmapNative) -> Option<Self> {
        NonNull::new(raw.cast()).map(|raw| Self { raw })
    }

    /// Creates a handle from an erased raw pointer.
    pub fn from_erased_raw(raw: *mut c_void) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self { raw })
    }

    /// Returns the wrapped raw pointer as `c_void`.
    pub fn as_raw(&self) -> *mut c_void {
        self.raw.as_ptr()
    }
}

pub(crate) fn napi_value_or_error(raw: napi_value) -> ImageNativeResult<napi_value> {
    if raw.is_null() {
        Err(ImageNativeError {
            code: sys::Image_ErrorCode_IMAGE_BAD_PARAMETER,
        })
    } else {
        Ok(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_output_string_copies_without_freeing_source() {
        let mut backing = *b"image/png";
        let copied = borrowed_output_string(|out| {
            unsafe {
                (*out).data = backing.as_mut_ptr().cast();
                (*out).size = backing.len();
            }
            sys::Image_ErrorCode_IMAGE_SUCCESS
        })
        .expect("borrowed_output_string should succeed");

        // Overwrite the non-malloc stack buffer to ensure the returned
        // ImageString owns an independent copy and dropping it never calls free().
        backing.fill(b'X');

        assert_eq!(copied.to_string_lossy().as_deref(), Some("image/png"));
        let raw = copied.as_raw();
        assert_eq!(raw.size, 9);
        assert_eq!(unsafe { *raw.data.add(raw.size) }, 0);
    }

    #[test]
    fn collect_mime_types_reads_static_cache_without_freeing() {
        let mut png = *b"image/png";
        let mut jpeg = *b"image/jpeg";
        let mut entries = [
            sys::Image_MimeType {
                data: png.as_mut_ptr().cast(),
                size: png.len(),
            },
            sys::Image_MimeType {
                data: jpeg.as_mut_ptr().cast(),
                size: jpeg.len(),
            },
            sys::Image_MimeType {
                data: std::ptr::null_mut(),
                size: 0,
            },
        ];

        // Calling twice against stack-resident entries verifies neither the
        // outer array nor the per-entry string buffers are passed to libc::free.
        let first = collect_mime_types(entries.as_mut_ptr(), entries.len());
        let second = collect_mime_types(entries.as_mut_ptr(), entries.len());
        assert_eq!(first, vec!["image/png", "image/jpeg", ""]);
        assert_eq!(second, first);
    }

    #[test]
    fn output_string_copies_and_frees_malloc_buffer_immediately() {
        let mut allocated: *mut std::ffi::c_char = std::ptr::null_mut();
        let result = output_string(|out| {
            let src = b"image/webp";
            let ptr = unsafe { libc::malloc(src.len()) }.cast::<u8>();
            assert!(!ptr.is_null());
            allocated = ptr.cast();
            unsafe {
                std::ptr::copy_nonoverlapping(src.as_ptr(), ptr, src.len());
                (*out).data = ptr.cast();
                (*out).size = src.len();
            }
            sys::Image_ErrorCode_IMAGE_SUCCESS
        })
        .expect("output_string should succeed");

        assert_eq!(result.to_string_lossy().as_deref(), Some("image/webp"));
        assert_ne!(result.as_raw().data, allocated);
    }

    #[test]
    fn output_string_does_not_free_on_error() {
        let mut backing = *b"err";
        let err = output_string(|out| {
            unsafe {
                (*out).data = backing.as_mut_ptr().cast();
                (*out).size = backing.len();
            }
            sys::Image_ErrorCode_IMAGE_BAD_PARAMETER
        });
        assert!(err.is_err());
    }
}
