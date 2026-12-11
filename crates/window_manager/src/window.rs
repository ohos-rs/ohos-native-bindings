use ohos_native_window_manager_sys::{
    Input_KeyEvent, OH_NativeWindowManager_KeyEventFilter,
    OH_NativeWindowManager_RegisterKeyEventFilter, OH_NativeWindowManager_UnregisterKeyEventFilter,
};

#[cfg(feature = "input")]
use std::collections::HashMap;
#[cfg(feature = "api-15")]
use std::ffi::CString;
#[cfg(feature = "api-15")]
use std::mem::MaybeUninit;
#[cfg(feature = "input")]
use std::panic::{catch_unwind, AssertUnwindSafe};
#[cfg(feature = "api-20")]
use std::ptr::NonNull;
#[cfg(feature = "input")]
use std::sync::{Arc, LazyLock, RwLock};

#[cfg(feature = "api-15")]
use ohos_image_native_binding::PixelMapNativeHandle;
#[cfg(feature = "api-20")]
use ohos_native_window_manager_sys::OH_WindowManager_InjectTouchEvent;
#[cfg(feature = "api-15")]
use ohos_native_window_manager_sys::{
    Input_MouseEvent, Input_TouchEvent, OH_NativeWindowManager_MouseEventFilter,
    OH_NativeWindowManager_RegisterMouseEventFilter,
    OH_NativeWindowManager_RegisterTouchEventFilter, OH_NativeWindowManager_TouchEventFilter,
    OH_NativeWindowManager_UnregisterMouseEventFilter,
    OH_NativeWindowManager_UnregisterTouchEventFilter, OH_WindowManager_GetWindowAvoidArea,
    OH_WindowManager_GetWindowProperties, OH_WindowManager_IsWindowShown,
    OH_WindowManager_SetWindowBackgroundColor, OH_WindowManager_SetWindowBrightness,
    OH_WindowManager_SetWindowFocusable, OH_WindowManager_SetWindowKeepScreenOn,
    OH_WindowManager_SetWindowNavigationBarEnabled, OH_WindowManager_SetWindowPrivacyMode,
    OH_WindowManager_SetWindowStatusBarColor, OH_WindowManager_SetWindowStatusBarEnabled,
    OH_WindowManager_SetWindowTouchable, OH_WindowManager_ShowWindow, OH_WindowManager_Snapshot,
    WindowManager_AvoidArea, WindowManager_WindowProperties,
};
#[cfg(feature = "api-26")]
use ohos_native_window_manager_sys::{
    OH_NativeWindowManager_GetKeyEventFilter, OH_NativeWindowManager_GetMouseEventFilter,
    OH_NativeWindowManager_GetTouchEventFilter,
    OH_WindowManager_RegisterFrameMetricsMeasuredCallback,
    OH_WindowManager_UnregisterFrameMetricsMeasuredCallback,
};
#[cfg(feature = "api-22")]
use ohos_native_window_manager_sys::{OH_WindowManager_LockCursor, OH_WindowManager_UnlockCursor};

#[cfg(feature = "api-15")]
use crate::error::{check, Error};
use crate::error::{check_status, Result};
#[cfg(feature = "api-15")]
use crate::types::{AvoidArea, AvoidAreaType, WindowProperties};
#[cfg(feature = "api-26")]
use crate::FrameMetricsMeasuredCallback;
#[cfg(feature = "input")]
use crate::{KeyEventRef, MouseEventRef, TouchEventRef};

pub type KeyEventFilter = unsafe extern "C" fn(*mut Input_KeyEvent) -> bool;
#[cfg(feature = "api-15")]
pub type MouseEventFilter = unsafe extern "C" fn(*mut Input_MouseEvent) -> bool;
#[cfg(feature = "api-15")]
pub type TouchEventFilter = unsafe extern "C" fn(*mut Input_TouchEvent) -> bool;

