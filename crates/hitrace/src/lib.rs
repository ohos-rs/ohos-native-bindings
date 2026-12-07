//! OpenHarmony HiTraceMeter and HiTraceChain native bindings.

use std::{
    ffi::{CStr, CString},
    marker::PhantomData,
    rc::Rc,
};

pub use ohos_hitrace_sys as sys;

mod chain;
mod types;

pub use chain::*;
pub use types::*;

/// Starts a synchronous trace section on the calling thread (`OH_HiTrace_StartTrace`).
///
/// Must be paired with [`finish_trace`] on the same thread.
pub fn start_trace(name: &CStr) {
    // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
    unsafe { sys::OH_HiTrace_StartTrace(name.as_ptr()) };
}

/// Finishes the most recent synchronous trace section on the calling thread (`OH_HiTrace_FinishTrace`).
pub fn finish_trace() {
    // SAFETY: pairing is enforced by the caller (or via [`Scope`]).
    unsafe { sys::OH_HiTrace_FinishTrace() };
}

/// Starts an asynchronous trace task (`OH_HiTrace_StartAsyncTrace`).
pub fn start_async_trace(name: &CStr, task_id: i32) {
    // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
    unsafe { sys::OH_HiTrace_StartAsyncTrace(name.as_ptr(), task_id) };
}

/// Finishes an asynchronous trace task (`OH_HiTrace_FinishAsyncTrace`).
pub fn finish_async_trace(name: &CStr, task_id: i32) {
    // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
    unsafe { sys::OH_HiTrace_FinishAsyncTrace(name.as_ptr(), task_id) };
}

/// Records one named integer counter sample (`OH_HiTrace_CountTrace`).
pub fn count_trace(name: &CStr, value: i64) {
    // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
    unsafe { sys::OH_HiTrace_CountTrace(name.as_ptr(), value) };
}

/// RAII guard for a synchronous HiTrace section on the calling thread.
///
/// `!Send` ensures the section ends on the same thread where it began.
#[must_use]
pub struct Scope(PhantomData<Rc<()>>);

impl Scope {
    /// Starts a named synchronous trace section that finishes when dropped.
    pub fn new(name: &CStr) -> Self {
        // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
        unsafe { sys::OH_HiTrace_StartTrace(name.as_ptr()) };
        Self(PhantomData)
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        // SAFETY: paired with `OH_HiTrace_StartTrace` on the same thread (`!Send`).
        unsafe { sys::OH_HiTrace_FinishTrace() };
    }
}

/// RAII guard for an asynchronous HiTrace task (`OH_HiTrace_StartAsyncTrace` / `OH_HiTrace_FinishAsyncTrace`).
///
/// `Send + Sync` so it can move across threads or async tasks before completion.
#[must_use]
pub struct AsyncScope {
    name: CString,
    task_id: i32,
}

impl AsyncScope {
    /// Starts an asynchronous trace task that finishes when dropped.
    pub fn new(name: &CStr, task_id: i32) -> Self {
        // SAFETY: `name` is a valid NUL-terminated C string consumed synchronously.
        unsafe { sys::OH_HiTrace_StartAsyncTrace(name.as_ptr(), task_id) };
        Self {
            name: name.to_owned(),
            task_id,
        }
    }

    /// Returns the task name recorded by this guard.
    pub fn name(&self) -> &CStr {
        &self.name
    }

    /// Returns the task ID recorded by this guard.
    pub const fn task_id(&self) -> i32 {
        self.task_id
    }
}

impl Drop for AsyncScope {
    fn drop(&mut self) {
        // SAFETY: `self.name` is a valid NUL-terminated `CString` owned by `self`.
        unsafe { sys::OH_HiTrace_FinishAsyncTrace(self.name.as_ptr(), self.task_id) };
    }
}

/// Starts a synchronous trace section with output level and optional args (`OH_HiTrace_StartTraceEx`, API 19).
#[cfg(feature = "api-19")]
pub fn start_trace_ex(level: OutputLevel, name: &CStr, custom_args: Option<&CStr>) {
    let args = custom_args.map_or(std::ptr::null(), CStr::as_ptr);
    // SAFETY: `name` and optional `custom_args` are valid NUL-terminated C strings.
    unsafe { sys::OH_HiTrace_StartTraceEx(level.into(), name.as_ptr(), args) };
}

/// Finishes a synchronous trace section with output level (`OH_HiTrace_FinishTraceEx`, API 19).
#[cfg(feature = "api-19")]
pub fn finish_trace_ex(level: OutputLevel) {
    // SAFETY: pairing with `start_trace_ex` at the same level is enforced by the caller.
    unsafe { sys::OH_HiTrace_FinishTraceEx(level.into()) };
}

