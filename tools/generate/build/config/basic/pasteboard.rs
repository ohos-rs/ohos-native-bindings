use once_cell::sync::Lazy;

use crate::SysConfig;

pub const PASTEBOARD: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-native-pasteboard-sys",
    baseline: "12",
    headers: vec![
        "database/pasteboard/oh_pasteboard.h",
        "database/pasteboard/oh_pasteboard_err_code.h",
    ],
    white_list: vec!["OH_.*"],
    block_list: vec!["OH_Ud.*"],
    dynamic_library: vec!["pasteboard"],
    extra: "\n\n#[cfg(feature = \"api-13\")]\nuse ohos_udmf_sys::OH_UdmfData;",
});
