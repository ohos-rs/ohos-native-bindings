use std::cell::Cell;
use std::ffi::{c_void, CString};
use std::fmt;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::path::Path;
use std::ptr::NonNull;

use ohos_mindspore_lite_sys as sys;

use crate::context::Context;
use crate::status::{check_status, to_cstring, MindSporeError, Result};
use crate::tensor::{Tensor, TensorArray, TensorArrayMut, TensorMut, TensorRef, UserBufferStore};
use crate::types::ModelType;

fn path_to_cstring(path: &Path) -> Result<CString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        CString::new(path.as_os_str().as_bytes()).map_err(|_| MindSporeError::InteriorNul)
    }
    #[cfg(not(unix))]
    {
        let s = path
            .to_str()
            .ok_or(MindSporeError::InvalidArgument("non-UTF-8 path"))?;
        to_cstring(s)
    }
}

fn build_shape_infos(
    expected_inputs: usize,
    shapes: &[&[i64]],
) -> Result<Vec<sys::OH_AI_ShapeInfo>> {
    if shapes.len() != expected_inputs {
        return Err(MindSporeError::InvalidArgument(
            "shape count must match input tensor count",
        ));
    }
    let max_dims = sys::OH_AI_MAX_SHAPE_NUM as usize;
    let mut infos = Vec::with_capacity(shapes.len());
    for &dims in shapes {
        if dims.len() > max_dims {
            return Err(MindSporeError::InvalidArgument(
                "shape rank exceeds OH_AI_MAX_SHAPE_NUM",
            ));
        }
        for &dim in dims {
            if dim < 0 || dim > i64::from(i32::MAX) {
                return Err(MindSporeError::InvalidArgument(
                    "shape dimension must be in 0..=i32::MAX",
                ));
            }
        }
        let mut info = sys::OH_AI_ShapeInfo {
            shape_num: dims.len(),
            shape: [0; 32],
        };
        info.shape[..dims.len()].copy_from_slice(dims);
        infos.push(info);
    }
    Ok(infos)
}

/// Builder for a compiled MindSpore Lite [`Model`] (`OH_AI_ModelHandle`).
///
/// Use [`ModelBuilder`] when you need to call [`ModelBuilder::load_config`] (API 20)
/// prior to compiling the model. For the common case without a config file, use
/// [`Model::from_file`] or [`Model::from_buffer`] directly.
///
/// Consuming `self` and [`Context`] on build enforces MindSpore Lite's single-build
/// and context-ownership-transfer invariants at compile time.
pub struct ModelBuilder {
    raw: NonNull<c_void>,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `ModelBuilder` can be moved between threads before building.
unsafe impl Send for ModelBuilder {}

impl fmt::Debug for ModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelBuilder")
            .field("raw", &self.raw)
            .finish()
    }
}

impl ModelBuilder {
    /// Creates a new unbuilt MindSpore Lite model handle (`OH_AI_ModelCreate`).
    pub fn new() -> Result<Self> {
        // SAFETY: `OH_AI_ModelCreate` returns a new model handle or null.
        let raw = NonNull::new(unsafe { sys::OH_AI_ModelCreate() })
            .ok_or(MindSporeError::NullPointer("OH_AI_ModelCreate"))?;
        Ok(Self {
            raw,
            _not_sync: PhantomData,
        })
    }

    /// Loads a model configuration file before building (`OH_AI_ModelLoadConfig`, API 20).
    #[cfg(feature = "api-20")]
    pub fn load_config(&mut self, config_path: impl AsRef<Path>) -> Result<()> {
        let c_path = path_to_cstring(config_path.as_ref())?;
        // SAFETY: `self.raw` and `c_path` are valid.
        let status = unsafe { sys::OH_AI_ModelLoadConfig(self.raw.as_ptr(), c_path.as_ptr()) };
        check_status(status)
    }

