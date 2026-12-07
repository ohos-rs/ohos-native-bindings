use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::marker::PhantomData;
use std::ptr::NonNull;

use ohos_mindspore_lite_sys as sys;

use crate::status::{check_status, to_cstring, MindSporeError, Result};
use crate::types::{DataType, Format};

#[derive(Default)]
pub(crate) struct UserBufferStore {
    buffers: Vec<(usize, Vec<u8>)>,
}

impl UserBufferStore {
    pub(crate) fn insert(&mut self, handle: sys::OH_AI_TensorHandle, data: Vec<u8>) {
        let key = handle as usize;
        if let Some((_, slot)) = self.buffers.iter_mut().find(|(k, _)| *k == key) {
            *slot = data;
        } else {
            self.buffers.push((key, data));
        }
    }

    pub(crate) fn clear(&mut self) {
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

unsafe fn tensor_set_data_type(raw: NonNull<c_void>, data_type: DataType) {
    // SAFETY: `raw` is a valid tensor handle.
    unsafe { sys::OH_AI_TensorSetDataType(raw.as_ptr(), data_type.into()) };
}

unsafe fn tensor_shape<'a>(raw: NonNull<c_void>) -> &'a [i64] {
    let mut shape_num = 0usize;
    // SAFETY: `raw` is valid and `shape_num` is a valid out-pointer.
    let ptr = unsafe { sys::OH_AI_TensorGetShape(raw.as_ptr(), &mut shape_num) };
    if ptr.is_null() || shape_num == 0 {
        &[]
    } else {
        // SAFETY: returned slice is owned by the tensor and valid for `'a`.
        unsafe { std::slice::from_raw_parts(ptr, shape_num) }
    }
}

unsafe fn tensor_set_shape(raw: NonNull<c_void>, shape: &[i64]) {
    let ptr = if shape.is_empty() {
        std::ptr::null()
    } else {
        shape.as_ptr()
    };
    // SAFETY: `raw` is valid and `ptr` points to `shape.len()` elements when non-null.
    unsafe { sys::OH_AI_TensorSetShape(raw.as_ptr(), ptr, shape.len()) };
}

unsafe fn tensor_format(raw: NonNull<c_void>) -> Format {
    // SAFETY: `raw` is a valid tensor handle.
    Format::from(unsafe { sys::OH_AI_TensorGetFormat(raw.as_ptr()) })
}

unsafe fn tensor_set_format(raw: NonNull<c_void>, format: Format) {
    // SAFETY: `raw` is a valid tensor handle.
    unsafe { sys::OH_AI_TensorSetFormat(raw.as_ptr(), format.into()) };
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
        // SAFETY: `ptr` points to `size` readable bytes for `'a`.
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
        // SAFETY: `ptr` points to `size` exclusively mutable bytes for `'a`.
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
    // SAFETY: caller guarantees `data` remains valid for the lifetime of the tensor or is null.
    unsafe { sys::OH_AI_TensorSetData(raw.as_ptr(), data) };
}

/// Owned MindSpore Lite tensor (`OH_AI_TensorHandle`).
///
/// Created with [`Tensor::new`] or cloned from an existing tensor. Automatically
/// destroys the native handle on drop before releasing any owned user buffer
/// attached via [`Tensor::set_user_data`].
pub struct Tensor {
    raw: NonNull<c_void>,
    // Destroyed strictly AFTER `OH_AI_TensorDestroy` via drop order.
    user_data: Option<Vec<u8>>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `Tensor` (and any owned `Vec<u8>` buffer) can be moved
// to another thread, while `!Sync` prevents concurrent unsynchronized access.
unsafe impl Send for Tensor {}

impl Tensor {
    /// Creates a new tensor (`OH_AI_TensorCreate`).
    pub fn new(
        name: &str,
        data_type: DataType,
        shape: &[i64],
        data: Option<&[u8]>,
    ) -> Result<Self> {
        let c_name = to_cstring(name)?;
        let shape_ptr = if shape.is_empty() {
            std::ptr::null()
        } else {
            shape.as_ptr()
        };
        let (data_ptr, data_len) = match data {
            Some(bytes) if !bytes.is_empty() => (bytes.as_ptr().cast::<c_void>(), bytes.len()),
            _ => (std::ptr::null(), 0),
        };
        // SAFETY: `c_name`, `shape_ptr`, and `data_ptr` are valid for the synchronous create call.
        let raw = NonNull::new(unsafe {
            sys::OH_AI_TensorCreate(
                c_name.as_ptr(),
                data_type.into(),
                shape_ptr,
                shape.len(),
                data_ptr,
                data_len,
            )
        })
        .ok_or(MindSporeError::NullPointer("OH_AI_TensorCreate"))?;
        Ok(Self {
            raw,
            user_data: None,
            _not_sync: PhantomData,
        })
    }

    /// Deep-clones this tensor (`OH_AI_TensorClone`).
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
    pub fn set_data_type(&mut self, data_type: DataType) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_data_type(self.raw, data_type) };
    }

    /// Returns the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> &[i64] {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_shape(self.raw) }
    }

