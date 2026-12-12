use once_cell::sync::Lazy;

use super::super::SysConfig;

pub const SCSI_PERIPHERAL: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-scsi-peripheral-sys",
    baseline: "18",
    headers: vec![
        "scsi_peripheral/scsi_peripheral_api.h",
        "scsi_peripheral/scsi_peripheral_types.h",
    ],
    white_list: vec![
        "OH_ScsiPeripheral_.*",
        "ScsiPeripheral_.*",
        "SCSIPERIPHERAL_.*",
    ],
    block_list: vec![],
    dynamic_library: vec!["scsi.z"],
    extra: r##"#[cfg(target_env = "ohos")]"##,
});
