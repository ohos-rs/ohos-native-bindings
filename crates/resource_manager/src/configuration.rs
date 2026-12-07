#![allow(non_upper_case_globals)]

use std::ffi::CStr;
use std::ptr;

use ohos_enum_derive::EnumFrom;
use ohos_resource_manager_sys::{
    ResourceManager_ColorMode, ResourceManager_ColorMode_COLOR_MODE_DARK,
    ResourceManager_ColorMode_COLOR_MODE_LIGHT, ResourceManager_Configuration,
    ResourceManager_DeviceType, ResourceManager_DeviceType_DEVICE_TYPE_2IN1,
    ResourceManager_DeviceType_DEVICE_TYPE_CAR, ResourceManager_DeviceType_DEVICE_TYPE_PC,
    ResourceManager_DeviceType_DEVICE_TYPE_PHONE, ResourceManager_DeviceType_DEVICE_TYPE_TABLET,
    ResourceManager_DeviceType_DEVICE_TYPE_TV, ResourceManager_DeviceType_DEVICE_TYPE_WEARABLE,
    ResourceManager_Direction, ResourceManager_Direction_DIRECTION_HORIZONTAL,
    ResourceManager_Direction_DIRECTION_VERTICAL, ResourceManager_ErrorCode,
    ResourceManager_ErrorCode_SUCCESS,
};

use crate::{RawFileError, ScreenDensity};

/// Screen orientation reported by OpenHarmony resource configuration (API 12+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(ResourceManager_Direction, "ResourceManager_Direction_DIRECTION_")]
pub enum Direction {
    Vertical,
    Horizontal,
    #[fallback]
    Unknown(ResourceManager_Direction),
}

/// System color mode reported by OpenHarmony resource configuration (API 12+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(ResourceManager_ColorMode, "ResourceManager_ColorMode_COLOR_MODE_")]
pub enum ColorMode {
    Dark,
    Light,
    #[fallback]
    Unknown(ResourceManager_ColorMode),
}

/// Device form factor reported by OpenHarmony resource configuration (API 12+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(ResourceManager_DeviceType, "ResourceManager_DeviceType_DEVICE_TYPE_")]
pub enum DeviceType {
    Phone,
    Tablet,
    Car,
    Pc,
    Tv,
    Wearable,
    #[suffix("2IN1")]
    TwoInOne,
    #[fallback]
    Unknown(ResourceManager_DeviceType),
}

/// Owned snapshot of OpenHarmony `ResourceManager_Configuration` (API 12+).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// Screen orientation.
    pub direction: Direction,
    /// Language, script, country or region (for example, `"zh_Hans_CN"`).
    pub locale: Option<String>,
    /// Device form factor.
    pub device_type: DeviceType,
    /// Parsed [`ScreenDensity`] when [`Self::raw_screen_density`] matches a known DPI bucket.
    ///
    /// Note that `OH_ResourceManager_GetConfiguration` (API 12, deprecated in API 20) reports
    /// `screenDensity` as `dpi / 160` rounded to an integer, whereas
    /// `OH_ResourceManager_GetResourceConfiguration` (API 20+) reports the [`ScreenDensity`]
    /// DPI bucket directly.
    pub screen_density: Option<ScreenDensity>,
    /// Raw `screenDensity` value returned by OpenHarmony.
    pub raw_screen_density: u32,
    /// System color mode (dark or light).
    pub color_mode: ColorMode,
    /// Mobile country code (MCC).
    pub mcc: u32,
    /// Mobile network code (MNC).
    pub mnc: u32,
}