    /// Loads and compiles a model from a filesystem path (`OH_AI_ModelBuildFromFile`).
    ///
    /// Consumes `context` because MindSpore Lite transfers ownership of the underlying
    /// `mindspore::Context` into the model handle.
    pub fn build_from_file(
        self,
        model_path: impl AsRef<Path>,
        model_type: ModelType,
        context: Context,
    ) -> Result<Model> {
        let c_path = path_to_cstring(model_path.as_ref())?;
        // SAFETY: `self.raw`, `c_path`, and `context.as_ptr()` are valid handles/strings.
        // `context` is dropped right after this call; `OH_AI_ContextDestroy` safely frees
        // only the wrapper shell if ownership transferred to the model, or the full context
        // if validation failed beforehand.
        let status = unsafe {
            sys::OH_AI_ModelBuildFromFile(
                self.raw.as_ptr(),
                c_path.as_ptr(),
                model_type.into(),
                context.as_ptr(),
            )
        };
        drop(context);
        check_status(status)?;
        Ok(self.into_model())
    }

    /// Compiles a model from an in-memory buffer (`OH_AI_ModelBuild`).
    ///
    /// Consumes `context` because MindSpore Lite transfers ownership of the underlying
    /// `mindspore::Context` into the model handle.
    pub fn build(
        self,
        model_data: &[u8],
        model_type: ModelType,
        context: Context,
    ) -> Result<Model> {
        if model_data.is_empty() {
            return Err(MindSporeError::InvalidArgument(
                "model data buffer must not be empty",
            ));
        }
        // SAFETY: `self.raw`, `model_data`, and `context.as_ptr()` are valid for the synchronous build.
        let status = unsafe {
            sys::OH_AI_ModelBuild(
                self.raw.as_ptr(),
                model_data.as_ptr().cast::<c_void>(),
                model_data.len(),
                model_type.into(),
                context.as_ptr(),
            )
        };
        drop(context);
        check_status(status)?;
        Ok(self.into_model())
    }

    /// Returns the raw `OH_AI_ModelHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_ModelHandle {
        self.raw.as_ptr()
    }

    fn into_model(self) -> Model {
        let me = ManuallyDrop::new(self);
        Model {
            raw: me.raw,
            user_buffers: UserBufferStore::default(),
            _not_sync: PhantomData,
        }
    }
}

impl Drop for ModelBuilder {
    fn drop(&mut self) {
        let mut raw = self.raw.as_ptr();
        // SAFETY: `raw` is uniquely owned by `self` and destroyed if never turned into a `Model`.
        unsafe { sys::OH_AI_ModelDestroy(&mut raw) };
    }
}

/// Compiled MindSpore Lite inference model (`OH_AI_ModelHandle`).
///
/// Construct via [`Model::from_file`], [`Model::from_buffer`], or [`Model::builder`].
/// A `Model` may be moved between threads (`Send`), while concurrent shared
/// execution across threads is disallowed (`!Sync`), matching MindSpore Lite's
/// non-reentrant executor contract.
pub struct Model {
    raw: NonNull<c_void>,
    // Owned user buffers bound via `TensorMut::set_user_data`.
    // Dropped strictly AFTER `OH_AI_ModelDestroy` runs in `Drop`.
    user_buffers: UserBufferStore,
    _not_sync: PhantomData<Cell<()>>,
}

// SAFETY: A uniquely owned `Model` can be moved to a dedicated inference thread;
// `!Sync` ensures only one thread accesses it at a time.
unsafe impl Send for Model {}

impl fmt::Debug for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Model").field("raw", &self.raw).finish()
    }
}

impl Model {
    /// Creates a [`ModelBuilder`] for configuring and compiling a model.
    pub fn builder() -> Result<ModelBuilder> {
        ModelBuilder::new()
    }

    /// Loads and compiles a model from a filesystem path (`OH_AI_ModelCreate` + `OH_AI_ModelBuildFromFile`).
    ///
    /// Consumes `context` because MindSpore Lite transfers ownership of the underlying
    /// `mindspore::Context` into the model handle.
    pub fn from_file(
        model_path: impl AsRef<Path>,
        model_type: ModelType,
        context: Context,
    ) -> Result<Self> {
        ModelBuilder::new()?.build_from_file(model_path, model_type, context)
    }

    /// Compiles a model from an in-memory buffer (`OH_AI_ModelCreate` + `OH_AI_ModelBuild`).
    ///
    /// Consumes `context` because MindSpore Lite transfers ownership of the underlying
    /// `mindspore::Context` into the model handle.
    pub fn from_buffer(model_data: &[u8], model_type: ModelType, context: Context) -> Result<Self> {
        ModelBuilder::new()?.build(model_data, model_type, context)
    }

