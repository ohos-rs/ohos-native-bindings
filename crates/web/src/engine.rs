/// Kernel generation reported by the active ArkWeb engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebEngineVersion {
    SystemDefault,
    M114,
    M132,
    M144,
    Evergreen,
    Unknown(u32),
}

impl From<u32> for WebEngineVersion {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::SystemDefault,
            1 => Self::M114,
            2 => Self::M132,
            3 => Self::M144,
            99999 => Self::Evergreen,
            other => Self::Unknown(other),
        }
    }
}

impl From<WebEngineVersion> for u32 {
    fn from(value: WebEngineVersion) -> Self {
        match value {
            WebEngineVersion::SystemDefault => 0,
            WebEngineVersion::M114 => 1,
            WebEngineVersion::M132 => 2,
            WebEngineVersion::M144 => 3,
            WebEngineVersion::Evergreen => 99999,
            WebEngineVersion::Unknown(raw) => raw,
        }
    }
}

impl WebEngineVersion {
    /// Returns the raw `ArkWebEngineVersion` discriminant.
    pub const fn as_raw(self) -> u32 {
        match self {
            Self::SystemDefault => 0,
            Self::M114 => 1,
            Self::M132 => 2,
            Self::M144 => 3,
            Self::Evergreen => 99999,
            Self::Unknown(raw) => raw,
        }
    }
}

/// Queries and configures the native ArkWeb engine without an ArkTS bridge round trip.
pub struct WebEngine;

impl WebEngine {
    /// Requires the `api-20` feature and API 20+ at runtime.
    pub fn active_version() -> WebEngineVersion {
        unsafe { ohos_web_sys::OH_NativeArkWeb_GetActiveWebEngineVersion() }.into()
    }

    /// Sets the active ArkWeb kernel version.
    ///
    /// Must be called before `initializeWebEngine` and before any `Web` component is loaded;
    /// otherwise ArkWeb ignores the setting.
    ///
    /// Requires the `api-20` feature and API 20+ at runtime.
    pub fn set_active_version(version: WebEngineVersion) {
        unsafe { ohos_web_sys::OH_NativeArkWeb_SetActiveWebEngineVersion(version.as_raw()) };
    }

    /// Controls whether calling `CookieManager` delays ArkWeb engine initialization.
    ///
    /// When `lazy` is `true`, accessing `CookieManager` does not eagerly initialize the web
    /// engine; initialization is deferred until `initializeWebEngine` or `Web` creation.
    ///
    /// Requires the `api-22` feature and API 22+ at runtime.
    #[cfg(feature = "api-22")]
    pub fn set_lazy_initialize_in_cookie_manager(lazy: bool) {
        unsafe { ohos_web_sys::OH_NativeArkWeb_LazyInitializeWebEngineInCookieManager(lazy) };
    }

    /// Requires the `api-23` feature and API 23+ at runtime.
    #[cfg(feature = "api-23")]
    pub fn is_evergreen() -> bool {
        unsafe { ohos_web_sys::OH_NativeArkWeb_IsActiveWebEngineEvergreen() }
    }
}

#[cfg(test)]
mod tests {
    use super::WebEngineVersion;

    #[test]
    fn preserves_unknown_future_engine_generations() {
        assert_eq!(WebEngineVersion::from(4), WebEngineVersion::Unknown(4));
        assert_eq!(WebEngineVersion::from(99999), WebEngineVersion::Evergreen);
    }

    #[test]
    fn round_trips_engine_version_discriminants() {
        let cases = [
            (0, WebEngineVersion::SystemDefault),
            (1, WebEngineVersion::M114),
            (2, WebEngineVersion::M132),
            (3, WebEngineVersion::M144),
            (99999, WebEngineVersion::Evergreen),
            (42, WebEngineVersion::Unknown(42)),
            (u32::MAX, WebEngineVersion::Unknown(u32::MAX)),
        ];
        for (raw, version) in cases {
            assert_eq!(WebEngineVersion::from(raw), version);
            assert_eq!(version.as_raw(), raw);
            assert_eq!(u32::from(version), raw);
        }
    }
}
