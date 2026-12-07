use ohos_resource_manager_sys::{
    ScreenDensity_SCREEN_LDPI, ScreenDensity_SCREEN_MDPI, ScreenDensity_SCREEN_SDPI,
    ScreenDensity_SCREEN_XLDPI, ScreenDensity_SCREEN_XXLDPI, ScreenDensity_SCREEN_XXXLDPI,
};

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Default)]
pub enum ScreenDensity {
    #[default]
    Current,
    ScreenSDPI,
    ScreenMDPI,
    ScreenLDPI,
    ScreenXLDPI,
    ScreenXXLDPI,
    ScreenXXXLDPI,
}

impl ScreenDensity {
    /// Converts a raw OpenHarmony `ScreenDensity` DPI bucket into a known [`ScreenDensity`].
    #[allow(non_upper_case_globals)]
    pub fn from_raw(value: ohos_resource_manager_sys::ScreenDensity) -> Option<Self> {
        match value {
            0 => Some(Self::Current),
            ScreenDensity_SCREEN_SDPI => Some(Self::ScreenSDPI),
            ScreenDensity_SCREEN_MDPI => Some(Self::ScreenMDPI),
            ScreenDensity_SCREEN_LDPI => Some(Self::ScreenLDPI),
            ScreenDensity_SCREEN_XLDPI => Some(Self::ScreenXLDPI),
            ScreenDensity_SCREEN_XXLDPI => Some(Self::ScreenXXLDPI),
            ScreenDensity_SCREEN_XXXLDPI => Some(Self::ScreenXXXLDPI),
            _ => None,
        }
    }
}

impl From<ScreenDensity> for ohos_resource_manager_sys::ScreenDensity {
    fn from(value: ScreenDensity) -> Self {
        match value {
            ScreenDensity::Current => 0 as ohos_resource_manager_sys::ScreenDensity,
            ScreenDensity::ScreenMDPI => ScreenDensity_SCREEN_MDPI,
            ScreenDensity::ScreenSDPI => ScreenDensity_SCREEN_SDPI,
            ScreenDensity::ScreenLDPI => ScreenDensity_SCREEN_LDPI,
            ScreenDensity::ScreenXLDPI => ScreenDensity_SCREEN_XLDPI,
            ScreenDensity::ScreenXXLDPI => ScreenDensity_SCREEN_XXLDPI,
            ScreenDensity::ScreenXXXLDPI => ScreenDensity_SCREEN_XXXLDPI,
        }
    }
}

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Default)]
pub enum IconType {
    #[default]
    Current,
    Theme,
    Dynamic,
}

impl From<IconType> for u32 {
    fn from(value: IconType) -> Self {
        match value {
            IconType::Current => 0,
            IconType::Theme => 1,
            IconType::Dynamic => 2,
        }
    }
}
