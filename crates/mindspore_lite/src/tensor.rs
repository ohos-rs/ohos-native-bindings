use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::fmt;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;

use ohos_mindspore_lite_sys as sys;

use crate::status::{check_status, to_cstring, MindSporeError, Result};
use crate::types::{DataType, Format};

/// Maximum tensor rank supported by MindSpore Lite's `lite::Tensor` (`MAX_SHAPE_SIZE`).
const MAX_TENSOR_SHAPE_RANK: usize = 8;

fn validate_tensor_shape(shape: &[i64]) -> Result<()> {
    if shape.len() > MAX_TENSOR_SHAPE_RANK {
        return Err(MindSporeError::InvalidArgument(
            "tensor shape rank exceeds MindSpore Lite limit (8)",
        ));
    }
    for &dim in shape {
        if dim < -1 || dim > i64::from(i32::MAX) {
            return Err(MindSporeError::InvalidArgument(
                "tensor shape dimension must be in -1..=i32::MAX",
            ));
        }
    }
    Ok(())
}

/// Owns a heap byte buffer via raw parts so moving the struct never retags or
/// invalidates raw pointers exposed to MindSpore Lite.
pub(crate) struct OwnedUserBuffer {
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

// SAFETY: `OwnedUserBuffer` uniquely owns its heap allocation just like `Vec<u8>`.
unsafe impl Send for OwnedUserBuffer {}

impl OwnedUserBuffer {
    pub(crate) fn from_vec(data: Vec<u8>) -> Option<Self> {
        if data.is_empty() {
            return None;
        }
        let mut data = ManuallyDrop::new(data);
        Some(Self {
            ptr: data.as_mut_ptr(),
            len: data.len(),
            cap: data.capacity(),
        })
    }

    pub(crate) fn as_mut_ptr(&self) -> *mut c_void {
        self.ptr.cast::<c_void>()
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }
}

impl Drop for OwnedUserBuffer {
    fn drop(&mut self) {
        // SAFETY: `(ptr, len, cap)` came directly from a `Vec<u8>` via `ManuallyDrop`
        // and is freed once here strictly after the native tensor no longer references it.
        unsafe {
            drop(Vec::from_raw_parts(self.ptr, self.len, self.cap));
        }
    }
}

#[derive(Default)]
pub(crate) struct UserBufferStore {
    buffers: Vec<(usize, OwnedUserBuffer)>,
}

impl UserBufferStore {
    pub(crate) fn insert(&mut self, handle: sys::OH_AI_TensorHandle, data: OwnedUserBuffer) {
        let key = handle as usize;
        if let Some((_, slot)) = self.buffers.iter_mut().find(|(k, _)| *k == key) {
            *slot = data;
        } else {
            self.buffers.push((key, data));
        }
    }

    pub(crate) fn remove(&mut self, handle: sys::OH_AI_TensorHandle) {
        let key = handle as usize;
        if let Some(idx) = self.buffers.iter().position(|(k, _)| *k == key) {
            self.buffers.swap_remove(idx);
        }
    }

