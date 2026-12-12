use once_cell::sync::Lazy;

use super::SysConfig;

pub const VSYNC: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-native-vsync-sys",
    baseline: "12",
    headers: vec!["native_vsync/native_vsync.h"],
    white_list: vec!["OH_.*"],
    block_list: vec![],
    dynamic_library: vec!["native_vsync"],
    extra: "",
});
