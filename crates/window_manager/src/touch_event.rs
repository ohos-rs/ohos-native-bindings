use std::{marker::PhantomData, ptr::NonNull};

use crate::Input_TouchEvent;

/// A touch event borrowed for the duration of a native window-filter callback (`@since 15`).
pub struct TouchEventRef<'event> {
    raw: NonNull<Input_TouchEvent>,
    lifetime: PhantomData<&'event Input_TouchEvent>,
}

impl<'event> TouchEventRef<'event> {
    /// Native touch cancellation action.
    pub const ACTION_CANCEL: i32 =
        ohos_multi_modal_input_sys::Input_TouchEventAction_TOUCH_ACTION_CANCEL as i32;
    /// Native touch press action.
    pub const ACTION_DOWN: i32 =
        ohos_multi_modal_input_sys::Input_TouchEventAction_TOUCH_ACTION_DOWN as i32;
    /// Native touch move action.
    pub const ACTION_MOVE: i32 =
        ohos_multi_modal_input_sys::Input_TouchEventAction_TOUCH_ACTION_MOVE as i32;
    /// Native touch release action.
    pub const ACTION_UP: i32 =
        ohos_multi_modal_input_sys::Input_TouchEventAction_TOUCH_ACTION_UP as i32;

    /// Borrows an event supplied by the native window event-filter API.
    ///
    /// # Safety
    ///
    /// A non-null pointer must refer to a live native touch event for `'event`.
    /// The caller must not destroy or retain it beyond its native callback.
    pub unsafe fn from_raw(raw: *mut Input_TouchEvent) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self {
            raw,
            lifetime: PhantomData,
        })
    }

    /// Returns the unmodified native touch action (native API 12).
    pub fn action(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventAction(self.raw.as_ptr().cast())
        }
    }

    /// Returns the finger identifier for this touch event (native API 12).
    pub fn finger_id(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventFingerId(self.raw.as_ptr().cast())
        }
    }

    /// Returns the X coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventDisplayX(self.raw.as_ptr().cast())
        }
    }

    /// Returns the Y coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventDisplayY(self.raw.as_ptr().cast())
        }
    }

    /// Returns the monotonic native event time in microseconds (native API 12).
    pub fn action_time(&self) -> i64 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventActionTime(self.raw.as_ptr().cast())
        }
    }

    /// Returns the native window ID associated with this event (API 15+).
    pub fn window_id(&self) -> i32 {
        // SAFETY: both headers declare the same opaque Input_TouchEvent C type;
        // from_raw's caller guarantees its lifetime covers this callback.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventWindowId(self.raw.as_ptr().cast())
        }
    }

    /// Returns the display ID associated with this event (API 15+).
    pub fn display_id(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventDisplayId(self.raw.as_ptr().cast())
        }
    }

    /// Returns the global X coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventGlobalX(self.raw.as_ptr().cast())
        }
    }

    /// Returns the global Y coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventGlobalY(self.raw.as_ptr().cast())
        }
    }

    /// Returns the touch pressure in `[0.0, 1.0]` (API 24+).
    #[cfg(feature = "api-24")]
    pub fn pressure(&self) -> f64 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventPressure(self.raw.as_ptr().cast())
        }
    }

    /// Returns the window-local X coordinate in physical pixels (API 24+).
    #[cfg(feature = "api-24")]
    pub fn window_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventWindowX(self.raw.as_ptr().cast())
        }
    }

    /// Returns the window-local Y coordinate in physical pixels (API 24+).
    #[cfg(feature = "api-24")]
    pub fn window_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetTouchEventWindowY(self.raw.as_ptr().cast())
        }
    }
}