    /// Detaches all user-owned buffers from their native input tensors before dropping them.
    ///
    /// `OH_AI_ModelResize` calls `lite::Tensor::FreeData()`, which does not clear `data_`
    /// for non-owned user buffers when `init_ref_count_ != 1`. Resetting `data_` to null
    /// ensures resized tensors never expose an out-of-bounds slice over a smaller old buffer.
    pub(crate) unsafe fn detach_and_clear(&mut self) {
        for (handle, _) in &self.buffers {
            let raw = *handle as sys::OH_AI_TensorHandle;
            // SAFETY: each handle belongs to the owning `Model` and currently holds a
            // non-owned buffer from `self.buffers` with `allocator == null`.
            unsafe { sys::OH_AI_TensorSetData(raw, std::ptr::null_mut()) };
        }
        self.buffers.clear();
    }
}

unsafe fn tensor_name<'a>(raw: NonNull<c_void>) -> Option<&'a str> {
    // SAFETY: caller ensures `raw` is a live `OH_AI_TensorHandle` for `'a`.
    let ptr = unsafe { sys::OH_AI_TensorGetName(raw.as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        // SAFETY: `ptr` is a valid NUL-terminated string owned by the tensor for `'a`.
        unsafe { CStr::from_ptr(ptr) }.to_str().ok()
    }
}

unsafe fn tensor_set_name(raw: NonNull<c_void>, name: &str) -> Result<()> {
    let c_name = to_cstring(name)?;
    // SAFETY: `raw` and `c_name` are valid.
    unsafe { sys::OH_AI_TensorSetName(raw.as_ptr(), c_name.as_ptr()) };
    Ok(())
}

unsafe fn tensor_data_type(raw: NonNull<c_void>) -> DataType {
    // SAFETY: `raw` is a valid tensor handle.
    DataType::from(unsafe { sys::OH_AI_TensorGetDataType(raw.as_ptr()) })
}

unsafe fn tensor_set_data_type(raw: NonNull<c_void>, data_type: DataType) -> Result<()> {
    // SAFETY: caller holds exclusive `&mut` access to `raw`.
    let has_data = !unsafe { sys::OH_AI_TensorGetData(raw.as_ptr()) }.is_null();
    if has_data {
        let old_type = unsafe { tensor_data_type(raw) };
        let old_size = unsafe { tensor_data_size(raw) };
        unsafe { sys::OH_AI_TensorSetDataType(raw.as_ptr(), data_type.into()) };
        let new_size = unsafe { tensor_data_size(raw) };
        if new_size > old_size {
            unsafe { sys::OH_AI_TensorSetDataType(raw.as_ptr(), old_type.into()) };
            return Err(MindSporeError::InvalidArgument(
                "cannot grow tensor data type beyond its existing data buffer",
            ));
        }
    } else {
        unsafe { sys::OH_AI_TensorSetDataType(raw.as_ptr(), data_type.into()) };
    }
    Ok(())
}

unsafe fn tensor_shape(raw: NonNull<c_void>) -> Vec<i64> {
    let mut shape_num = 0usize;
    // SAFETY: `raw` is valid and `shape_num` is a valid out-pointer.
    let ptr = unsafe { sys::OH_AI_TensorGetShape(raw.as_ptr(), &mut shape_num) };
    if ptr.is_null() || shape_num == 0 {
        Vec::new()
    } else {
        // SAFETY: `ptr` is valid for `shape_num` `i64` elements immediately after the call.
        // We copy into an owned `Vec` because MindSpore's `LiteTensorImpl::Shape()` mutates
        // an internal `mutable` cache vector on every call.
        unsafe { std::slice::from_raw_parts(ptr, shape_num) }.to_vec()
    }
}

unsafe fn tensor_set_shape(raw: NonNull<c_void>, shape: &[i64]) -> Result<()> {
    validate_tensor_shape(shape)?;
    // SAFETY: caller holds exclusive `&mut` access to `raw`.
    let has_data = !unsafe { sys::OH_AI_TensorGetData(raw.as_ptr()) }.is_null();
    if has_data {
        let old_shape = unsafe { tensor_shape(raw) };
        let old_size = unsafe { tensor_data_size(raw) };
        // SAFETY: `shape.as_ptr()` is always non-null and valid for `shape.len()` elements.
        unsafe { sys::OH_AI_TensorSetShape(raw.as_ptr(), shape.as_ptr(), shape.len()) };
        let new_size = unsafe { tensor_data_size(raw) };
        if new_size > old_size {
            unsafe {
                sys::OH_AI_TensorSetShape(raw.as_ptr(), old_shape.as_ptr(), old_shape.len());
            }
            return Err(MindSporeError::InvalidArgument(
                "cannot grow tensor shape beyond its existing data buffer",
            ));
        }
    } else {
        // SAFETY: `shape.as_ptr()` is always non-null and valid for `shape.len()` elements.
        unsafe { sys::OH_AI_TensorSetShape(raw.as_ptr(), shape.as_ptr(), shape.len()) };
    }
    Ok(())
}

unsafe fn tensor_format(raw: NonNull<c_void>) -> Format {
    // SAFETY: `raw` is a valid tensor handle.
    Format::from(unsafe { sys::OH_AI_TensorGetFormat(raw.as_ptr()) })
}

unsafe fn tensor_set_format(raw: NonNull<c_void>, format: Format) -> Result<()> {
    // SAFETY: caller holds exclusive `&mut` access to `raw`.
    let has_data = !unsafe { sys::OH_AI_TensorGetData(raw.as_ptr()) }.is_null();
    if has_data {
        let old_format = unsafe { tensor_format(raw) };
        let old_size = unsafe { tensor_data_size(raw) };
        unsafe { sys::OH_AI_TensorSetFormat(raw.as_ptr(), format.into()) };
        let new_size = unsafe { tensor_data_size(raw) };
        if new_size > old_size {
            unsafe { sys::OH_AI_TensorSetFormat(raw.as_ptr(), old_format.into()) };
            return Err(MindSporeError::InvalidArgument(
                "cannot grow tensor format beyond its existing data buffer",
            ));
        }
    } else {
        unsafe { sys::OH_AI_TensorSetFormat(raw.as_ptr(), format.into()) };
    }
    Ok(())
}

unsafe fn tensor_element_num(raw: NonNull<c_void>) -> i64 {
    // SAFETY: `raw` is a valid tensor handle.
    unsafe { sys::OH_AI_TensorGetElementNum(raw.as_ptr()) }
}

unsafe fn tensor_data_size(raw: NonNull<c_void>) -> usize {
    // SAFETY: `raw` is a valid tensor handle.
    unsafe { sys::OH_AI_TensorGetDataSize(raw.as_ptr()) }
}

unsafe fn tensor_data<'a>(raw: NonNull<c_void>) -> Option<&'a [u8]> {
    // SAFETY: `raw` is a valid tensor handle for `'a`.
    let ptr = unsafe { sys::OH_AI_TensorGetData(raw.as_ptr()) };
    if ptr.is_null() {
        return None;
    }
    // SAFETY: `raw` is valid.
    let size = unsafe { tensor_data_size(raw) };
    if size == 0 {
        Some(&[])
    } else {
        // SAFETY: `ptr` points to at least `size` readable bytes for `'a`.
        Some(unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), size) })
    }
}