impl Configuration {
    /// Copies fields out of a populated native `ResourceManager_Configuration`.
    ///
    /// # Safety
    ///
    /// If `raw.locale` is non-null, it must point to a valid NUL-terminated C string for the
    /// duration of this call.
    pub(crate) unsafe fn from_raw(raw: &ResourceManager_Configuration) -> Self {
        let locale = if raw.locale.is_null() {
            None
        } else {
            Some(
                unsafe { CStr::from_ptr(raw.locale) }
                    .to_string_lossy()
                    .into_owned(),
            )
        };
        Self {
            direction: Direction::from(raw.direction),
            locale,
            device_type: DeviceType::from(raw.deviceType),
            screen_density: ScreenDensity::from_raw(raw.screenDensity),
            raw_screen_density: raw.screenDensity,
            color_mode: ColorMode::from(raw.colorMode),
            mcc: raw.mcc,
            mnc: raw.mnc,
        }
    }
}

fn empty_raw_configuration() -> ResourceManager_Configuration {
    ResourceManager_Configuration {
        direction: 0,
        locale: ptr::null_mut(),
        deviceType: 0,
        screenDensity: 0,
        colorMode: 0,
        mcc: 0,
        mnc: 0,
        reserved: [0; 20],
    }
}

struct ConfigurationGuard<R: FnOnce(&mut ResourceManager_Configuration)> {
    raw: ResourceManager_Configuration,
    release: Option<R>,
}

impl<R: FnOnce(&mut ResourceManager_Configuration)> Drop for ConfigurationGuard<R> {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release(&mut self.raw);
        }
    }
}

