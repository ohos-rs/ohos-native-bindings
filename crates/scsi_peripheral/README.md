# ohos-scsi-peripheral-binding

Send commands to SCSI devices through the [SCSI Peripheral DDK](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-scsiperipheralddk).
The SDK and runtime must both support **API 18 or later**. Drivers require `ohos.permission.ACCESS_DDK_SCSI_PERIPHERAL`.

```shell
cargo add ohos-scsi-peripheral-binding
```

## Read a logical block

```rust,no_run
use ohos_scsi_peripheral_binding::{Read10Request, Result, ScsiPeripheral, Transfer};

fn probe(device_id: u64, interface: u8) -> Result<()> {
    let mut ddk = ScsiPeripheral::init()?;
    let mut device = ddk.open(device_id, interface)?;
    let info = device.inquiry(0, 96, 0, 0, 1000)?;
    println!("{} {} {}", info.vendor, info.product, info.revision);

    let capacity = device.read_capacity_10(0, 0, 0, 1000)?;
    let mut block = vec![0; capacity.lb_length as usize];
    let request = Read10Request {
        lb_address: 0,
        transfer_length: 1,
        control: 0,
        byte1: 0,
        byte6: 0,
        timeout: 1000,
    };
    let n = device.read_10(request, &mut block)?;
    println!("Read {n} bytes");

    let mut data = [0; 96];
    let cdb = [0x12, 0, 0, 0, 96, 0];
    device.send_request_by_cdb(&cdb, Transfer::FromDevice(&mut data), 1000)?;
    device.close()?;
    ddk.release()
}
```

## Ownership and status

- One process-wide session owns the DDK on its creating thread. Open one device at a time. Each command creates and destroys its own mapping because the DDK resizes the same backing file on every allocation. Avoid concurrent access to that file from other clients.
- Drop closes the device before releasing the session. Explicit `close` and `release` report native failures. On an early return the guards perform cleanup automatically.
- A successful DDK call can still report a device, host or driver failure. Match `ScsiPeripheralError::CommandFailed(response)` to inspect the SCSI status and sense bytes. `Native(code)` preserves a failed DDK call's status.
- `request_sense` reads the explicit data phase. For CDBs, use `Transfer::None` or pass a nonempty slice with `ToDevice`, `FromDevice` or `Bidirectional`. Choose the command carefully as some commands modify device data.

Avoid raw lifecycle calls while a session is active. They bypass the ownership checks.

## License

MIT OR Apache-2.0
