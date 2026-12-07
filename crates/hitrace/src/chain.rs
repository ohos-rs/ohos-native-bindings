use std::{ffi::CStr, marker::PhantomData, rc::Rc};

use ohos_hitrace_sys as sys;

use crate::{CommunicationMode, TraceFlag, TraceFlags, TracepointType};

/// Safe wrapper around a native OpenHarmony `HiTraceId` (API 12).
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct TraceId(sys::HiTraceId);

impl TraceId {
    /// Serialized byte length of a native `HiTraceId` (`16` bytes).
    pub const BYTE_LEN: usize = std::mem::size_of::<sys::HiTraceId>();

    /// Initializes an invalid `HiTraceId` via `OH_HiTrace_InitId`.
    pub fn new() -> Self {
        let mut raw = Self::default().0;
        // SAFETY: `raw` is a valid aligned `HiTraceId` initialized before the call.
        unsafe { sys::OH_HiTrace_InitId(&mut raw) };
        Self(raw)
    }

    /// Wraps a raw `sys::HiTraceId`.
    pub const fn from_raw(raw: sys::HiTraceId) -> Self {
        Self(raw)
    }

    /// Returns a reference to the underlying `sys::HiTraceId`.
    pub const fn as_raw(&self) -> &sys::HiTraceId {
        &self.0
    }

    /// Unwraps the underlying `sys::HiTraceId`.
    pub const fn into_raw(self) -> sys::HiTraceId {
        self.0
    }

    /// Returns the calling thread's current `TraceId` (`OH_HiTrace_GetId`).
    pub fn current() -> Self {
        // SAFETY: reads thread-local HiTrace chain state.
        Self(unsafe { sys::OH_HiTrace_GetId() })
    }

    /// Starts a distributed trace chain in the calling thread's TLS (`OH_HiTrace_BeginChain`).
    pub fn begin_chain(name: &CStr, flags: TraceFlags) -> Self {
        // SAFETY: `name` is a valid NUL-terminated C string.
        Self(unsafe { sys::OH_HiTrace_BeginChain(name.as_ptr(), flags.into()) })
    }

    /// Creates a child span derived from the calling thread's active `TraceId` (`OH_HiTrace_CreateSpan`).
    pub fn create_span() -> Self {
        // SAFETY: reads thread-local HiTrace chain state.
        Self(unsafe { sys::OH_HiTrace_CreateSpan() })
    }