unsafe fn tensor_mutable_data<'a>(raw: NonNull<c_void>) -> Result<&'a mut [u8]> {
    // SAFETY: caller holds exclusive `&mut` access to the tensor for `'a`.
    let ptr = unsafe { sys::OH_AI_TensorGetMutableData(raw.as_ptr()) };
    if ptr.is_null() {
        return Err(MindSporeError::NullPointer("OH_AI_TensorGetMutableData"));
    }
    // SAFETY: `raw` is valid.
    let size = unsafe { tensor_data_size(raw) };
    if size == 0 {
        Ok(&mut [])
    } else {
        // SAFETY: `ptr` points to at least `size` exclusively mutable bytes for `'a`.
        Ok(unsafe { std::slice::from_raw_parts_mut(ptr.cast::<u8>(), size) })
    }
}

unsafe fn tensor_copy_from_slice(raw: NonNull<c_void>, src: &[u8]) -> Result<()> {
    // SAFETY: caller holds exclusive `&mut` access to `raw`.
    let dst = unsafe { tensor_mutable_data(raw) }?;
    if dst.len() != src.len() {
        return Err(MindSporeError::InvalidArgument(
            "source byte length does not match tensor data size",
        ));
    }
    dst.copy_from_slice(src);
    Ok(())
}

unsafe fn tensor_clone(raw: NonNull<c_void>) -> Result<Tensor> {
    // SAFETY: `raw` is a valid tensor handle.
    let cloned = NonNull::new(unsafe { sys::OH_AI_TensorClone(raw.as_ptr()) })
        .ok_or(MindSporeError::NullPointer("OH_AI_TensorClone"))?;
    Ok(Tensor {
        raw: cloned,
        user_data: None,
        _not_sync: PhantomData,
    })
}

unsafe fn tensor_set_user_data_raw(
    raw: NonNull<c_void>,
    data: *mut c_void,
    data_size: usize,
) -> Result<()> {
    // SAFETY: caller guarantees `data` remains valid for the lifetime of the tensor.
    let status = unsafe { sys::OH_AI_TensorSetUserData(raw.as_ptr(), data, data_size) };
    check_status(status)
}

unsafe fn tensor_set_data_raw(raw: NonNull<c_void>, data: *mut c_void) {
    // SAFETY: caller guarantees `data` is either null or an owned buffer compatible with
    // MindSpore Lite's allocator (`free` / `allocator->Free`) because `OH_AI_TensorSetData`
    // sets `own_data = true`.
    unsafe { sys::OH_AI_TensorSetData(raw.as_ptr(), data) };
}

/// Owned MindSpore Lite tensor (`OH_AI_TensorHandle`).
///
/// Created with [`Tensor::new`], [`Tensor::from_vec`], or cloned from an existing
/// tensor. Automatically destroys the native handle on drop before releasing any
/// owned user buffer attached via [`Tensor::from_vec`] or [`Tensor::set_user_data`].
pub struct Tensor {
    raw: NonNull<c_void>,
    // Destroyed strictly AFTER `OH_AI_TensorDestroy` via drop order.
    user_data: Option<OwnedUserBuffer>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `Tensor` (and any owned user buffer) can be moved
// to another thread, while `!Sync` prevents concurrent unsynchronized access.
unsafe impl Send for Tensor {}

impl fmt::Debug for Tensor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tensor").field("raw", &self.raw).finish()
    }
}

