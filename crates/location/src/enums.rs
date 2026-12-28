use crate::sys::*;
use ohos_enum_derive::EnumFrom;

/// Locating use scenarios.
///
/// Setting a use scene on [`crate::LocationRequestConfig`] takes precedence over
/// [`PowerConsumptionScene`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(Location_UseScene, "Location_UseScene_LOCATION_USE_SCENE_")]
pub enum UseScene {
    Navigation,
    Sport,
    Transport,
    DailyLifeService,
}

/// Power consumption scenarios for locating requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(
    Location_PowerConsumptionScene,
    "Location_PowerConsumptionScene_LOCATION_"
)]
pub enum PowerConsumptionScene {
    HighPowerConsumption,
    LowPowerConsumption,
    NoPowerConsumption,
}

/// Positioning technology that produced a location fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumFrom)]
#[config(Location_SourceType, "Location_SourceType_LOCATION_SOURCE_TYPE_")]
pub enum SourceType {
    Gnss,
    Network,
    Indoor,
    Rtk,
    #[fallback]
    Other(u32),
}
