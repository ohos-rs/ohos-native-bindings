use std::{marker::PhantomData, ptr::NonNull};

use ohos_enum_derive::EnumFrom;
use ohos_multi_modal_input_sys::*;

use crate::Input_KeyEvent;

/// Action reported by a native [`KeyEventRef`] (`Input_KeyEventAction`, API 12+).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(Input_KeyEventAction, "Input_KeyEventAction_KEY_ACTION_", i32)]
pub enum KeyAction {
    Cancel,
    Down,
    Up,
    #[fallback]
    Other(i32),
}

/// A key event borrowed for the duration of a native window-filter callback.
pub struct KeyEventRef<'event> {
    raw: NonNull<Input_KeyEvent>,
    lifetime: PhantomData<&'event Input_KeyEvent>,
}

impl<'event> KeyEventRef<'event> {
    /// Borrows an event supplied by the native window event-filter API.
    ///
    /// # Safety
    ///
    /// A non-null pointer must refer to a live native key event for `'event`.
    /// The caller must not destroy or retain it beyond its native callback.
    pub unsafe fn from_raw(raw: *mut Input_KeyEvent) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self {
            raw,
            lifetime: PhantomData,
        })
    }

    /// Returns the key action (native API 12).
    pub fn action(&self) -> KeyAction {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        KeyAction::from(unsafe { OH_Input_GetKeyEventAction(self.raw.as_ptr().cast()) })
    }

    /// Returns the unmodified native key code, including unknown future codes (native API 12).
    pub fn key_code(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetKeyEventKeyCode(self.raw.as_ptr().cast()) }
    }

    /// Returns the monotonic native event time in microseconds (native API 12).
    /// This accessor does not deduplicate or otherwise interpret timestamps.
    pub fn action_time(&self) -> i64 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetKeyEventActionTime(self.raw.as_ptr().cast()) }
    }

    /// Returns the native window ID associated with this event (API 15+).
    pub fn window_id(&self) -> i32 {
        // SAFETY: both headers declare the same opaque Input_KeyEvent C type;
        // from_raw's caller guarantees its lifetime covers this callback.
        unsafe { OH_Input_GetKeyEventWindowId(self.raw.as_ptr().cast()) }
    }
}