    /// Resizes the model's built-in input tensors to new shapes (`OH_AI_ModelResize`).
    ///
    /// On success, any user buffers previously bound via [`TensorMut::set_user_data`]
    /// are detached from the input tensors and released; re-bind buffers matching the
    /// resized tensor sizes before running inference.
    pub fn resize(&mut self, shapes: &[&[i64]]) -> Result<()> {
        // SAFETY: `self.raw` is a valid compiled model handle.
        let inputs = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        let mut shape_infos = build_shape_infos(inputs.handle_num, shapes)?;
        // SAFETY: `inputs` and `shape_infos` match in length and `shape_infos.as_ptr()`
        // is always non-null and valid for `shape_infos.len()` entries.
        let status = unsafe {
            sys::OH_AI_ModelResize(
                self.raw.as_ptr(),
                inputs,
                shape_infos.as_mut_ptr(),
                shape_infos.len(),
            )
        };
        check_status(status)?;
        // SAFETY: `self` is exclusively borrowed and resize succeeded; detach old user
        // buffer pointers before freeing them so resized tensors cannot slice past them.
        unsafe { self.user_buffers.detach_and_clear() };
        Ok(())
    }

    /// Returns an immutable view of all model input tensors (`OH_AI_ModelGetInputs`).
    pub fn inputs(&self) -> TensorArray<'_> {
        // SAFETY: `self.raw` is valid and the returned handles are borrowed for `'self`.
        let raw = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        // SAFETY: array handles belong to `self` and stay valid while `&self` is borrowed.
        unsafe { TensorArray::from_raw(raw) }
    }

    /// Returns a mutable view of all model input tensors (`OH_AI_ModelGetInputs`).
    pub fn inputs_mut(&mut self) -> TensorArrayMut<'_> {
        // SAFETY: `self.raw` is valid and exclusively borrowed.
        let raw = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        // SAFETY: array handles belong to `self` and stay valid while `&mut self` is borrowed.
        unsafe { TensorArrayMut::from_raw(raw, &mut self.user_buffers) }
    }

    /// Returns an immutable view of all model output tensors (`OH_AI_ModelGetOutputs`).
    pub fn outputs(&self) -> TensorArray<'_> {
        // SAFETY: `self.raw` is valid and the returned handles are borrowed for `'self`.
        let raw = unsafe { sys::OH_AI_ModelGetOutputs(self.raw.as_ptr()) };
        // SAFETY: array handles belong to `self` and stay valid while `&self` is borrowed.
        unsafe { TensorArray::from_raw(raw) }
    }

    /// Looks up an input tensor by name (`OH_AI_ModelGetInputByTensorName`).
    pub fn input_by_name(&self, name: &str) -> Result<Option<TensorRef<'_>>> {
        let c_name = to_cstring(name)?;
        // SAFETY: `self.raw` and `c_name` are valid.
        let raw =
            unsafe { sys::OH_AI_ModelGetInputByTensorName(self.raw.as_ptr(), c_name.as_ptr()) };
        Ok(NonNull::new(raw).map(|nn| unsafe { TensorRef::from_raw(nn) }))
    }

    /// Looks up a mutable input tensor by name (`OH_AI_ModelGetInputByTensorName`).
    pub fn input_by_name_mut(&mut self, name: &str) -> Result<Option<TensorMut<'_>>> {
        let c_name = to_cstring(name)?;
        // SAFETY: `self.raw` and `c_name` are valid.
        let raw =
            unsafe { sys::OH_AI_ModelGetInputByTensorName(self.raw.as_ptr(), c_name.as_ptr()) };
        Ok(NonNull::new(raw).map(|nn| unsafe { TensorMut::from_raw(nn, &mut self.user_buffers) }))
    }

    /// Looks up an output tensor by name (`OH_AI_ModelGetOutputByTensorName`).
    pub fn output_by_name(&self, name: &str) -> Result<Option<TensorRef<'_>>> {
        let c_name = to_cstring(name)?;
        // SAFETY: `self.raw` and `c_name` are valid.
        let raw =
            unsafe { sys::OH_AI_ModelGetOutputByTensorName(self.raw.as_ptr(), c_name.as_ptr()) };
        Ok(NonNull::new(raw).map(|nn| unsafe { TensorRef::from_raw(nn) }))
    }

    /// Runs model inference using the model's configured input tensors (`OH_AI_ModelPredict`).
    pub fn predict(&mut self) -> Result<TensorArray<'_>> {
        // SAFETY: `self.raw` is valid and exclusively borrowed.
        let inputs = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        let mut outputs = sys::OH_AI_TensorHandleArray {
            handle_num: 0,
            handle_list: std::ptr::null_mut(),
        };
        // SAFETY: `self.raw` is valid and `outputs` is a valid out-parameter.
        let status =
            unsafe { sys::OH_AI_ModelPredict(self.raw.as_ptr(), inputs, &mut outputs, None, None) };
        check_status(status)?;
        // SAFETY: `outputs` handles belong to `self` and remain valid while borrowed.
        Ok(unsafe { TensorArray::from_raw(outputs) })
    }

    /// Runs model inference using caller-provided owned [`Tensor`] inputs (`OH_AI_ModelPredict`).
    ///
    /// Takes `&mut [&mut Tensor]` because MindSpore Lite calls `MutableData()` on each
    /// caller-provided input tensor during `Predict`.
    pub fn predict_with_inputs(&mut self, inputs: &mut [&mut Tensor]) -> Result<TensorArray<'_>> {
        let mut raw_handles: Vec<sys::OH_AI_TensorHandle> =
            inputs.iter_mut().map(|t| t.as_ptr()).collect();
        let input_array = sys::OH_AI_TensorHandleArray {
            handle_num: raw_handles.len(),
            handle_list: raw_handles.as_mut_ptr(),
        };
        let mut outputs = sys::OH_AI_TensorHandleArray {
            handle_num: 0,
            handle_list: std::ptr::null_mut(),
        };
        // SAFETY: `self.raw`, `input_array`, and `outputs` are valid for the synchronous call.
        let status = unsafe {
            sys::OH_AI_ModelPredict(self.raw.as_ptr(), input_array, &mut outputs, None, None)
        };
        check_status(status)?;
        // SAFETY: `outputs` handles belong to `self` and remain valid while borrowed.
        Ok(unsafe { TensorArray::from_raw(outputs) })
    }

    /// Runs model inference with raw kernel callbacks (`OH_AI_ModelPredict`).
    ///
    /// # Safety
    /// Any provided callbacks must be valid C-ABI function pointers that do not
    /// destroy or retain borrowed tensor handles beyond the callback invocation.
    pub unsafe fn predict_with_callbacks(
        &mut self,
        before: sys::OH_AI_KernelCallBack,
        after: sys::OH_AI_KernelCallBack,
    ) -> Result<TensorArray<'_>> {
        // SAFETY: `self.raw` is valid.
        let inputs = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        let mut outputs = sys::OH_AI_TensorHandleArray {
            handle_num: 0,
            handle_list: std::ptr::null_mut(),
        };
        // SAFETY: caller upholds callback invariants.
        let status = unsafe {
            sys::OH_AI_ModelPredict(self.raw.as_ptr(), inputs, &mut outputs, before, after)
        };
        check_status(status)?;
        // SAFETY: `outputs` handles belong to `self`.
        Ok(unsafe { TensorArray::from_raw(outputs) })
    }

    /// Runs model inference with a key-value prediction config string using the model's
    /// built-in inputs (`OH_AI_ModelPredictWithConfig`, API 23).
    ///
    /// Note: AIPP prediction configs require caller-created input tensors; use
    /// [`Model::predict_with_inputs_and_config`] for those configs.
    #[cfg(feature = "api-23")]
    pub fn predict_with_config(&mut self, config: &str) -> Result<TensorArray<'_>> {
        if config.is_empty() {
            return Err(MindSporeError::InvalidArgument(
                "prediction config must not be empty",
            ));
        }
        let c_config = to_cstring(config)?;
        // SAFETY: `self.raw` is valid.
        let inputs = unsafe { sys::OH_AI_ModelGetInputs(self.raw.as_ptr()) };
        let mut outputs = sys::OH_AI_TensorHandleArray {
            handle_num: 0,
            handle_list: std::ptr::null_mut(),
        };
        // SAFETY: `self.raw`, `c_config`, and `outputs` are valid for the synchronous call.
        let status = unsafe {
            sys::OH_AI_ModelPredictWithConfig(
                self.raw.as_ptr(),
                inputs,
                &mut outputs,
                c_config.as_ptr(),
                None,
                None,
            )
        };
        check_status(status)?;
        // SAFETY: `outputs` handles belong to `self`.
        Ok(unsafe { TensorArray::from_raw(outputs) })
    }

    /// Runs model inference with caller-provided [`Tensor`] inputs and a key-value
    /// prediction config string (`OH_AI_ModelPredictWithConfig`, API 23).
    #[cfg(feature = "api-23")]
    pub fn predict_with_inputs_and_config(
        &mut self,
        inputs: &mut [&mut Tensor],
        config: &str,
    ) -> Result<TensorArray<'_>> {
        if config.is_empty() {
            return Err(MindSporeError::InvalidArgument(
                "prediction config must not be empty",
            ));
        }
        let c_config = to_cstring(config)?;
        let mut raw_handles: Vec<sys::OH_AI_TensorHandle> =
            inputs.iter_mut().map(|t| t.as_ptr()).collect();
        let input_array = sys::OH_AI_TensorHandleArray {
            handle_num: raw_handles.len(),
            handle_list: raw_handles.as_mut_ptr(),
        };
        let mut outputs = sys::OH_AI_TensorHandleArray {
            handle_num: 0,
            handle_list: std::ptr::null_mut(),
        };
        // SAFETY: `self.raw`, `input_array`, `c_config`, and `outputs` are valid for the synchronous call.
        let status = unsafe {
            sys::OH_AI_ModelPredictWithConfig(
                self.raw.as_ptr(),
                input_array,
                &mut outputs,
                c_config.as_ptr(),
                None,
                None,
            )
        };
        check_status(status)?;
        // SAFETY: `outputs` handles belong to `self`.
        Ok(unsafe { TensorArray::from_raw(outputs) })
    }

    /// Returns the raw `OH_AI_ModelHandle`.
    pub fn as_ptr(&self) -> sys::OH_AI_ModelHandle {
        self.raw.as_ptr()
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        let mut raw = self.raw.as_ptr();
        // SAFETY: `raw` is destroyed BEFORE `self.user_buffers` is dropped.
        unsafe { sys::OH_AI_ModelDestroy(&mut raw) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shape_info_rank_bounds_and_length() {
        let ok = build_shape_infos(2, &[&[1, 3, 224, 224], &[1, 1000]]).unwrap();
        assert_eq!(ok.len(), 2);
        assert_eq!(ok[0].shape_num, 4);
        assert_eq!(&ok[0].shape[..4], &[1, 3, 224, 224]);
        assert_eq!(ok[1].shape_num, 2);
        assert_eq!(&ok[1].shape[..2], &[1, 1000]);

        assert_eq!(
            build_shape_infos(1, &[&[1], &[2]]).unwrap_err(),
            MindSporeError::InvalidArgument("shape count must match input tensor count")
        );

        let too_many = [1i64; 33];
        assert_eq!(
            build_shape_infos(1, &[&too_many]).unwrap_err(),
            MindSporeError::InvalidArgument("shape rank exceeds OH_AI_MAX_SHAPE_NUM")
        );

        assert_eq!(
            build_shape_infos(1, &[&[-1]]).unwrap_err(),
            MindSporeError::InvalidArgument("shape dimension must be in 0..=i32::MAX")
        );
        assert_eq!(
            build_shape_infos(1, &[&[i64::from(i32::MAX) + 1]]).unwrap_err(),
            MindSporeError::InvalidArgument("shape dimension must be in 0..=i32::MAX")
        );
    }

    #[test]
    fn rejects_interior_nul_in_model_path() {
        assert_eq!(
            path_to_cstring(Path::new("bad\0model.ms")).unwrap_err(),
            MindSporeError::InteriorNul
        );
        assert_eq!(
            path_to_cstring(Path::new("/data/storage/model.ms"))
                .unwrap()
                .to_bytes(),
            b"/data/storage/model.ms"
        );
    }
}