#[cfg(feature = "input")]
type SharedKeyFilter = Arc<dyn Fn(KeyEventRef<'_>) -> bool + Send + Sync>;
#[cfg(feature = "input")]
type SharedMouseFilter = Arc<dyn Fn(MouseEventRef<'_>) -> bool + Send + Sync>;
#[cfg(feature = "input")]
type SharedTouchFilter = Arc<dyn Fn(TouchEventRef<'_>) -> bool + Send + Sync>;

#[cfg(feature = "input")]
static KEY_FILTERS: LazyLock<RwLock<HashMap<i32, SharedKeyFilter>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));
#[cfg(feature = "input")]
static MOUSE_FILTERS: LazyLock<RwLock<HashMap<i32, SharedMouseFilter>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));
#[cfg(feature = "input")]
static TOUCH_FILTERS: LazyLock<RwLock<HashMap<i32, SharedTouchFilter>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

#[cfg(feature = "input")]
unsafe extern "C" fn key_event_trampoline(raw: *mut Input_KeyEvent) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `raw` is borrowed only for the duration of this native filter callback.
        let Some(event) = (unsafe { KeyEventRef::from_raw(raw) }) else {
            return false;
        };
        let callback = KEY_FILTERS
            .read()
            .ok()
            .and_then(|map| map.get(&event.window_id()).cloned());
        callback.is_some_and(|filter| filter(event))
    }))
    .unwrap_or(false)
}

#[cfg(feature = "input")]
unsafe extern "C" fn mouse_event_trampoline(raw: *mut Input_MouseEvent) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `raw` is borrowed only for the duration of this native filter callback.
        let Some(event) = (unsafe { MouseEventRef::from_raw(raw) }) else {
            return false;
        };
        let callback = MOUSE_FILTERS
            .read()
            .ok()
            .and_then(|map| map.get(&event.window_id()).cloned());
        callback.is_some_and(|filter| filter(event))
    }))
    .unwrap_or(false)
}

#[cfg(feature = "input")]
unsafe extern "C" fn touch_event_trampoline(raw: *mut Input_TouchEvent) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `raw` is borrowed only for the duration of this native filter callback.
        let Some(event) = (unsafe { TouchEventRef::from_raw(raw) }) else {
            return false;
        };
        let callback = TOUCH_FILTERS
            .read()
            .ok()
            .and_then(|map| map.get(&event.window_id()).cloned());
        callback.is_some_and(|filter| filter(event))
    }))
    .unwrap_or(false)
}

/// A borrowed handle to a window managed by OpenHarmony.
///
/// This type does not own or destroy the native window. Its ID must come from
/// the ArkTS window properties or another trusted platform API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Window {
    id: i32,
}

impl Window {
    pub const fn from_id(id: i32) -> Self {
        Self { id }
    }

    pub const fn id(self) -> i32 {
        self.id
    }

    pub fn register_key_event_filter(self, filter: KeyEventFilter) -> Result<()> {
        let status = unsafe {
            OH_NativeWindowManager_RegisterKeyEventFilter(
                self.id,
                Some(filter) as OH_NativeWindowManager_KeyEventFilter,
            )
        };
        check_status(status)?;
        #[cfg(feature = "input")]
        if !std::ptr::fn_addr_eq(filter, key_event_trampoline as KeyEventFilter) {
            if let Ok(mut map) = KEY_FILTERS.write() {
                map.remove(&self.id);
            }
        }
        Ok(())
    }

    pub fn unregister_key_event_filter(self) -> Result<()> {
        #[cfg(feature = "input")]
        if let Ok(mut map) = KEY_FILTERS.write() {
            map.remove(&self.id);
        }
        check_status(unsafe { OH_NativeWindowManager_UnregisterKeyEventFilter(self.id) })
    }

    /// Registers a safe Rust closure to observe or filter key events for this window (`@since 15`).
    ///
    /// Returning `true` intercepts the event; returning `false` lets normal dispatch continue.
    #[cfg(feature = "input")]
    pub fn on_key_event<F>(self, filter: F) -> Result<()>
    where
        F: Fn(KeyEventRef<'_>) -> bool + Send + Sync + 'static,
    {
        let previous = KEY_FILTERS
            .write()
            .ok()
            .and_then(|mut map| map.insert(self.id, Arc::new(filter)));
        let status = unsafe {
            OH_NativeWindowManager_RegisterKeyEventFilter(
                self.id,
                Some(key_event_trampoline as KeyEventFilter),
            )
        };
        match check_status(status) {
            Ok(()) => Ok(()),
            Err(error) => {
                if let Ok(mut map) = KEY_FILTERS.write() {
                    match previous {
                        Some(prev) => {
                            map.insert(self.id, prev);
                        }
                        None => {
                            map.remove(&self.id);
                        }
                    }
                }
                Err(error)
            }
        }
    }

    /// Unregisters a key-event filter previously installed on this window (`@since 15`).
    #[cfg(feature = "input")]
    pub fn clear_key_event_filter(self) -> Result<()> {
        self.unregister_key_event_filter()
    }

    #[cfg(feature = "api-15")]
    pub fn set_status_bar_enabled(self, enabled: bool, animate: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowStatusBarEnabled(self.id, enabled, animate) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_status_bar_color(self, argb: u32) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowStatusBarColor(self.id, argb as i32) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_navigation_bar_enabled(self, enabled: bool, animate: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowNavigationBarEnabled(self.id, enabled, animate) })
    }

