use once_cell::sync::Lazy;

use crate::SysConfig;

pub const NATIVE_WINDOW: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-native-window-sys",
    baseline: "12",
    headers: vec![
        "native_window/buffer_handle.h",
        "native_window/external_window.h",
        "native_window/graphic_error_code.h",
    ],
    white_list: vec!["OH_.*", "NativeWindowOperation", "OH_NativeBuffer.*"],
    block_list: vec!["OH_NativeBuffer.*", "BufferHandle", "NativeWindowBuffer"],
    dynamic_library: vec!["native_window"],
    extra: "\n\nuse ohos_native_buffer_sys::*;",
});