impl Tensor {
    /// Creates a new tensor without an initially allocated backing buffer (`OH_AI_TensorCreate`).
    ///
    /// Populate data afterwards via [`Tensor::copy_from_slice`], [`Tensor::mutable_data`],
    /// or [`Tensor::set_user_data`]. To initialize directly from an owned byte buffer
    /// without copying, use [`Tensor::from_vec`].
    pub fn new(name: &str, data_type: DataType, shape: &[i64]) -> Result<Self> {
        let c_name = to_cstring(name)?;
        validate_tensor_shape(shape)?;
        // SAFETY: `c_name` is NUL-terminated and `shape.as_ptr()` is always non-null and
        // valid for `shape.len()` elements (including empty 0-D scalar shapes).
        let raw = NonNull::new(unsafe {
            sys::OH_AI_TensorCreate(
                c_name.as_ptr(),
                data_type.into(),
                shape.as_ptr(),
                shape.len(),
                std::ptr::null(),
                0,
            )
        })
        .ok_or(MindSporeError::NullPointer("OH_AI_TensorCreate"))?;
        Ok(Self {
            raw,
            user_data: None,
            _not_sync: PhantomData,
        })
    }

    /// Creates a new tensor backed directly by an owned `Vec<u8>` (`OH_AI_TensorCreate`).
    ///
    /// `OH_AI_TensorCreate` retains the data pointer without copying (`own_data = false`).
    /// Ownership of `data` moves into `Tensor` and is released strictly after
    /// `OH_AI_TensorDestroy`.
    pub fn from_vec(name: &str, data_type: DataType, shape: &[i64], data: Vec<u8>) -> Result<Self> {
        let c_name = to_cstring(name)?;
        validate_tensor_shape(shape)?;
        let Some(owned) = OwnedUserBuffer::from_vec(data) else {
            let tensor = Self::new(name, data_type, shape)?;
            if tensor.data_size() != 0 {
                return Err(MindSporeError::InvalidArgument(
                    "data byte length does not match tensor data size",
                ));
            }
            return Ok(tensor);
        };
        // SAFETY: `c_name` and `shape` are valid for the create call, and `owned` stays
        // alive inside the returned `Tensor` until strictly after `OH_AI_TensorDestroy`.
        let raw = NonNull::new(unsafe {
            sys::OH_AI_TensorCreate(
                c_name.as_ptr(),
                data_type.into(),
                shape.as_ptr(),
                shape.len(),
                owned.as_mut_ptr().cast_const(),
                owned.len(),
            )
        })
        .ok_or(MindSporeError::NullPointer("OH_AI_TensorCreate"))?;
        Ok(Self {
            raw,
            user_data: Some(owned),
            _not_sync: PhantomData,
        })
    }

