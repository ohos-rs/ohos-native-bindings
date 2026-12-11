use std::{marker::PhantomData, ptr::NonNull};

use crate::Input_MouseEvent;

/// A mouse event borrowed for the duration of a native window-filter callback (`@since 15`).
pub struct MouseEventRef<'event> {
    raw: NonNull<Input_MouseEvent>,
    lifetime: PhantomData<&'event Input_MouseEvent>,
}

impl<'event> MouseEventRef<'event> {
    /// Native mouse cancellation action.
    pub const ACTION_CANCEL: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_CANCEL as i32;
    /// Native mouse pointer movement action.
    pub const ACTION_MOVE: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_MOVE as i32;
    /// Native mouse button press action.
    pub const ACTION_BUTTON_DOWN: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_BUTTON_DOWN as i32;
    /// Native mouse button release action.
    pub const ACTION_BUTTON_UP: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_BUTTON_UP as i32;
    /// Native mouse axis begin action.
    pub const ACTION_AXIS_BEGIN: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_AXIS_BEGIN as i32;
    /// Native mouse axis update action.
    pub const ACTION_AXIS_UPDATE: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_AXIS_UPDATE as i32;
    /// Native mouse axis end action.
    pub const ACTION_AXIS_END: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventAction_MOUSE_ACTION_AXIS_END as i32;

    /// Vertical scroll axis (`InputEvent_MouseAxis`).
    pub const AXIS_SCROLL_VERTICAL: i32 =
        ohos_multi_modal_input_sys::InputEvent_MouseAxis_MOUSE_AXIS_SCROLL_VERTICAL as i32;
    /// Horizontal scroll axis (`InputEvent_MouseAxis`).
    pub const AXIS_SCROLL_HORIZONTAL: i32 =
        ohos_multi_modal_input_sys::InputEvent_MouseAxis_MOUSE_AXIS_SCROLL_HORIZONTAL as i32;

    /// No mouse button.
    pub const BUTTON_NONE: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_NONE;
    /// Primary (left) mouse button.
    pub const BUTTON_LEFT: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_LEFT;
    /// Middle mouse button.
    pub const BUTTON_MIDDLE: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_MIDDLE;
    /// Secondary (right) mouse button.
    pub const BUTTON_RIGHT: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_RIGHT;
    /// Forward navigation mouse button.
    pub const BUTTON_FORWARD: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_FORWARD;
    /// Back navigation mouse button.
    pub const BUTTON_BACK: i32 =
        ohos_multi_modal_input_sys::Input_MouseEventButton_MOUSE_BUTTON_BACK;

    /// Borrows an event supplied by the native window event-filter API.
    ///
    /// # Safety
    ///
    /// A non-null pointer must refer to a live native mouse event for `'event`.
    /// The caller must not destroy or retain it beyond its native callback.
    pub unsafe fn from_raw(raw: *mut Input_MouseEvent) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self {
            raw,
            lifetime: PhantomData,
        })
    }

    /// Returns the unmodified native mouse action (native API 12).
    pub fn action(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventAction(self.raw.as_ptr().cast())
        }
    }

    /// Returns the X coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventDisplayX(self.raw.as_ptr().cast())
        }
    }

    /// Returns the Y coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventDisplayY(self.raw.as_ptr().cast())
        }
    }

    /// Returns the native mouse button identifier (native API 12).
    pub fn button(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventButton(self.raw.as_ptr().cast())
        }
    }

    /// Returns the native mouse scroll axis type (native API 12).
    pub fn axis_type(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventAxisType(self.raw.as_ptr().cast())
        }
    }

    /// Returns the native mouse scroll axis delta (native API 12).
    pub fn axis_value(&self) -> f32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventAxisValue(self.raw.as_ptr().cast())
        }
    }

    /// Returns the monotonic native event time in microseconds (native API 12).
    pub fn action_time(&self) -> i64 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventActionTime(self.raw.as_ptr().cast())
        }
    }

    /// Returns the native window ID associated with this event (API 15+).
    pub fn window_id(&self) -> i32 {
        // SAFETY: both headers declare the same opaque Input_MouseEvent C type;
        // from_raw's caller guarantees its lifetime covers this callback.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventWindowId(self.raw.as_ptr().cast())
        }
    }

    /// Returns the display ID associated with this event (API 15+).
    pub fn display_id(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventDisplayId(self.raw.as_ptr().cast())
        }
    }

    /// Returns the global X coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventGlobalX(self.raw.as_ptr().cast())
        }
    }

    /// Returns the global Y coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe {
            ohos_multi_modal_input_sys::OH_Input_GetMouseEventGlobalY(self.raw.as_ptr().cast())
        }
    }
}
