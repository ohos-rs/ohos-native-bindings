# ohos-usb-ddk-binding

Safe Rust bindings for the OpenHarmony **USB DDK** (`libusb_ndk.z.so`).

Wraps `usb/usb_ddk_api.h` and `usb/usb_ddk_types.h` with RAII configuration-descriptor and interface handles, checked status codes, and `Result`-based error handling. The raw FFI bindings remain accessible via `ohos_usb_ddk_binding::sys`.

## Install

```shell
cargo add ohos-usb-ddk-binding --features api-18
```

> **Note**: lifecycle, descriptor, and interface APIs exist since API 10 and are available on the default API 12 baseline. Device enumeration (`get_devices`) requires `api-18`, and control transfers (`control_transfer`) require `api-26`. Access requires the `ohos.permission.ACCESS_DDK_USB` permission.

## Usage

```rust,no_run
fn probe(device_id: u64) -> ohos_usb_ddk_binding::Result<()> {
    use ohos_usb_ddk_binding::{ConfigDescriptor, ControlRequest, InterfaceHandle};

    ohos_usb_ddk_binding::init()?;

    let mut ids = [0u64; 128];
    let count = ohos_usb_ddk_binding::get_devices(&mut ids)?;
    println!("{count} USB device(s)");

    let config = ConfigDescriptor::get(device_id, 1)?;
    println!("{:#?}", config.info());

    let interface = InterfaceHandle::claim(device_id, 0)?;
    let setup = ControlRequest {
        request_type: 0x80,
        request: 0x06,
        value: 0x0100,
        index: 0,
        length: 18,
    };
    let mut descriptor = [0u8; 18];
    ohos_usb_ddk_binding::control_transfer(device_id, &setup, &mut descriptor, 1000)?;
    interface.release()?;

    ohos_usb_ddk_binding::release();
    Ok(())
}
```

## Coverage

| Rust API | Native API | Min feature |
| --- | --- | --- |
| `init` / `release` | `OH_Usb_Init` / `OH_Usb_Release` | default |
| `ConfigDescriptor::get` | `OH_Usb_GetConfigDescriptor` | default |
| `ConfigDescriptor::drop` | `OH_Usb_FreeConfigDescriptor` | default |
| `InterfaceHandle::claim` / `release` | `OH_Usb_ClaimInterface` / `OH_Usb_ReleaseInterface` | default |
| `get_devices` | `OH_Usb_GetDevices` | `api-18` |
| `control_transfer` | `OH_Usb_ControlTransfer` | `api-26` |

- **Status handling**: wrappers compare against `USB_DDK_SUCCESS` and return `UsbDdkError::Native(code)` otherwise. `control_transfer` returns the transferred byte count when the native return value is non-negative.
- **Ownership**: `ConfigDescriptor` frees itself on drop; `InterfaceHandle` releases itself on drop and can also be released explicitly.

## License

MIT OR Apache-2.0