    /// Deep-clones this tensor (`OH_AI_TensorClone`).
    ///
    /// Note: OpenHarmony's `OH_AI_TensorClone` appends `"_duplicate"` to the cloned
    /// tensor's name.
    pub fn try_clone(&self) -> Result<Self> {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_clone(self.raw) }
    }

    /// Returns a borrowed immutable view of this tensor.
    pub fn as_ref(&self) -> TensorRef<'_> {
        TensorRef {
            raw: self.raw,
            _owner: PhantomData,
        }
    }

    /// Returns the tensor name (`OH_AI_TensorGetName`).
    pub fn name(&self) -> Option<&str> {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_name(self.raw) }
    }

    /// Sets the tensor name (`OH_AI_TensorSetName`).
    pub fn set_name(&mut self, name: &str) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_name(self.raw, name) }
    }

    /// Returns the tensor data type (`OH_AI_TensorGetDataType`).
    pub fn data_type(&self) -> DataType {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_data_type(self.raw) }
    }

    /// Sets the tensor data type (`OH_AI_TensorSetDataType`).
    ///
    /// Returns [`MindSporeError::InvalidArgument`] if a backing buffer is already
    /// allocated/bound and the new data type would require more bytes than the
    /// existing buffer holds.
    pub fn set_data_type(&mut self, data_type: DataType) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_data_type(self.raw, data_type) }
    }

    /// Returns a copy of the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> Vec<i64> {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_shape(self.raw) }
    }

    /// Sets the tensor shape dimensions (`OH_AI_TensorSetShape`).
    ///
    /// Validates MindSpore Lite rank/dimension bounds and refuses to grow the tensor's
    /// byte size beyond an already allocated/bound backing buffer.
    pub fn set_shape(&mut self, shape: &[i64]) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_shape(self.raw, shape) }
    }

    /// Returns the tensor memory layout format (`OH_AI_TensorGetFormat`).
    pub fn format(&self) -> Format {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_format(self.raw) }
    }

    /// Sets the tensor memory layout format (`OH_AI_TensorSetFormat`).
    ///
    /// Refuses to grow the tensor's byte size beyond an already allocated/bound buffer.
    pub fn set_format(&mut self, format: Format) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_format(self.raw, format) }
    }

    /// Returns the total element count (`OH_AI_TensorGetElementNum`).
    pub fn element_num(&self) -> i64 {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_element_num(self.raw) }
    }

    /// Returns the byte length of tensor data (`OH_AI_TensorGetDataSize`).
    pub fn data_size(&self) -> usize {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_data_size(self.raw) }
    }

    /// Returns an immutable byte slice if tensor data is currently allocated (`OH_AI_TensorGetData`).
    pub fn data(&self) -> Option<&[u8]> {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_data(self.raw) }
    }

    /// Returns a mutable byte slice to the tensor data, allocating internal storage if empty (`OH_AI_TensorGetMutableData`).
    pub fn mutable_data(&mut self) -> Result<&mut [u8]> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_mutable_data(self.raw) }
    }

    /// Copies `src` into the tensor's mutable data buffer after verifying exact byte length.
    pub fn copy_from_slice(&mut self, src: &[u8]) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_copy_from_slice(self.raw, src) }
    }

    /// Binds a user-owned byte buffer as this tensor's backing storage (`OH_AI_TensorSetUserData`).
    ///
    /// Ownership of `data` is retained by `Tensor` and released strictly after
    /// `OH_AI_TensorDestroy`, guaranteeing the native pointer never dangles.
    /// Avoid calling this after [`Tensor::mutable_data`] on a standalone tensor, as
    /// MindSpore Lite's `OH_AI_TensorSetUserData` does not free previously internally
    /// allocated storage.
    pub fn set_user_data(&mut self, data: Vec<u8>) -> Result<()> {
        if data.len() != self.data_size() {
            return Err(MindSporeError::InvalidArgument(
                "user data byte length does not match tensor data size",
            ));
        }
        let owned = OwnedUserBuffer::from_vec(data);
        let (ptr, len) = match &owned {
            Some(buf) => (buf.as_mut_ptr(), buf.len()),
            None => (std::ptr::null_mut(), 0),
        };
        // SAFETY: `self.raw` is uniquely borrowed and `owned` stays alive until after drop.
        unsafe { tensor_set_user_data_raw(self.raw, ptr, len) }?;
        self.user_data = owned;
        Ok(())
    }

    /// Binds an external raw pointer as user data (`OH_AI_TensorSetUserData`).
    ///
    /// # Safety
    /// The caller must ensure `data` points to at least `data_size` valid bytes (matching
    /// `self.data_size()`) and outlives this tensor (or until replaced).
    pub unsafe fn set_user_data_raw(&mut self, data: *mut c_void, data_size: usize) -> Result<()> {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_user_data_raw(self.raw, data, data_size) }?;
        self.user_data = None;
        Ok(())
    }

    /// Transfers ownership of a raw data buffer to this tensor (`OH_AI_TensorSetData`).
    ///
    /// # Safety
    /// OpenHarmony's `OH_AI_TensorSetData` marks the tensor as owning the buffer
    /// (`own_data = true`), so MindSpore Lite will release non-null pointers via C
    /// `free()` (or the tensor's allocator) when destroyed. `data` must therefore be
    /// either null or a valid, unfreed allocation from C `malloc` (or this tensor's
    /// allocator) covering at least `self.data_size()` bytes, and the caller must not
    /// free it afterwards.
    pub unsafe fn set_data_raw(&mut self, data: *mut c_void) {
        // SAFETY: caller upholds the ownership and allocator contract.
        unsafe { tensor_set_data_raw(self.raw, data) };
        self.user_data = None;
    }

    /// Returns the raw `OH_AI_TensorHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_TensorHandle {
        self.raw.as_ptr()
    }
}

impl Drop for Tensor {
    fn drop(&mut self) {
        let mut raw = self.raw.as_ptr();
        // SAFETY: `raw` is uniquely owned by `self` and destroyed before `self.user_data` drops.
        unsafe { sys::OH_AI_TensorDestroy(&mut raw) };
    }
}

/// Immutable borrowed tensor handle owned by a [`Model`](crate::Model) or [`Tensor`].
///
/// `!Send` and `!Sync` to match the borrowing rules of the owning `Model`.
#[derive(Clone, Copy)]
pub struct TensorRef<'a> {
    raw: NonNull<c_void>,
    _owner: PhantomData<(*const c_void, &'a ())>,
}

impl fmt::Debug for TensorRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TensorRef").field("raw", &self.raw).finish()
    }
}