pub(crate) fn read_configuration_with<Q, R>(
    operation: &str,
    query: Q,
    release: R,
) -> Result<Configuration, RawFileError>
where
    Q: FnOnce(&mut ResourceManager_Configuration) -> ResourceManager_ErrorCode,
    R: FnOnce(&mut ResourceManager_Configuration),
{
    let mut raw = empty_raw_configuration();
    let code = query(&mut raw);
    if code != ResourceManager_ErrorCode_SUCCESS {
        return Err(RawFileError::FfiInnerError(format!(
            "{operation} failed: {code}"
        )));
    }
    let guard = ConfigurationGuard {
        raw,
        release: Some(release),
    };
    // SAFETY: `query` succeeded and populated `guard.raw`, which remains valid until `guard` drops.
    let config = unsafe { Configuration::from_raw(&guard.raw) };
    drop(guard);
    Ok(config)
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ohos_resource_manager_sys::{
        ResourceManager_ErrorCode_ERROR_CODE_SYSTEM_RES_MANAGER_GET_FAILED,
        ScreenDensity_SCREEN_XXLDPI,
    };

    use super::*;

    #[test]
    fn round_trips_configuration_enums_and_preserves_unknowns() {
        for (raw, dir) in [
            (
                ResourceManager_Direction_DIRECTION_VERTICAL,
                Direction::Vertical,
            ),
            (
                ResourceManager_Direction_DIRECTION_HORIZONTAL,
                Direction::Horizontal,
            ),
            (99, Direction::Unknown(99)),
        ] {
            assert_eq!(Direction::from(raw), dir);
            assert_eq!(ResourceManager_Direction::from(dir), raw);
        }

        for (raw, mode) in [
            (ResourceManager_ColorMode_COLOR_MODE_DARK, ColorMode::Dark),
            (ResourceManager_ColorMode_COLOR_MODE_LIGHT, ColorMode::Light),
            (7, ColorMode::Unknown(7)),
        ] {
            assert_eq!(ColorMode::from(raw), mode);
            assert_eq!(ResourceManager_ColorMode::from(mode), raw);
        }

        for (raw, device) in [
            (
                ResourceManager_DeviceType_DEVICE_TYPE_PHONE,
                DeviceType::Phone,
            ),
            (
                ResourceManager_DeviceType_DEVICE_TYPE_TABLET,
                DeviceType::Tablet,
            ),
            (ResourceManager_DeviceType_DEVICE_TYPE_CAR, DeviceType::Car),
            (ResourceManager_DeviceType_DEVICE_TYPE_PC, DeviceType::Pc),
            (ResourceManager_DeviceType_DEVICE_TYPE_TV, DeviceType::Tv),
            (
                ResourceManager_DeviceType_DEVICE_TYPE_WEARABLE,
                DeviceType::Wearable,
            ),
            (
                ResourceManager_DeviceType_DEVICE_TYPE_2IN1,
                DeviceType::TwoInOne,
            ),
            (42, DeviceType::Unknown(42)),
        ] {
            assert_eq!(DeviceType::from(raw), device);
            assert_eq!(ResourceManager_DeviceType::from(device), raw);
        }

        assert_eq!(
            Direction::try_from_raw(ResourceManager_Direction_DIRECTION_VERTICAL),
            Some(Direction::Vertical)
        );
        assert_eq!(Direction::try_from_raw(99), None);
        assert_eq!(
            ColorMode::try_from_raw(ResourceManager_ColorMode_COLOR_MODE_DARK),
            Some(ColorMode::Dark)
        );
        assert_eq!(ColorMode::try_from_raw(7), None);
        assert_eq!(
            DeviceType::try_from_raw(ResourceManager_DeviceType_DEVICE_TYPE_2IN1),
            Some(DeviceType::TwoInOne)
        );
        assert_eq!(DeviceType::try_from_raw(42), None);

        assert_eq!(
            ScreenDensity::from_raw(ScreenDensity_SCREEN_XXLDPI),
            Some(ScreenDensity::ScreenXXLDPI)
        );
        assert_eq!(ScreenDensity::from_raw(3), None);
    }

    #[test]
    fn read_configuration_releases_on_success_and_skips_release_on_error() {
        let locale = CString::new("zh_Hans_CN").unwrap();
        let released = AtomicUsize::new(0);
        let config = read_configuration_with(
            "GetResourceConfiguration",
            |out| {
                out.direction = ResourceManager_Direction_DIRECTION_HORIZONTAL;
                out.locale = locale.as_ptr() as *mut _;
                out.deviceType = ResourceManager_DeviceType_DEVICE_TYPE_2IN1;
                out.screenDensity = ScreenDensity_SCREEN_XXLDPI;
                out.colorMode = ResourceManager_ColorMode_COLOR_MODE_DARK;
                out.mcc = 460;
                out.mnc = 1;
                ResourceManager_ErrorCode_SUCCESS
            },
            |cfg| {
                assert!(!cfg.locale.is_null());
                released.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap();

        assert_eq!(released.load(Ordering::SeqCst), 1);
        assert_eq!(config.direction, Direction::Horizontal);
        assert_eq!(config.locale.as_deref(), Some("zh_Hans_CN"));
        assert_eq!(config.device_type, DeviceType::TwoInOne);
        assert_eq!(config.screen_density, Some(ScreenDensity::ScreenXXLDPI));
        assert_eq!(config.raw_screen_density, ScreenDensity_SCREEN_XXLDPI);
        assert_eq!(config.color_mode, ColorMode::Dark);
        assert_eq!(config.mcc, 460);
        assert_eq!(config.mnc, 1);

        let err_released = AtomicUsize::new(0);
        let err = read_configuration_with(
            "GetConfiguration",
            |_| ResourceManager_ErrorCode_ERROR_CODE_SYSTEM_RES_MANAGER_GET_FAILED,
            |_| {
                err_released.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap_err();
        assert_eq!(err_released.load(Ordering::SeqCst), 0);
        assert!(err.to_string().contains("GetConfiguration failed"));
    }

    #[test]
    fn handles_null_locale_and_deprecated_integer_density() {
        let config = read_configuration_with(
            "GetConfiguration",
            |out| {
                out.locale = ptr::null_mut();
                out.screenDensity = 3; // dpi / 160 from deprecated GetConfiguration
                ResourceManager_ErrorCode_SUCCESS
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(config.locale, None);
        assert_eq!(config.screen_density, None);
        assert_eq!(config.raw_screen_density, 3);
    }
}
