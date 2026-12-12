use once_cell::sync::Lazy;

use super::SysConfig;

pub const MINDSPORE_LITE: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-mindspore-lite-sys",
    baseline: "12",
    headers: vec![
        "mindspore/context.h",
        "mindspore/data_type.h",
        "mindspore/format.h",
        "mindspore/model.h",
        "mindspore/status.h",
        "mindspore/tensor.h",
        "mindspore/types.h",
    ],
    white_list: vec!["OH_AI_.*", "NNRTDeviceDesc"],
    block_list: vec![],
    dynamic_library: vec!["mindspore_lite_ndk"],
    extra: "",
});