impl<'a> TensorRef<'a> {
    pub(crate) unsafe fn from_raw(raw: NonNull<c_void>) -> Self {
        Self {
            raw,
            _owner: PhantomData,
        }
    }

    /// Deep-clones this tensor into an owned [`Tensor`] (`OH_AI_TensorClone`).
    ///
    /// Note: OpenHarmony's `OH_AI_TensorClone` appends `"_duplicate"` to the cloned
    /// tensor's name.
    pub fn try_clone(&self) -> Result<Tensor> {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_clone(self.raw) }
    }

    /// Returns the tensor name (`OH_AI_TensorGetName`).
    pub fn name(&self) -> Option<&'a str> {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_name(self.raw) }
    }

    /// Returns the tensor data type (`OH_AI_TensorGetDataType`).
    pub fn data_type(&self) -> DataType {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_data_type(self.raw) }
    }

    /// Returns a copy of the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> Vec<i64> {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_shape(self.raw) }
    }

    /// Returns the tensor memory layout format (`OH_AI_TensorGetFormat`).
    pub fn format(&self) -> Format {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_format(self.raw) }
    }

    /// Returns the total element count (`OH_AI_TensorGetElementNum`).
    pub fn element_num(&self) -> i64 {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_element_num(self.raw) }
    }

    /// Returns the byte length of tensor data (`OH_AI_TensorGetDataSize`).
    pub fn data_size(&self) -> usize {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_data_size(self.raw) }
    }

    /// Returns an immutable byte slice if tensor data is allocated (`OH_AI_TensorGetData`).
    pub fn data(&self) -> Option<&'a [u8]> {
        // SAFETY: `self.raw` is valid for `'a`.
        unsafe { tensor_data(self.raw) }
    }

    /// Returns the raw `OH_AI_TensorHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_TensorHandle {
        self.raw.as_ptr()
    }
}

/// Mutable borrowed input tensor handle owned by a [`Model`](crate::Model).
///
/// Used to inspect and populate model input buffers before inference. To change
/// model input shapes, use [`Model::resize`](crate::Model::resize) instead of
/// mutating tensor metadata out-of-band.
pub struct TensorMut<'a> {
    raw: NonNull<c_void>,
    user_buffers: &'a mut UserBufferStore,
    _not_send_sync: PhantomData<*const c_void>,
}

impl fmt::Debug for TensorMut<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TensorMut").field("raw", &self.raw).finish()
    }
}

impl<'a> TensorMut<'a> {
    pub(crate) unsafe fn from_raw(
        raw: NonNull<c_void>,
        user_buffers: &'a mut UserBufferStore,
    ) -> Self {
        Self {
            raw,
            user_buffers,
            _not_send_sync: PhantomData,
        }
    }

