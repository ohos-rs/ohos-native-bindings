# ohos-scsi-peripheral-binding

Safe Rust bindings for the OpenHarmony **SCSI Peripheral DDK** (`libscsi.z.so`).

Wraps `scsi_peripheral/scsi_peripheral_api.h` and `scsi_peripheral/scsi_peripheral_types.h` with RAII device and memory-map handles, checked status codes, and `Result`-based error handling. The raw FFI bindings remain accessible via `ohos_scsi_peripheral_binding::sys`.

## Install

```shell
cargo add ohos-scsi-peripheral-binding --features api-18
```

> **Note**: the SCSI Peripheral DDK was introduced in OpenHarmony **API 18**. Every API in this crate is gated behind `api-18` (or higher `api-N` features), so the default API 12 baseline compiles without referencing any DDK symbol. Access also requires the `ohos.permission.ACCESS_DDK_SCSI_PERIPHERAL` permission.

## Usage

```rust,no_run
fn probe(device_id: u64, interface_index: u8) -> ohos_scsi_peripheral_binding::Result<()> {
    use ohos_scsi_peripheral_binding::{Device, Read10Request, TransferDirection};

    ohos_scsi_peripheral_binding::init()?;
    let device = Device::open(device_id, interface_index)?;
    let info = device.inquiry(0x00, 96, 0, 0, 1000)?;
    let capacity = device.read_capacity_10(0, 0, 0, 1000)?;

    let mut block = vec![0u8; capacity.lb_length as usize];
    device.read_10(
        Read10Request {
            lb_address: 0,
            transfer_length: 1,
            control: 0,
            byte1: 0,
            byte6: 0,
            timeout: 1000,
        },
        &mut block,
    )?;

    let cdb = [0x12, 0x00, 0x00, 0x00, 0x60, 0x00];
    let mut data = vec![0u8; 96];
    device.send_request_by_cdb(&cdb, TransferDirection::FromDevice, Some(&mut data), 1000)?;

    device.close()?;
    ohos_scsi_peripheral_binding::release()?;

    println!("{} {} fw={}", info.vendor, info.product, info.revision);
    Ok(())
}
```

## Coverage

| Rust API | Native API | Min feature |
| --- | --- | --- |
| `init` / `release` | `OH_ScsiPeripheral_Init` / `OH_ScsiPeripheral_Release` | `api-18` |
| `Device::open` / `Device::close` | `OH_ScsiPeripheral_Open` / `OH_ScsiPeripheral_Close` | `api-18` |
| `Device::inquiry` | `OH_ScsiPeripheral_Inquiry` | `api-18` |
| `Device::read_capacity_10` | `OH_ScsiPeripheral_ReadCapacity10` | `api-18` |
| `Device::read_10` | `OH_ScsiPeripheral_Read10` | `api-18` |
| `Device::request_sense` | `OH_ScsiPeripheral_RequestSense` | `api-18` |
| `Device::send_request_by_cdb` | `OH_ScsiPeripheral_SendRequestByCdb` | `api-18` |
| `DeviceMemMap::create` | `OH_ScsiPeripheral_CreateDeviceMemMap` / `OH_ScsiPeripheral_DestroyDeviceMemMap` | `api-18` |

- **Status handling**: `SCSIPERIPHERAL_DDK_SUCCESS` is `31700000`, not zero; all wrappers compare against the named constant and return `ScsiPeripheralError::Native(code)` otherwise.
- **Ownership**: `Device` and `DeviceMemMap` close/destroy themselves on drop. `Device::close` and `DeviceMemMap` destruction are idempotent by construction.

## License

MIT OR Apache-2.0