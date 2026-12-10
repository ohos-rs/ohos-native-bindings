use once_cell::sync::Lazy;

use super::SysConfig;

pub const SCSI_PERIPHERAL: Lazy<SysConfig> = Lazy::new(|| SysConfig {
    name: "ohos-scsi-peripheral-sys",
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
    extra: "",
});
