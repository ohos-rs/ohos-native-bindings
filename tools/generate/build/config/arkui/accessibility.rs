use once_cell::sync::Lazy;

use crate::SysConfig;

pub const ACCESSIBILITY: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-accessibility-sys",
    baseline: "12",
    headers: vec!["arkui/native_interface_accessibility.h"],
    white_list: vec!["ArkUI_.*", "ARKUI_.*", "OH_.*", "UI_.*", "Hit.*"],
    block_list: vec![
        "napi_.*",
        "ArkUI_ErrorCode",
        ".*UIInputEvent.*",
        "ArkUI_NodeHandle",
        "ArkUI_Node",
        "OH_NativeBuffer",
        "OH_PixelmapNative",
    ],
    dynamic_library: vec!["ace_ndk.z"],
    extra: "\n\n#[cfg(feature = \"api-23\")]\nuse ohos_arkui_input_sys::ArkUI_NodeHandle;",
});