    /// Deserializes a `TraceId` from `bytes` (`OH_HiTrace_IdFromBytes`), returning `None` if invalid.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let len = i32::try_from(bytes.len()).ok()?;
        let mut raw = Self::default().0;
        // SAFETY: `raw` is writable and `bytes` is readable for `len` bytes.
        unsafe { sys::OH_HiTrace_IdFromBytes(&mut raw, bytes.as_ptr(), len) };
        if unsafe { sys::OH_HiTrace_IsIdValid(&raw) } {
            Some(Self(raw))
        } else {
            None
        }
    }

    /// Serializes this `TraceId` into a 16-byte array (`OH_HiTrace_IdToBytes`).
    pub fn to_bytes(&self) -> Option<[u8; Self::BYTE_LEN]> {
        let mut buf = [0u8; Self::BYTE_LEN];
        // SAFETY: `self.0` is valid and `buf` is writable for `BYTE_LEN` bytes.
        let written =
            unsafe { sys::OH_HiTrace_IdToBytes(&self.0, buf.as_mut_ptr(), Self::BYTE_LEN as i32) };
        if written == Self::BYTE_LEN as i32 {
            Some(buf)
        } else {
            None
        }
    }

    /// Returns whether this `TraceId` is valid (`OH_HiTrace_IsIdValid`).
    pub fn is_valid(&self) -> bool {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_IsIdValid(&self.0) }
    }

    /// Returns whether `flag` is enabled on this `TraceId` (`OH_HiTrace_IsFlagEnabled`).
    pub fn is_flag_enabled(&self, flag: TraceFlag) -> bool {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_IsFlagEnabled(&self.0, flag.into()) }
    }

    /// Enables `flag` on this `TraceId` (`OH_HiTrace_EnableFlag`).
    pub fn enable_flag(&mut self, flag: TraceFlag) {
        // SAFETY: takes `&mut self` and derives the pointer from `&mut self.0` so writable
        // provenance is preserved; `OH_HiTrace_EnableFlag` mutates the struct in place despite
        // taking `const HiTraceId*` in the NDK header.
        unsafe {
            sys::OH_HiTrace_EnableFlag(
                (&mut self.0 as *mut sys::HiTraceId).cast_const(),
                flag.into(),
            )
        };
    }

    /// Returns the trace flags set on this `TraceId` (`OH_HiTrace_GetFlags`).
    pub fn flags(&self) -> TraceFlags {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        TraceFlags::from(unsafe { sys::OH_HiTrace_GetFlags(&self.0) })
    }

    /// Sets the trace flags on this `TraceId` (`OH_HiTrace_SetFlags`).
    pub fn set_flags(&mut self, flags: TraceFlags) {
        // SAFETY: `self.0` is uniquely borrowed.
        unsafe { sys::OH_HiTrace_SetFlags(&mut self.0, flags.into()) };
    }

    /// Returns the chain ID (`OH_HiTrace_GetChainId`).
    pub fn chain_id(&self) -> u64 {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_GetChainId(&self.0) }
    }

    /// Sets the chain ID (`OH_HiTrace_SetChainId`).
    pub fn set_chain_id(&mut self, chain_id: u64) {
        // SAFETY: `self.0` is uniquely borrowed.
        unsafe { sys::OH_HiTrace_SetChainId(&mut self.0, chain_id) };
    }

    /// Returns the span ID (`OH_HiTrace_GetSpanId`).
    pub fn span_id(&self) -> u64 {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_GetSpanId(&self.0) }
    }

    /// Sets the span ID (`OH_HiTrace_SetSpanId`).
    pub fn set_span_id(&mut self, span_id: u64) {
        // SAFETY: `self.0` is uniquely borrowed.
        unsafe { sys::OH_HiTrace_SetSpanId(&mut self.0, span_id) };
    }

    /// Returns the parent span ID (`OH_HiTrace_GetParentSpanId`).
    pub fn parent_span_id(&self) -> u64 {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_GetParentSpanId(&self.0) }
    }

    /// Sets the parent span ID (`OH_HiTrace_SetParentSpanId`).
    pub fn set_parent_span_id(&mut self, parent_span_id: u64) {
        // SAFETY: `self.0` is uniquely borrowed.
        unsafe { sys::OH_HiTrace_SetParentSpanId(&mut self.0, parent_span_id) };
    }

    /// Installs this `TraceId` into the calling thread's TLS (`OH_HiTrace_SetId`).
    pub fn install(&self) {
        // SAFETY: `self.0` points to a valid `HiTraceId`.
        unsafe { sys::OH_HiTrace_SetId(&self.0) };
    }

    /// Emits a distributed tracepoint log for this `TraceId` (`OH_HiTrace_Tracepoint`).
    ///
    /// Passes `message` via a `"%s"` format string so literal `%` characters cannot be
    /// interpreted as printf format specifiers.
    pub fn tracepoint(&self, mode: CommunicationMode, kind: TracepointType, message: &CStr) {
        // SAFETY: `self.0` is a valid `HiTraceId`, `"%s"` matches the single `const char*` vararg,
        // and `message` is a valid NUL-terminated C string.
        unsafe {
            sys::OH_HiTrace_Tracepoint(
                mode.into(),
                kind.into(),
                &self.0,
                c"%s".as_ptr(),
                message.as_ptr(),
            );
        }
    }
}

impl Default for TraceId {
    fn default() -> Self {
        Self(sys::HiTraceId {
            _bitfield_align_1: [],
            _bitfield_1: sys::__BindgenBitfieldUnit::new([0; 16]),
        })
    }
}

impl PartialEq for TraceId {
    fn eq(&self, other: &Self) -> bool {
        self.0._bitfield_1 == other.0._bitfield_1
    }
}

impl Eq for TraceId {}

impl From<sys::HiTraceId> for TraceId {
    fn from(raw: sys::HiTraceId) -> Self {
        Self(raw)
    }
}

impl From<TraceId> for sys::HiTraceId {
    fn from(id: TraceId) -> Self {
        id.0
    }
}

/// RAII guard for a thread-local distributed trace chain (`OH_HiTrace_BeginChain` / `OH_HiTrace_EndChain`).
///
/// `!Send` ensures the chain ends on the same thread where it started. If a valid chain was
/// already active on this thread, `OH_HiTrace_BeginChain` returns an invalid ID and dropping
/// this guard is a no-op so the outer chain is not clobbered.
#[must_use]
pub struct ChainScope {
    id: TraceId,
    started: bool,
    _not_send: PhantomData<Rc<()>>,
}