    #[cfg(feature = "api-15")]
    pub fn avoid_area(self, area_type: AvoidAreaType) -> Result<AvoidArea> {
        let mut raw = MaybeUninit::<WindowManager_AvoidArea>::uninit();
        check(unsafe {
            OH_WindowManager_GetWindowAvoidArea(self.id, area_type.into(), raw.as_mut_ptr())
        })?;
        Ok(unsafe { raw.assume_init() }.into())
    }

    #[cfg(feature = "api-15")]
    pub fn is_shown(self) -> Result<bool> {
        let mut shown = false;
        check(unsafe { OH_WindowManager_IsWindowShown(self.id, &mut shown) })?;
        Ok(shown)
    }

    #[cfg(feature = "api-15")]
    pub fn show(self) -> Result<()> {
        check(unsafe { OH_WindowManager_ShowWindow(self.id) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_touchable(self, touchable: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowTouchable(self.id, touchable) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_focusable(self, focusable: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowFocusable(self.id, focusable) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_background_color(self, color: &str) -> Result<()> {
        let color = c_string(color)?;
        check(unsafe { OH_WindowManager_SetWindowBackgroundColor(self.id, color.as_ptr()) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_brightness(self, brightness: f32) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowBrightness(self.id, brightness) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_keep_screen_on(self, keep_screen_on: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowKeepScreenOn(self.id, keep_screen_on) })
    }

    #[cfg(feature = "api-15")]
    pub fn set_privacy_mode(self, privacy: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_SetWindowPrivacyMode(self.id, privacy) })
    }

    #[cfg(feature = "api-15")]
    pub fn properties(self) -> Result<WindowProperties> {
        let mut raw = MaybeUninit::<WindowManager_WindowProperties>::uninit();
        check(unsafe { OH_WindowManager_GetWindowProperties(self.id, raw.as_mut_ptr()) })?;
        Ok(unsafe { raw.assume_init() }.into())
    }

    #[cfg(feature = "api-15")]
    pub fn snapshot(self, pixel_map: PixelMapNativeHandle) -> Result<()> {
        check(unsafe { OH_WindowManager_Snapshot(self.id, pixel_map.as_raw().cast()) })
    }

    #[cfg(feature = "api-15")]
    pub fn register_mouse_event_filter(self, filter: MouseEventFilter) -> Result<()> {
        let status = unsafe {
            OH_NativeWindowManager_RegisterMouseEventFilter(
                self.id,
                Some(filter) as OH_NativeWindowManager_MouseEventFilter,
            )
        };
        check_status(status)?;
        #[cfg(feature = "input")]
        if !std::ptr::fn_addr_eq(filter, mouse_event_trampoline as MouseEventFilter) {
            if let Ok(mut map) = MOUSE_FILTERS.write() {
                map.remove(&self.id);
            }
        }
        Ok(())
    }

    #[cfg(feature = "api-15")]
    pub fn unregister_mouse_event_filter(self) -> Result<()> {
        #[cfg(feature = "input")]
        if let Ok(mut map) = MOUSE_FILTERS.write() {
            map.remove(&self.id);
        }
        check_status(unsafe { OH_NativeWindowManager_UnregisterMouseEventFilter(self.id) })
    }

    /// Registers a safe Rust closure to observe or filter mouse events for this window (`@since 15`).
    ///
    /// Returning `true` intercepts the event; returning `false` lets normal dispatch continue.
    #[cfg(feature = "input")]
    pub fn on_mouse_event<F>(self, filter: F) -> Result<()>
    where
        F: Fn(MouseEventRef<'_>) -> bool + Send + Sync + 'static,
    {
        let previous = MOUSE_FILTERS
            .write()
            .ok()
            .and_then(|mut map| map.insert(self.id, Arc::new(filter)));
        let status = unsafe {
            OH_NativeWindowManager_RegisterMouseEventFilter(
                self.id,
                Some(mouse_event_trampoline as MouseEventFilter),
            )
        };
        match check_status(status) {
            Ok(()) => Ok(()),
            Err(error) => {
                if let Ok(mut map) = MOUSE_FILTERS.write() {
                    match previous {
                        Some(prev) => {
                            map.insert(self.id, prev);
                        }
                        None => {
                            map.remove(&self.id);
                        }
                    }
                }
                Err(error)
            }
        }
    }

    /// Unregisters a mouse-event filter previously installed on this window (`@since 15`).
    #[cfg(feature = "input")]
    pub fn clear_mouse_event_filter(self) -> Result<()> {
        self.unregister_mouse_event_filter()
    }

    #[cfg(feature = "api-15")]
    pub fn register_touch_event_filter(self, filter: TouchEventFilter) -> Result<()> {
        let status = unsafe {
            OH_NativeWindowManager_RegisterTouchEventFilter(
                self.id,
                Some(filter) as OH_NativeWindowManager_TouchEventFilter,
            )
        };
        check_status(status)?;
        #[cfg(feature = "input")]
        if !std::ptr::fn_addr_eq(filter, touch_event_trampoline as TouchEventFilter) {
            if let Ok(mut map) = TOUCH_FILTERS.write() {
                map.remove(&self.id);
            }
        }
        Ok(())
    }

    #[cfg(feature = "api-15")]
    pub fn unregister_touch_event_filter(self) -> Result<()> {
        #[cfg(feature = "input")]
        if let Ok(mut map) = TOUCH_FILTERS.write() {
            map.remove(&self.id);
        }
        check_status(unsafe { OH_NativeWindowManager_UnregisterTouchEventFilter(self.id) })
    }

    /// Registers a safe Rust closure to observe or filter touch events for this window (`@since 15`).
    ///
    /// Returning `true` intercepts the event; returning `false` lets normal dispatch continue.
    #[cfg(feature = "input")]
    pub fn on_touch_event<F>(self, filter: F) -> Result<()>
    where
        F: Fn(TouchEventRef<'_>) -> bool + Send + Sync + 'static,
    {
        let previous = TOUCH_FILTERS
            .write()
            .ok()
            .and_then(|mut map| map.insert(self.id, Arc::new(filter)));
        let status = unsafe {
            OH_NativeWindowManager_RegisterTouchEventFilter(
                self.id,
                Some(touch_event_trampoline as TouchEventFilter),
            )
        };
        match check_status(status) {
            Ok(()) => Ok(()),
            Err(error) => {
                if let Ok(mut map) = TOUCH_FILTERS.write() {
                    match previous {
                        Some(prev) => {
                            map.insert(self.id, prev);
                        }
                        None => {
                            map.remove(&self.id);
                        }
                    }
                }
                Err(error)
            }
        }
    }

    /// Unregisters a touch-event filter previously installed on this window (`@since 15`).
    #[cfg(feature = "input")]
    pub fn clear_touch_event_filter(self) -> Result<()> {
        self.unregister_touch_event_filter()
    }

    /// Injects a native touch event into this window.
    ///
    /// # Safety
    ///
    /// `event` must point to a live `Input_TouchEvent` created by the
    /// multimodal input API and must remain valid for the duration of the call.
    #[cfg(feature = "api-20")]
    pub unsafe fn inject_touch_event(
        self,
        event: NonNull<Input_TouchEvent>,
        window_x: i32,
        window_y: i32,
    ) -> Result<()> {
        check(unsafe {
            OH_WindowManager_InjectTouchEvent(self.id, event.as_ptr(), window_x, window_y)
        })
    }

    #[cfg(feature = "api-22")]
    pub fn lock_cursor(self, follow_movement: bool) -> Result<()> {
        check(unsafe { OH_WindowManager_LockCursor(self.id, follow_movement) })
    }

    #[cfg(feature = "api-22")]
    pub fn unlock_cursor(self) -> Result<()> {
        check(unsafe { OH_WindowManager_UnlockCursor(self.id) })
    }

    #[cfg(feature = "api-26")]
    pub fn key_event_filter(self) -> Result<Option<KeyEventFilter>> {
        let mut filter: OH_NativeWindowManager_KeyEventFilter = None;
        check_status(unsafe { OH_NativeWindowManager_GetKeyEventFilter(self.id, &mut filter) })?;
        Ok(filter)
    }

    #[cfg(feature = "api-26")]
    pub fn mouse_event_filter(self) -> Result<Option<MouseEventFilter>> {
        let mut filter: OH_NativeWindowManager_MouseEventFilter = None;
        check_status(unsafe { OH_NativeWindowManager_GetMouseEventFilter(self.id, &mut filter) })?;
        Ok(filter)
    }

    #[cfg(feature = "api-26")]
    pub fn touch_event_filter(self) -> Result<Option<TouchEventFilter>> {
        let mut filter: OH_NativeWindowManager_TouchEventFilter = None;
        check_status(unsafe { OH_NativeWindowManager_GetTouchEventFilter(self.id, &mut filter) })?;
        Ok(filter)
    }

    #[cfg(feature = "api-26")]
    pub fn register_frame_metrics_measured_callback(
        self,
        callback: FrameMetricsMeasuredCallback,
    ) -> Result<()> {
        check(unsafe {
            OH_WindowManager_RegisterFrameMetricsMeasuredCallback(self.id, Some(callback))
        })
    }

    #[cfg(feature = "api-26")]
    pub fn unregister_frame_metrics_measured_callback(
        self,
        callback: FrameMetricsMeasuredCallback,
    ) -> Result<()> {
        check(unsafe {
            OH_WindowManager_UnregisterFrameMetricsMeasuredCallback(self.id, Some(callback))
        })
    }
}

#[cfg(feature = "api-15")]
fn c_string(value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| Error::InteriorNul)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_window_id() {
        let window = Window::from_id(42);
        assert_eq!(window.id(), 42);
    }

    #[cfg(feature = "api-15")]
    #[test]
    fn validates_strings_before_ffi() {
        assert_eq!(c_string("#ff00ff").unwrap().to_bytes(), b"#ff00ff");
        assert_eq!(c_string("#ff\0ff"), Err(Error::InteriorNul));
    }

    #[cfg(feature = "input")]
    #[test]
    fn event_refs_reject_null_pointers_and_enums_round_trip_with_fallback() {
        use crate::{KeyAction, MouseAction, MouseAxis, MouseButton, TouchAction};

        assert!(unsafe { KeyEventRef::from_raw(std::ptr::null_mut()) }.is_none());
        assert!(unsafe { MouseEventRef::from_raw(std::ptr::null_mut()) }.is_none());
        assert!(unsafe { TouchEventRef::from_raw(std::ptr::null_mut()) }.is_none());

        assert!(!unsafe { key_event_trampoline(std::ptr::null_mut()) });
        assert!(!unsafe { mouse_event_trampoline(std::ptr::null_mut()) });
        assert!(!unsafe { touch_event_trampoline(std::ptr::null_mut()) });

        assert_eq!(KeyAction::from(1_i32), KeyAction::Down);
        assert_eq!(KeyAction::from(99_i32), KeyAction::Other(99));
        assert_eq!(MouseAction::from(1_i32), MouseAction::Move);
        assert_eq!(MouseAction::from(2_i32), MouseAction::ButtonDown);
        assert_eq!(MouseAction::from(-1_i32), MouseAction::Other(-1));
        assert_eq!(MouseButton::from(-1_i32), MouseButton::None);
        assert_eq!(MouseButton::from(0_i32), MouseButton::Left);
        assert_eq!(MouseButton::from(2_i32), MouseButton::Right);
        assert_eq!(MouseButton::from(42_i32), MouseButton::Other(42));
        assert_eq!(MouseAxis::from(0_i32), MouseAxis::ScrollVertical);
        assert_eq!(MouseAxis::from(1_i32), MouseAxis::ScrollHorizontal);
        assert_eq!(MouseAxis::from(7_i32), MouseAxis::Other(7));
        assert_eq!(TouchAction::from(1_i32), TouchAction::Down);
        assert_eq!(TouchAction::from(88_i32), TouchAction::Other(88));
    }
}