/// Starts an asynchronous trace task with output level, category, and args (`OH_HiTrace_StartAsyncTraceEx`, API 19).
#[cfg(feature = "api-19")]
pub fn start_async_trace_ex(
    level: OutputLevel,
    name: &CStr,
    task_id: i32,
    custom_category: Option<&CStr>,
    custom_args: Option<&CStr>,
) {
    let category = custom_category.map_or(std::ptr::null(), CStr::as_ptr);
    let args = custom_args.map_or(std::ptr::null(), CStr::as_ptr);
    // SAFETY: all non-null pointers come from valid `CStr` references.
    unsafe {
        sys::OH_HiTrace_StartAsyncTraceEx(level.into(), name.as_ptr(), task_id, category, args)
    };
}

/// Finishes an asynchronous trace task with output level (`OH_HiTrace_FinishAsyncTraceEx`, API 19).
#[cfg(feature = "api-19")]
pub fn finish_async_trace_ex(level: OutputLevel, name: &CStr, task_id: i32) {
    // SAFETY: `name` is a valid NUL-terminated C string.
    unsafe { sys::OH_HiTrace_FinishAsyncTraceEx(level.into(), name.as_ptr(), task_id) };
}

/// Records an integer counter sample with output level (`OH_HiTrace_CountTraceEx`, API 19).
#[cfg(feature = "api-19")]
pub fn count_trace_ex(level: OutputLevel, name: &CStr, value: i64) {
    // SAFETY: `name` is a valid NUL-terminated C string.
    unsafe { sys::OH_HiTrace_CountTraceEx(level.into(), name.as_ptr(), value) };
}

/// Returns whether application trace capture is currently enabled (`OH_HiTrace_IsTraceEnabled`, API 19).
#[cfg(feature = "api-19")]
pub fn is_trace_enabled() -> bool {
    // SAFETY: thread-safe query taking no arguments.
    unsafe { sys::OH_HiTrace_IsTraceEnabled() }
}

/// RAII guard for a synchronous `Ex` HiTrace section on the calling thread (API 19).
#[cfg(feature = "api-19")]
#[must_use]
pub struct ScopeEx {
    level: OutputLevel,
    _not_send: PhantomData<Rc<()>>,
}

#[cfg(feature = "api-19")]
impl ScopeEx {
    /// Starts a named synchronous trace section at `level` that finishes when dropped.
    pub fn new(level: OutputLevel, name: &CStr, custom_args: Option<&CStr>) -> Self {
        let args = custom_args.map_or(std::ptr::null(), CStr::as_ptr);
        // SAFETY: `name` and optional `custom_args` are valid NUL-terminated C strings.
        unsafe { sys::OH_HiTrace_StartTraceEx(level.into(), name.as_ptr(), args) };
        Self {
            level,
            _not_send: PhantomData,
        }
    }
}

#[cfg(feature = "api-19")]
impl Drop for ScopeEx {
    fn drop(&mut self) {
        // SAFETY: paired with `OH_HiTrace_StartTraceEx` at the same level on the same thread.
        unsafe { sys::OH_HiTrace_FinishTraceEx(self.level.into()) };
    }
}

/// RAII guard for an asynchronous `Ex` HiTrace task (`OH_HiTrace_StartAsyncTraceEx` / `OH_HiTrace_FinishAsyncTraceEx`, API 19).
///
/// `Send + Sync` so it can move across threads or async tasks before completion.
#[cfg(feature = "api-19")]
#[must_use]
pub struct AsyncScopeEx {
    level: OutputLevel,
    name: CString,
    task_id: i32,
}

#[cfg(feature = "api-19")]
impl AsyncScopeEx {
    /// Starts an asynchronous `Ex` trace task that finishes when dropped.
    pub fn new(
        level: OutputLevel,
        name: &CStr,
        task_id: i32,
        custom_category: Option<&CStr>,
        custom_args: Option<&CStr>,
    ) -> Self {
        let category = custom_category.map_or(std::ptr::null(), CStr::as_ptr);
        let args = custom_args.map_or(std::ptr::null(), CStr::as_ptr);
        // SAFETY: all non-null pointers come from valid `CStr` references.
        unsafe {
            sys::OH_HiTrace_StartAsyncTraceEx(level.into(), name.as_ptr(), task_id, category, args)
        };
        Self {
            level,
            name: name.to_owned(),
            task_id,
        }
    }

    /// Returns the output level recorded by this guard.
    pub const fn level(&self) -> OutputLevel {
        self.level
    }

