use once_cell::sync::Lazy;

use super::SysConfig;

// ohos-hilog-sys already exists
pub const HILOG: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-hilogs-sys",
    baseline: "12",
    headers: vec!["hilog/log.h"],
    white_list: vec!["Log.*", "OH.*", "LOG.*"],
    block_list: vec![],
    dynamic_library: vec!["hilog_ndk.z"],
    extra: "",
});
