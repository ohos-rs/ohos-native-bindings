#![doc = include_str!("../README.md")]

pub use ohos_location_sys as sys;

mod enums;
mod error;
mod info;
mod locating;

pub use enums::{PowerConsumptionScene, SourceType, UseScene};
pub use error::{LocationError, Result};
pub use info::{LocationBasicInfo, LocationInfo};
pub use locating::{LocationRequestConfig, LocationSubscription};

use error::check;

/// Check whether the system location switch is currently enabled.
pub fn is_locating_enabled() -> Result<bool> {
    let mut enabled = false;
    check(unsafe { sys::OH_Location_IsLocatingEnabled(&mut enabled) })?;
    Ok(enabled)
}
