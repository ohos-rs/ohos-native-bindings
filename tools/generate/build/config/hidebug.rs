use once_cell::sync::Lazy;

use super::SysConfig;

pub const HIDEBUG: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-hidebug-sys",
    baseline: "12",
    headers: vec!["hidebug/hidebug.h", "hidebug/hidebug_type.h"],
    white_list: vec![
        "OH_HiDebug_.*",
        "OH_HIDEBUG_.*",
        "HiDebug_.*",
        "HIDEBUG_.*",
        "OH_RES_TYPE_.*",
    ],
    block_list: vec![],
    dynamic_library: vec!["ohhidebug"],
    extra: "",
});
