use once_cell::sync::Lazy;

use super::SysConfig;

pub const ABILITY_RUNTIME: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-ability-runtime-sys",
    baseline: "12",
    headers: vec![
        "AbilityKit/ability_runtime/application_context.h",
        "AbilityKit/ability_runtime/ability_runtime_common.h",
    ],
    white_list: vec![
        "OH_AbilityRuntime_.*",
        "AbilityRuntime_.*",
        "ABILITY_RUNTIME_.*",
    ],
    block_list: vec![],
    dynamic_library: vec!["ability_runtime"],
    extra: "",
});