    /// Returns the task name recorded by this guard.
    pub fn name(&self) -> &CStr {
        &self.name
    }

    /// Returns the task ID recorded by this guard.
    pub const fn task_id(&self) -> i32 {
        self.task_id
    }
}

#[cfg(feature = "api-19")]
impl Drop for AsyncScopeEx {
    fn drop(&mut self) {
        // SAFETY: `self.name` is a valid NUL-terminated `CString` owned by `self`.
        unsafe {
            sys::OH_HiTrace_FinishAsyncTraceEx(self.level.into(), self.name.as_ptr(), self.task_id)
        };
    }
}

/// Registers a listener for application trace capture state changes (`OH_HiTrace_RegisterTraceListener`, API 22).
///
/// On success, returns the listener index (`0..=9`) for [`unregister_trace_listener`].
#[cfg(feature = "api-22")]
pub fn register_trace_listener(callback: extern "C" fn(bool)) -> Result<i32, TraceListenerError> {
    // SAFETY: `callback` is a valid C-ABI function pointer with no borrowed user data.
    match unsafe { sys::OH_HiTrace_RegisterTraceListener(Some(callback)) } {
        status @ 0.. => Ok(status),
        -1 => Err(TraceListenerError::MaxCallbacksReached),
        -2 => Err(TraceListenerError::InvalidParameter),
        code => Err(TraceListenerError::Unknown(code)),
    }
}

/// Unregisters a listener previously returned by [`register_trace_listener`] (`OH_HiTrace_UnregisterTraceListener`, API 22).
#[cfg(feature = "api-22")]
pub fn unregister_trace_listener(index: i32) -> Result<(), TraceListenerError> {
    // SAFETY: integer handle validated by the runtime.
    match unsafe { sys::OH_HiTrace_UnregisterTraceListener(index) } {
        0 => Ok(()),
        -1 => Err(TraceListenerError::NotRegistered),
        -2 => Err(TraceListenerError::InvalidIndex),
        code => Err(TraceListenerError::Unknown(code)),
    }
}

/// RAII handle for a registered trace capture listener (`OH_HiTrace_RegisterTraceListener`, API 22).
///
/// Automatically unregisters on drop unless [`Self::unregister`] is called explicitly.
#[cfg(feature = "api-22")]
#[must_use]
pub struct TraceListener {
    index: Option<i32>,
}

#[cfg(feature = "api-22")]
impl TraceListener {
    /// Registers `callback` and returns an RAII handle owning its listener slot (`0..=9`).
    pub fn register(callback: extern "C" fn(bool)) -> Result<Self, TraceListenerError> {
        // SAFETY: `callback` is a valid C-ABI function pointer with no borrowed user data.
        match unsafe { sys::OH_HiTrace_RegisterTraceListener(Some(callback)) } {
            status @ 0.. => Ok(Self {
                index: Some(status),
            }),
            -1 => Err(TraceListenerError::MaxCallbacksReached),
            -2 => Err(TraceListenerError::InvalidParameter),
            code => Err(TraceListenerError::Unknown(code)),
        }
    }

    /// Returns the registered listener index (`0..=9`).
    pub const fn index(&self) -> i32 {
        match self.index {
            Some(index) => index,
            None => -1,
        }
    }

    /// Explicitly unregisters this listener and returns any native error.
    pub fn unregister(mut self) -> Result<(), TraceListenerError> {
        if let Some(index) = self.index.take() {
            // SAFETY: `index` was returned by `OH_HiTrace_RegisterTraceListener`.
            match unsafe { sys::OH_HiTrace_UnregisterTraceListener(index) } {
                0 => Ok(()),
                -1 => Err(TraceListenerError::NotRegistered),
                -2 => Err(TraceListenerError::InvalidIndex),
                code => Err(TraceListenerError::Unknown(code)),
            }
        } else {
            Ok(())
        }
    }
}

#[cfg(feature = "api-22")]
impl Drop for TraceListener {
    fn drop(&mut self) {
        if let Some(index) = self.index.take() {
            // SAFETY: `index` was returned by `OH_HiTrace_RegisterTraceListener`.
            let _ = unsafe { sys::OH_HiTrace_UnregisterTraceListener(index) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn async_scopes_and_trace_id_are_send_and_sync() {
        assert_send_sync::<AsyncScope>();
        assert_send_sync::<TraceId>();
        #[cfg(feature = "api-19")]
        assert_send_sync::<AsyncScopeEx>();
        #[cfg(feature = "api-22")]
        {
            assert_send_sync::<TraceListener>();
            assert_send_sync::<TraceListenerError>();
        }
    }
}
