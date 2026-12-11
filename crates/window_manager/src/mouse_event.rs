use std::{marker::PhantomData, ptr::NonNull};

use ohos_enum_derive::EnumFrom;
use ohos_multi_modal_input_sys::*;

use crate::Input_MouseEvent;

/// Action reported by a native [`MouseEventRef`] (`Input_MouseEventAction`, API 12+).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(Input_MouseEventAction, "Input_MouseEventAction_MOUSE_ACTION_", i32)]
pub enum MouseAction {
    Cancel,
    Move,
    ButtonDown,
    ButtonUp,
    AxisBegin,
    AxisUpdate,
    AxisEnd,
    #[fallback]
    Other(i32),
}

/// Mouse button reported by a native [`MouseEventRef`] (`Input_MouseEventButton`, API 12+).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(Input_MouseEventButton, "Input_MouseEventButton_MOUSE_BUTTON_")]
pub enum MouseButton {
    None,
    Left,
    Middle,
    Right,
    Forward,
    Back,
    #[fallback]
    Other(i32),
}

/// Scroll axis reported by a native [`MouseEventRef`] (`InputEvent_MouseAxis`, API 12+).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumFrom)]
#[config(InputEvent_MouseAxis, "InputEvent_MouseAxis_MOUSE_AXIS_", i32)]
pub enum MouseAxis {
    ScrollVertical,
    ScrollHorizontal,
    #[fallback]
    Other(i32),
}

/// A mouse event borrowed for the duration of a native window-filter callback (`@since 15`).
pub struct MouseEventRef<'event> {
    raw: NonNull<Input_MouseEvent>,
    lifetime: PhantomData<&'event Input_MouseEvent>,
}

impl<'event> MouseEventRef<'event> {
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

    /// Returns the mouse action (native API 12).
    pub fn action(&self) -> MouseAction {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        MouseAction::from(unsafe { OH_Input_GetMouseEventAction(self.raw.as_ptr().cast()) })
    }

    /// Returns the X coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventDisplayX(self.raw.as_ptr().cast()) }
    }

    /// Returns the Y coordinate relative to the upper-left corner of [`Self::display_id`]
    /// in physical pixels (native API 12).
    pub fn display_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventDisplayY(self.raw.as_ptr().cast()) }
    }

    /// Returns the mouse button (native API 12).
    pub fn button(&self) -> MouseButton {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        MouseButton::from(unsafe { OH_Input_GetMouseEventButton(self.raw.as_ptr().cast()) })
    }

    /// Returns the mouse scroll axis type (native API 12).
    pub fn axis_type(&self) -> MouseAxis {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        MouseAxis::from(unsafe { OH_Input_GetMouseEventAxisType(self.raw.as_ptr().cast()) })
    }

    /// Returns the native mouse scroll axis delta (native API 12).
    pub fn axis_value(&self) -> f32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventAxisValue(self.raw.as_ptr().cast()) }
    }

    /// Returns the monotonic native event time in microseconds (native API 12).
    pub fn action_time(&self) -> i64 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventActionTime(self.raw.as_ptr().cast()) }
    }

    /// Returns the native window ID associated with this event (API 15+).
    pub fn window_id(&self) -> i32 {
        // SAFETY: both headers declare the same opaque Input_MouseEvent C type;
        // from_raw's caller guarantees its lifetime covers this callback.
        unsafe { OH_Input_GetMouseEventWindowId(self.raw.as_ptr().cast()) }
    }

    /// Returns the display ID associated with this event (API 15+).
    pub fn display_id(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventDisplayId(self.raw.as_ptr().cast()) }
    }

    /// Returns the global X coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_x(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventGlobalX(self.raw.as_ptr().cast()) }
    }

    /// Returns the global Y coordinate relative to the upper-left corner of the
    /// primary screen in physical pixels (API 20+).
    #[cfg(feature = "api-20")]
    pub fn global_y(&self) -> i32 {
        // SAFETY: from_raw guarantees this callback-borrowed native event is live.
        unsafe { OH_Input_GetMouseEventGlobalY(self.raw.as_ptr().cast()) }
    }
}
