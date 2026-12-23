# ohos-usb-manager-binding

Use [USB Manager](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-ohusb-manager-h) to enumerate USB devices, request access and open device pipes.
The SDK and runtime must both be **26.0.1 or newer**. Exclude this dependency from builds targeting earlier releases.

```shell
cargo add ohos-usb-manager-binding
```

## Enumerate devices and request access

```rust,no_run
use ohos_usb_manager_binding::{Result, UsbDeviceInfo};

fn inspect(device: &UsbDeviceInfo) -> Result<()> {
    let pipe = device.connect()?;
    let fd = pipe.file_descriptor()?;
    println!("{}-{} fd={fd}", pipe.bus_num(), pipe.dev_address());
    pipe.close()
}

fn probe() -> Result<()> {
    let Some(device) = UsbDeviceInfo::list()?.into_iter().next() else {
        return Ok(());
    };
    if device.has_permission()? {
        return inspect(&device);
    }
    let target = device.clone();
    device.request_permission(move |result| match result {
        Ok(true) => println!("Device inspection result {:?}", inspect(&target)),
        Ok(false) => println!("Access denied"),
        Err(error) => eprintln!("{error}"),
    })
}
```

- Device snapshots own the strings and top-level fields. The native configuration tree is freed with the list.
- `request_permission` reports initiation errors immediately. After acceptance, the callback owns its captures until the system delivers the result. The native API has no cancellation handle.
- Only one pipe can own a given bus and address at a time. Drop closes it on early return. Use `close` to observe the native status. Keep the pipe alive while using its raw descriptor.

## License

MIT OR Apache-2.0
