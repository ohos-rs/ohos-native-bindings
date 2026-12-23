use once_cell::sync::Lazy;

use crate::SysConfig;

pub const PREFERENCES: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-preferences-sys",
    baseline: "13",
    headers: vec![
        "database/preferences/oh_preferences.h",
        "database/preferences/oh_preferences_err_code.h",
        "database/preferences/oh_preferences_option.h",
        "database/preferences/oh_preferences_value.h",
    ],
    white_list: vec![
        "OH_Preferences.*",
        "Preferences_StorageType",
        "Preference_ValueType",
    ],
    block_list: vec![],
    dynamic_library: vec!["ohpreferences"],
    extra: r##"#[cfg(target_env = "ohos")]"##,
});