    /// Returns an immutable view tied to this borrow.
    pub fn as_ref(&self) -> TensorRef<'_> {
        TensorRef {
            raw: self.raw,
            _owner: PhantomData,
        }
    }

    /// Deep-clones this tensor into an owned [`Tensor`] (`OH_AI_TensorClone`).
    ///
    /// Note: OpenHarmony's `OH_AI_TensorClone` appends `"_duplicate"` to the cloned
    /// tensor's name.
    pub fn try_clone(&self) -> Result<Tensor> {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_clone(self.raw) }
    }

    /// Returns the tensor name (`OH_AI_TensorGetName`).
    pub fn name(&self) -> Option<&str> {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_name(self.raw) }
    }

    /// Sets the tensor name (`OH_AI_TensorSetName`).
    pub fn set_name(&mut self, name: &str) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_name(self.raw, name) }
    }

    /// Returns the tensor data type (`OH_AI_TensorGetDataType`).
    pub fn data_type(&self) -> DataType {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_data_type(self.raw) }
    }

    /// Returns a copy of the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> Vec<i64> {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_shape(self.raw) }
    }

    /// Returns the tensor memory layout format (`OH_AI_TensorGetFormat`).
    pub fn format(&self) -> Format {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_format(self.raw) }
    }

    /// Sets the tensor memory layout format (`OH_AI_TensorSetFormat`).
    ///
    /// Refuses to grow the tensor's byte size beyond an already allocated/bound buffer.
    pub fn set_format(&mut self, format: Format) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_format(self.raw, format) }
    }

    /// Returns the total element count (`OH_AI_TensorGetElementNum`).
    pub fn element_num(&self) -> i64 {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_element_num(self.raw) }
    }

    /// Returns the byte length of tensor data (`OH_AI_TensorGetDataSize`).
    pub fn data_size(&self) -> usize {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_data_size(self.raw) }
    }

    /// Returns an immutable byte slice if tensor data is allocated (`OH_AI_TensorGetData`).
    pub fn data(&self) -> Option<&[u8]> {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_data(self.raw) }
    }

    /// Returns a mutable byte slice to the tensor data (`OH_AI_TensorGetMutableData`).
    pub fn mutable_data(&mut self) -> Result<&mut [u8]> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_mutable_data(self.raw) }
    }

    /// Copies `src` into the tensor's mutable data buffer after verifying exact byte length.
    pub fn copy_from_slice(&mut self, src: &[u8]) -> Result<()> {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_copy_from_slice(self.raw, src) }
    }

    /// Binds a user-owned byte buffer as this tensor's backing storage (`OH_AI_TensorSetUserData`).
    ///
    /// Ownership of `data` moves into the parent [`Model`](crate::Model), which
    /// drops it strictly after `OH_AI_ModelDestroy` (or after [`Model::resize`](crate::Model::resize)
    /// detaches it).
    pub fn set_user_data(&mut self, data: Vec<u8>) -> Result<()> {
        if data.len() != self.data_size() {
            return Err(MindSporeError::InvalidArgument(
                "user data byte length does not match tensor data size",
            ));
        }
        let owned = OwnedUserBuffer::from_vec(data);
        let (ptr, len) = match &owned {
            Some(buf) => (buf.as_mut_ptr(), buf.len()),
            None => (std::ptr::null_mut(), 0),
        };
        // SAFETY: `self.raw` is valid and `owned` is kept alive by `self.user_buffers`.
        unsafe { tensor_set_user_data_raw(self.raw, ptr, len) }?;
        match owned {
            Some(buf) => self.user_buffers.insert(self.raw.as_ptr(), buf),
            None => self.user_buffers.remove(self.raw.as_ptr()),
        }
        Ok(())
    }

    /// Binds an external raw pointer as user data (`OH_AI_TensorSetUserData`).
    ///
    /// # Safety
    /// The caller must ensure `data` points to at least `data_size` valid bytes (matching
    /// `self.data_size()`) and outlives the owning [`Model`](crate::Model) (or until replaced).
    pub unsafe fn set_user_data_raw(&mut self, data: *mut c_void, data_size: usize) -> Result<()> {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_user_data_raw(self.raw, data, data_size) }?;
        self.user_buffers.remove(self.raw.as_ptr());
        Ok(())
    }

    /// Transfers ownership of a raw data buffer to this tensor (`OH_AI_TensorSetData`).
    ///
    /// # Safety
    /// OpenHarmony's `OH_AI_TensorSetData` marks the tensor as owning the buffer
    /// (`own_data = true`), so MindSpore Lite will release non-null pointers via C
    /// `free()` (or the tensor's allocator) when destroyed. `data` must therefore be
    /// either null or a valid, unfreed allocation from C `malloc` (or this tensor's
    /// allocator) covering at least `self.data_size()` bytes, and the caller must not
    /// free it afterwards.
    pub unsafe fn set_data_raw(&mut self, data: *mut c_void) {
        // SAFETY: caller upholds the ownership and allocator contract.
        unsafe { tensor_set_data_raw(self.raw, data) };
        self.user_buffers.remove(self.raw.as_ptr());
    }

    /// Returns the raw `OH_AI_TensorHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_TensorHandle {
        self.raw.as_ptr()
    }
}

/// Borrowed slice of immutable [`TensorRef`] handles from a [`Model`](crate::Model).
pub struct TensorArray<'a> {
    handles: &'a [sys::OH_AI_TensorHandle],
    _not_send_sync: PhantomData<*const c_void>,
}

impl fmt::Debug for TensorArray<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TensorArray")
            .field("len", &self.handles.len())
            .finish()
    }
}

impl<'a> TensorArray<'a> {
    pub(crate) unsafe fn from_raw(raw: sys::OH_AI_TensorHandleArray) -> Self {
        let handles = if raw.handle_list.is_null() || raw.handle_num == 0 {
            &[]
        } else {
            // SAFETY: `handle_list` points to `handle_num` tensor handles valid for `'a`.
            unsafe { std::slice::from_raw_parts(raw.handle_list, raw.handle_num) }
        };
        Self {
            handles,
            _not_send_sync: PhantomData,
        }
    }

    /// Returns the number of tensors in this array.
    pub const fn len(&self) -> usize {
        self.handles.len()
    }

    /// Returns `true` when the array has no tensors.
    pub const fn is_empty(&self) -> bool {
        self.handles.is_empty()
    }

