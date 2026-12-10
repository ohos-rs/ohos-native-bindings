# ohos-usb-manager-binding

Safe Rust bindings for the OpenHarmony **USB Manager** C API (`libohusb_manager.so`).

Wraps `BasicServicesKit/ohusb_manager.h` with owned device snapshots, RAII cleanup of the native device list, a panic-safe permission callback trampoline, and `Result`-based error handling. The raw FFI bindings remain accessible via `ohos_usb_manager_binding::sys`.

## Install

```shell
cargo add ohos-usb-manager-binding --features api-26
```

> **Note**: the USB Manager C API was introduced in OpenHarmony **API 26.0.1**. Every API in this crate is gated behind `api-26`, so lower API levels compile without referencing the library. Access requires the `ohos.permission.ACCESS_DDK_USB` permission.

## Usage

```rust,no_run
fn probe() -> ohos_usb_manager_binding::Result<()> {
    let devices = ohos_usb_manager_binding::usb_devices()?;
    let Some(device) = devices.first() else {
        return Ok(());
    };

    if !ohos_usb_manager_binding::has_permission(&device.name)? {
        ohos_usb_manager_binding::request_permission(&device.name, |result| {
            println!("permission result: {result:?}");
        })?;
        return Ok(());
    }

    let pipe = ohos_usb_manager_binding::connect_device(device)?;
    let fd = pipe.file_descriptor()?;
    println!("bus={} address={} fd={fd}", pipe.bus_num(), pipe.dev_address());
    pipe.close()?;
    Ok(())
}
```

## Coverage

| Rust API | Native API | Min feature |
| --- | --- | --- |
| `usb_devices` | `OH_UsbManager_GetUsbDeviceList` + `OH_UsbManager_FreeUsbDeviceList` | `api-26` |
| `connect_device` | `OH_UsbManager_ConnectDevice` | `api-26` |
| `has_permission` | `OH_UsbManager_HasPermission` | `api-26` |
| `request_permission` | `OH_UsbManager_RequestPermission` | `api-26` |
| `UsbPipe::file_descriptor` | `OH_UsbManager_GetFileDescriptor` | `api-26` |
| `UsbPipe::close` | `OH_UsbManager_ClosePipe` | `api-26` |

- **Device list**: `UsbDeviceInfo` copies device-level strings and identifiers out of the native array; the configuration/interface/endpoint tree is not duplicated because `connect_device` only needs the bus number and device address.
- **Callbacks**: `request_permission` boxes the Rust closure, reclaims it on callback or immediate failure, and catches panics so they never unwind across the FFI boundary. If the native service never invokes the callback, the boxed closure is leaked by design.

## License

MIT OR Apache-2.0