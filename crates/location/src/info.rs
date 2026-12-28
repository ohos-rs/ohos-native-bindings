use crate::{sys, LocationError, Result, SourceType};
use std::ffi::c_char;
use std::fmt;
use std::marker::PhantomData;
use std::ptr::NonNull;

const INITIAL_ADDITIONAL_INFO_LEN: usize = 256;
const MAX_ADDITIONAL_INFO_LEN: usize = 64 * 1024;

/// Owned basic location information copied from a [`LocationInfo`] update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocationBasicInfo {
    /// Latitude in WGS84 degrees (`-90.0..=90.0`).
    pub latitude: f64,
    /// Longitude in WGS84 degrees (`-180.0..=180.0`).
    pub longitude: f64,
    /// Altitude in meters.
    pub altitude: f64,
    /// Horizontal accuracy in meters.
    pub accuracy: f64,
    /// Speed in meters per second.
    pub speed: f64,
    /// Heading in degrees (`0.0..=360.0`).
    pub direction: f64,
    /// Fix timestamp in milliseconds since Unix epoch.
    pub time_for_fix: i64,
    /// Time since system boot (including deep sleep) in nanoseconds.
    pub time_since_boot: i64,
    /// Vertical accuracy in meters.
    pub altitude_accuracy: f64,
    /// Speed accuracy in meters per second.
    pub speed_accuracy: f64,
    /// Heading accuracy in degrees (`0.0..=360.0`).
    pub direction_accuracy: f64,
    /// Uncertainty of `time_since_boot` in nanoseconds.
    pub uncertainty_of_time_since_boot: i64,
    /// Positioning source technology.
    pub source_type: SourceType,
}

/// Borrowed location update passed to a locating callback.
///
/// The native `Location_Info` object is recycled by LocationKit when the callback
/// returns, so this type is `!Send`, `!Sync`, and cannot be constructed or cloned
/// outside the crate.
pub struct LocationInfo {
    raw: NonNull<sys::Location_Info>,
    _not_send_sync: PhantomData<*mut ()>,
}

impl LocationInfo {
    pub(crate) fn new(raw: NonNull<sys::Location_Info>) -> Self {
        Self {
            raw,
            _not_send_sync: PhantomData,
        }
    }

    /// Copy the basic location fields from this update.
    pub fn basic_info(&self) -> LocationBasicInfo {
        let raw = unsafe { sys::OH_LocationInfo_GetBasicInfo(self.raw.as_ptr()) };
        LocationBasicInfo {
            latitude: raw.latitude,
            longitude: raw.longitude,
            altitude: raw.altitude,
            accuracy: raw.accuracy,
            speed: raw.speed,
            direction: raw.direction,
            time_for_fix: raw.timeForFix,
            time_since_boot: raw.timeSinceBoot,
            altitude_accuracy: raw.altitudeAccuracy,
            speed_accuracy: raw.speedAccuracy,
            direction_accuracy: raw.directionAccuracy,
            uncertainty_of_time_since_boot: raw.uncertaintyOfTimeSinceBoot,
            source_type: SourceType::from(raw.locationSourceType),
        }
    }

    /// Read the JSON-formatted additional information string from this update.
    ///
    /// Starts with a 256-byte buffer and grows up to 64 KiB if LocationKit reports
    /// `LOCATION_INVALID_PARAM` because the buffer is too small.
    pub fn additional_info(&self) -> Result<String> {
        let mut len = INITIAL_ADDITIONAL_INFO_LEN;
        let mut buf = Vec::new();
        loop {
            buf.clear();
            buf.resize(len, 0);
            let status = unsafe {
                sys::OH_LocationInfo_GetAdditionalInfo(
                    self.raw.as_ptr(),
                    buf.as_mut_ptr().cast::<c_char>(),
                    len as u32,
                )
            };
            if status == sys::Location_ResultCode_LOCATION_SUCCESS {
                let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                buf.truncate(end);
                return String::from_utf8(buf)
                    .map_err(|_| LocationError::InvalidOutput("invalid UTF-8"));
            }
            if status == sys::Location_ResultCode_LOCATION_INVALID_PARAM
                && len < MAX_ADDITIONAL_INFO_LEN
            {
                len = (len * 2).min(MAX_ADDITIONAL_INFO_LEN);
                continue;
            }
            return Err(LocationError::Native(status));
        }
    }
}

impl fmt::Debug for LocationInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocationInfo").finish_non_exhaustive()
    }
}