    /// Returns the tensor at `index`, if present and non-null.
    pub fn get(&self, index: usize) -> Option<TensorRef<'a>> {
        let raw = NonNull::new(*self.handles.get(index)?)?;
        // SAFETY: `raw` is a live handle belonging to the borrowed model for `'a`.
        Some(unsafe { TensorRef::from_raw(raw) })
    }

    /// Iterates over all non-null tensors in this array.
    pub fn iter(&self) -> impl Iterator<Item = TensorRef<'a>> + '_ {
        self.handles
            .iter()
            .filter_map(|&raw| NonNull::new(raw).map(|nn| unsafe { TensorRef::from_raw(nn) }))
    }
}

/// Borrowed mutable view over input tensor handles owned by a [`Model`](crate::Model).
pub struct TensorArrayMut<'a> {
    handles: &'a [sys::OH_AI_TensorHandle],
    user_buffers: &'a mut UserBufferStore,
    _not_send_sync: PhantomData<*const c_void>,
}

impl fmt::Debug for TensorArrayMut<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TensorArrayMut")
            .field("len", &self.handles.len())
            .finish()
    }
}

impl<'a> TensorArrayMut<'a> {
    pub(crate) unsafe fn from_raw(
        raw: sys::OH_AI_TensorHandleArray,
        user_buffers: &'a mut UserBufferStore,
    ) -> Self {
        let handles = if raw.handle_list.is_null() || raw.handle_num == 0 {
            &[]
        } else {
            // SAFETY: `handle_list` points to `handle_num` tensor handles valid for `'a`.
            unsafe { std::slice::from_raw_parts(raw.handle_list, raw.handle_num) }
        };
        Self {
            handles,
            user_buffers,
            _not_send_sync: PhantomData,
        }
    }

    /// Returns the number of tensors in this array.
    pub const fn len(&self) -> usize {
        self.handles.len()
    }

    /// Returns `true` when the array has no tensors.
    pub const fn is_empty(&self) -> bool {
        self.handles.is_empty()
    }

    /// Returns an immutable reference to the tensor at `index`.
    pub fn get(&self, index: usize) -> Option<TensorRef<'_>> {
        let raw = NonNull::new(*self.handles.get(index)?)?;
        // SAFETY: `raw` is a live handle borrowed for the duration of `&self`.
        Some(unsafe { TensorRef::from_raw(raw) })
    }

    /// Returns a mutable reference to the tensor at `index`.
    pub fn get_mut(&mut self, index: usize) -> Option<TensorMut<'_>> {
        let raw = NonNull::new(*self.handles.get(index)?)?;
        // SAFETY: `raw` is exclusively borrowed through `&mut self`.
        Some(unsafe { TensorMut::from_raw(raw, self.user_buffers) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tensor_shape_rank_and_bounds() {
        assert_eq!(validate_tensor_shape(&[]), Ok(()));
        assert_eq!(validate_tensor_shape(&[1, 3, 224, 224]), Ok(()));
        assert_eq!(validate_tensor_shape(&[-1, 0, i64::from(i32::MAX)]), Ok(()));
        assert_eq!(validate_tensor_shape(&[1; 8]), Ok(()));

        assert_eq!(
            validate_tensor_shape(&[1; 9]),
            Err(MindSporeError::InvalidArgument(
                "tensor shape rank exceeds MindSpore Lite limit (8)"
            ))
        );
        assert_eq!(
            validate_tensor_shape(&[-2]),
            Err(MindSporeError::InvalidArgument(
                "tensor shape dimension must be in -1..=i32::MAX"
            ))
        );
        assert_eq!(
            validate_tensor_shape(&[i64::from(i32::MAX) + 1]),
            Err(MindSporeError::InvalidArgument(
                "tensor shape dimension must be in -1..=i32::MAX"
            ))
        );
    }

    #[test]
    fn user_buffer_store_inserts_replaces_and_removes() {
        assert!(OwnedUserBuffer::from_vec(Vec::new()).is_none());

        let mut store = UserBufferStore::default();
        let h1 = std::ptr::dangling_mut::<c_void>();
        let h2 = h1.wrapping_byte_add(8);

        let b1 = OwnedUserBuffer::from_vec(vec![1u8; 4]).unwrap();
        let b2 = OwnedUserBuffer::from_vec(vec![2u8; 8]).unwrap();
        let b3 = OwnedUserBuffer::from_vec(vec![3u8; 16]).unwrap();

        store.insert(h1, b1);
        store.insert(h2, b2);
        assert_eq!(store.buffers.len(), 2);

        store.insert(h1, b3);
        assert_eq!(store.buffers.len(), 2);

        store.remove(h1);
        assert_eq!(store.buffers.len(), 1);
        store.remove(h2);
        assert!(store.buffers.is_empty());
    }
}
