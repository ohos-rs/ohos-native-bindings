use once_cell::sync::Lazy;

use super::super::SysConfig;

pub const USB_MANAGER: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-usb-manager-sys",
    baseline: "26.0.1",
    headers: vec!["BasicServicesKit/ohusb_manager.h"],
    white_list: vec!["OH_UsbManager_.*", "OH_USBMANAGER_.*"],
    block_list: vec![],
    dynamic_library: vec!["ohusb_manager"],
    extra: r##"#[cfg(target_env = "ohos")]"##,
});
