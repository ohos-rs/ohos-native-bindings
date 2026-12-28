# ohos-camera-binding

Use [OpenHarmony CameraKit](https://developer.huawei.com/consumer/cn/doc/doccenter-capabilities/native-camera-device-input) to discover cameras, run live preview sessions, capture JPEG photos and read analysis frames.
The default build requires **API 12** or newer. No feature flag is needed for baseline discovery, preview and photo capture.

## Discover available cameras

`supported_cameras` queries `OH_CameraManager_GetSupportedCameras` and copies each reported device's metadata without opening an input stream. It does not require `ohos.permission.CAMERA`, a preview surface, or exclusive session ownership, so it may be called before requesting permission or while a `CameraSession` is open.

```rust,no_run
use ohos_camera_binding::{supported_cameras, CameraResult};

fn list_cameras() -> CameraResult<()> {
    for device in supported_cameras()? {
        println!(
            "id={} position={:?} type={:?} connection={:?}",
            device.id, device.position, device.camera_type, device.connection
        );
    }
    Ok(())
}
```

External USB cameras and other devices that report `CAMERA_POSITION_UNSPECIFIED` expose `position: None`. Which camera connection classes are surfaced depends on the runtime; `CameraConnection::Remote` decodes the SDK enum variant whenever reported.

## Open a camera session

Opening a `CameraSession` requires `ohos.permission.CAMERA` and a non-zero preview surface ID. Only one `CameraSession` may own the device camera at a time; dropping the session stops streaming, unregisters callbacks and releases every native handle in dependency order.

```rust,no_run
use std::sync::mpsc;

use ohos_camera_binding::{
    CameraConfiguration, CameraPosition, CameraResult, CameraSession, CameraSize, CameraSurface,
};

fn start_preview(surface_id: u64) -> CameraResult<CameraSession> {
    let (events_tx, _events_rx) = mpsc::channel();
    let config = CameraConfiguration {
        position: CameraPosition::Back,
        surface: CameraSurface {
            id: surface_id,
            size: CameraSize::new(1920, 1080),
        },
        ..CameraConfiguration::default()
    };
    CameraSession::open(config, events_tx)
}
```

## Runtime requirements

| Cargo feature | Minimum runtime API | Additional operations |
| --- | --- | --- |
| Default | 12 | `supported_cameras`, preview and JPEG photo sessions, flash, torch, zoom, exposure, focus, stabilization and frame rate controls |
| `xcomponent` | 12 | `CameraXComponentAttachment` for routing native XComponent surfaces into a camera session |
| `api-13` | 13 | Automatic device switching (`set_auto_device_switch_enabled`) |
| `api-14` | 14 | Photo capture quality prioritization (`set_quality_priority`) |
| `api-19` | 19 | Macro mode (`set_macro_enabled`) |
| `api-20` | 20 | White balance controls and Y-luma analysis frame output (`CameraFrameOutputConfiguration`) |

Features are cumulative. Select an API level supported by the target SDK and every device loading the binary.

## License

MIT OR Apache-2.0
