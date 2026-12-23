# ohos-usb-ddk-binding

Use the [USB DDK](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-usb-ddk-api-h) to inspect USB devices and claim interfaces.
Drivers require `ohos.permission.ACCESS_DDK_USB`.

The default API 12 baseline supports initialization, configuration descriptors and interface claims. Enable `api-18` for enumeration or `api-26.0.0` for control transfers (SDK and runtime 26.0.0+). The existing `api-26` enables the same APIs.

## Read a device descriptor

The driver framework supplies the device ID. This example requests an 18-byte standard device descriptor.

```shell
cargo add ohos-usb-ddk-binding --features api-26.0.0
```

```rust,no_run
use ohos_usb_ddk_binding::{ControlRequest, Result, UsbDdk};

fn probe(device_id: u64) -> Result<()> {
    let ddk = UsbDdk::init()?;
    let config = ddk.config_descriptor(device_id, 1)?;
    println!("{:?}", config.info());

    let interface = ddk.claim_interface(device_id, 0)?;
    let setup = ControlRequest {
        request_type: 0x80,
        request: 0x06,
        value: 0x0100,
        index: 0,
        length: 18,
    };
    let mut data = [0; 18];
    let n = ddk.control_transfer(device_id, &setup, &mut data, 1000)?;
    println!("{:02x?}", &data[..n]);
    interface.release()
}
```

## Ownership and limits

- Keep one `UsbDdk` session on its creating thread. Descriptors and interface claims borrow it. Drop frees each resource, including on early return. Use `InterfaceHandle::release` to observe release errors.
- Control transfers accept up to 1024 bytes. The DDK can return positive errors. If 201 or 401 could also be a byte count, the binding returns `UsbDdkError::AmbiguousTransfer`. Check device state before retrying a write.
- `UsbDdk::get_devices` is unsafe. The native enumerator writes all matching IDs without taking a capacity. Call it only when you can guarantee enough storage throughout enumeration, including hotplug. The suggested 128 entries are not a guaranteed maximum.

Avoid raw lifecycle calls while a session is active. They bypass the ownership checks.

## License

MIT OR Apache-2.0