impl ChainScope {
    /// Begins a distributed trace chain on the calling thread that ends when dropped.
    pub fn new(name: &CStr, flags: TraceFlags) -> Self {
        // SAFETY: `name` is a valid NUL-terminated C string.
        let raw = unsafe { sys::OH_HiTrace_BeginChain(name.as_ptr(), flags.into()) };
        let started = unsafe { sys::OH_HiTrace_IsIdValid(&raw) };
        Self {
            id: TraceId(raw),
            started,
            _not_send: PhantomData,
        }
    }

    /// Returns the `TraceId` returned by `OH_HiTrace_BeginChain`.
    pub const fn id(&self) -> TraceId {
        self.id
    }

    /// Returns whether this guard actually started a new chain (as opposed to nesting inside an
    /// already active chain on the calling thread).
    pub const fn is_started(&self) -> bool {
        self.started
    }
}

impl Drop for ChainScope {
    fn drop(&mut self) {
        if self.started {
            // SAFETY: clears the thread-local HiTrace chain started by `ChainScope::new`.
            unsafe { sys::OH_HiTrace_EndChain() };
        }
    }
}

/// Starts a distributed trace chain in the calling thread's TLS (`OH_HiTrace_BeginChain`).
pub fn begin_chain(name: &CStr, flags: TraceFlags) -> TraceId {
    // SAFETY: `name` is a valid NUL-terminated C string.
    TraceId(unsafe { sys::OH_HiTrace_BeginChain(name.as_ptr(), flags.into()) })
}

/// Ends the active distributed trace chain in the calling thread's TLS (`OH_HiTrace_EndChain`).
pub fn end_chain() {
    // SAFETY: clears thread-local HiTrace chain state.
    unsafe { sys::OH_HiTrace_EndChain() };
}

/// Returns the calling thread's current [`TraceId`] (`OH_HiTrace_GetId`).
pub fn current_id() -> TraceId {
    // SAFETY: reads thread-local HiTrace chain state.
    TraceId(unsafe { sys::OH_HiTrace_GetId() })
}

/// Sets the calling thread's current [`TraceId`] (`OH_HiTrace_SetId`).
pub fn set_id(id: &TraceId) {
    // SAFETY: `id.0` points to a valid `HiTraceId`.
    unsafe { sys::OH_HiTrace_SetId(&id.0) };
}

/// Clears the calling thread's current [`TraceId`] (`OH_HiTrace_ClearId`).
pub fn clear_id() {
    // SAFETY: clears thread-local HiTrace chain state.
    unsafe { sys::OH_HiTrace_ClearId() };
}

/// Creates a child span derived from the calling thread's active [`TraceId`] (`OH_HiTrace_CreateSpan`).
pub fn create_span() -> TraceId {
    // SAFETY: reads thread-local HiTrace chain state.
    TraceId(unsafe { sys::OH_HiTrace_CreateSpan() })
}

/// Returns whether `id` is a valid [`TraceId`] (`OH_HiTrace_IsIdValid`).
pub fn is_id_valid(id: &TraceId) -> bool {
    // SAFETY: `id.0` points to a valid `HiTraceId`.
    unsafe { sys::OH_HiTrace_IsIdValid(&id.0) }
}

/// Emits a distributed tracepoint log (`OH_HiTrace_Tracepoint`).
///
/// Passes `message` via a `"%s"` format string so literal `%` characters cannot be
/// interpreted as printf format specifiers.
pub fn tracepoint(mode: CommunicationMode, kind: TracepointType, id: &TraceId, message: &CStr) {
    // SAFETY: `id.0` is a valid `HiTraceId`, `"%s"` matches the single `const char*` vararg,
    // and `message` is a valid NUL-terminated C string.
    unsafe {
        sys::OH_HiTrace_Tracepoint(
            mode.into(),
            kind.into(),
            &id.0,
            c"%s".as_ptr(),
            message.as_ptr(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_id_layout_and_equality() {
        assert_eq!(TraceId::BYTE_LEN, 16);
        let a = TraceId::default();
        let b = TraceId::from_raw(a.into_raw());
        assert_eq!(a, b);
        assert_eq!(a.as_raw().valid(), 0);
    }
}
