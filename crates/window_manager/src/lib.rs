mod error;
#[cfg(feature = "api-26")]
mod frame_metrics;
#[cfg(feature = "input")]
mod key_event;
mod manager;
#[cfg(feature = "input")]
mod mouse_event;
#[cfg(feature = "input")]
mod touch_event;
mod types;
mod window;

#[cfg(feature = "api-24")]
mod density;

#[cfg(feature = "api-24")]
pub use density::DensityInfo;
#[cfg(feature = "api-24")]
pub use density::{DensityInfoChangeCallback, DensityInfoRef, RawDensityInfo};
pub use error::{Error, Result};
#[cfg(feature = "api-26")]
pub use frame_metrics::{FrameMetrics, FrameMetricsMeasuredCallback, RawFrameMetrics};
#[cfg(feature = "input")]
pub use key_event::{KeyAction, KeyEventRef};
pub use manager::WindowManager;
#[cfg(feature = "api-21")]
pub use manager::{MainWindowSnapshotCallback, RawPixelMap, WindowSnapshotConfig};
#[cfg(feature = "input")]
pub use mouse_event::{MouseAction, MouseAxis, MouseButton, MouseEventRef};
#[cfg(feature = "api-15")]
pub use ohos_image_native_binding::PixelMapNativeHandle;
pub use ohos_native_window_manager_sys::Input_KeyEvent;
#[cfg(feature = "api-15")]
pub use ohos_native_window_manager_sys::{Input_MouseEvent, Input_TouchEvent};
#[cfg(feature = "input")]
pub use touch_event::{TouchAction, TouchEventRef};
#[cfg(feature = "api-21")]
pub use types::MainWindowInfo;
#[cfg(feature = "api-15")]
pub use types::{AvoidArea, AvoidAreaType, Rect, WindowProperties, WindowType};
pub use window::{KeyEventFilter, Window};
#[cfg(feature = "api-15")]
pub use window::{MouseEventFilter, TouchEventFilter};
