use once_cell::sync::Lazy;

use super::super::SysConfig;

pub const USB_DDK: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-usb-ddk-sys",
    baseline: "12",
    headers: vec!["usb/usb_ddk_api.h", "usb/usb_ddk_types.h"],
    white_list: vec!["OH_Usb_.*", "Usb.*", "USB_DDK_.*", "DDK_.*"],
    block_list: vec![],
    dynamic_library: vec!["usb_ndk.z"],
    extra: r##"#[cfg(target_env = "ohos")]"##,
});