    /// Sets the tensor shape dimensions (`OH_AI_TensorSetShape`).
    pub fn set_shape(&mut self, shape: &[i64]) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_shape(self.raw, shape) };
    }

    /// Returns the tensor memory layout format (`OH_AI_TensorGetFormat`).
    pub fn format(&self) -> Format {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_format(self.raw) }
    }

    /// Sets the tensor memory layout format (`OH_AI_TensorSetFormat`).
    pub fn set_format(&mut self, format: Format) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_format(self.raw, format) };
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
    pub fn set_user_data(&mut self, mut data: Vec<u8>) -> Result<()> {
        let ptr = if data.is_empty() {
            std::ptr::null_mut()
        } else {
            data.as_mut_ptr().cast::<c_void>()
        };
        // SAFETY: `self.raw` is uniquely borrowed and `data` stays owned by `self` until after drop.
        unsafe { tensor_set_user_data_raw(self.raw, ptr, data.len()) }?;
        self.user_data = if data.is_empty() { None } else { Some(data) };
        Ok(())
    }

    /// Binds an external raw pointer as user data (`OH_AI_TensorSetUserData`).
    ///
    /// # Safety
    /// The caller must ensure `data` points to at least `data_size` valid bytes and
    /// outlives this tensor (and any later `set_user_data` replacement or destruction).
    pub unsafe fn set_user_data_raw(&mut self, data: *mut c_void, data_size: usize) -> Result<()> {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_user_data_raw(self.raw, data, data_size) }
    }

    /// Sets the raw tensor data pointer (`OH_AI_TensorSetData`).
    ///
    /// # Safety
    /// `data` must either be null or remain valid for the tensor's configured byte size
    /// until the tensor is destroyed or reassigned.
    pub unsafe fn set_data_raw(&mut self, data: *mut c_void) {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_data_raw(self.raw, data) };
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

impl<'a> TensorRef<'a> {
    pub(crate) unsafe fn from_raw(raw: NonNull<c_void>) -> Self {
        Self {
            raw,
            _owner: PhantomData,
        }
    }

    /// Deep-clones this tensor into an owned [`Tensor`] (`OH_AI_TensorClone`).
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

    /// Returns the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> &'a [i64] {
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

/// Mutable borrowed tensor handle owned by a [`Model`](crate::Model).
///
/// Used to configure input tensors or copy input bytes into a model before inference.
pub struct TensorMut<'a> {
    raw: NonNull<c_void>,
    user_buffers: &'a mut UserBufferStore,
    _not_sync: PhantomData<Cell<()>>,
}

impl<'a> TensorMut<'a> {
    pub(crate) unsafe fn from_raw(
        raw: NonNull<c_void>,
        user_buffers: &'a mut UserBufferStore,
    ) -> Self {
        Self {
            raw,
            user_buffers,
            _not_sync: PhantomData,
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

    /// Sets the tensor data type (`OH_AI_TensorSetDataType`).
    pub fn set_data_type(&mut self, data_type: DataType) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_data_type(self.raw, data_type) };
    }

    /// Returns the tensor shape dimensions (`OH_AI_TensorGetShape`).
    pub fn shape(&self) -> &[i64] {
        // SAFETY: `self.raw` is valid while `&self` is borrowed.
        unsafe { tensor_shape(self.raw) }
    }

    /// Sets the tensor shape dimensions (`OH_AI_TensorSetShape`).
    pub fn set_shape(&mut self, shape: &[i64]) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_shape(self.raw, shape) };
    }

    /// Returns the tensor memory layout format (`OH_AI_TensorGetFormat`).
    pub fn format(&self) -> Format {
        // SAFETY: `self.raw` is valid.
        unsafe { tensor_format(self.raw) }
    }

    /// Sets the tensor memory layout format (`OH_AI_TensorSetFormat`).
    pub fn set_format(&mut self, format: Format) {
        // SAFETY: `self.raw` is uniquely borrowed.
        unsafe { tensor_set_format(self.raw, format) };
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
    /// drops it strictly after `OH_AI_ModelDestroy`.
    pub fn set_user_data(&mut self, mut data: Vec<u8>) -> Result<()> {
        let ptr = if data.is_empty() {
            std::ptr::null_mut()
        } else {
            data.as_mut_ptr().cast::<c_void>()
        };
        // SAFETY: `self.raw` is valid and `data` is kept alive by `self.user_buffers`.
        unsafe { tensor_set_user_data_raw(self.raw, ptr, data.len()) }?;
        if !data.is_empty() {
            self.user_buffers.insert(self.raw.as_ptr(), data);
        }
        Ok(())
    }

    /// Binds an external raw pointer as user data (`OH_AI_TensorSetUserData`).
    ///
    /// # Safety
    /// The caller must ensure `data` points to at least `data_size` valid bytes and
    /// outlives the owning [`Model`](crate::Model) (or until replaced).
    pub unsafe fn set_user_data_raw(&mut self, data: *mut c_void, data_size: usize) -> Result<()> {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_user_data_raw(self.raw, data, data_size) }
    }

    /// Sets the raw tensor data pointer (`OH_AI_TensorSetData`).
    ///
    /// # Safety
    /// `data` must either be null or remain valid for the tensor's configured byte size
    /// until the owning [`Model`](crate::Model) is destroyed or reassigned.
    pub unsafe fn set_data_raw(&mut self, data: *mut c_void) {
        // SAFETY: caller upholds the pointer lifetime contract.
        unsafe { tensor_set_data_raw(self.raw, data) };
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
    _not_sync: PhantomData<Cell<()>>,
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
            _not_sync: PhantomData,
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
