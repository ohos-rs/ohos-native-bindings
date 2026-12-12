# ohos-native-bindings

A set of HarmonyNext native module bindings for Rust.

## OHOS Bindings

| Module                                                                 | Version                                                                                   | Description                                                                                                                                   |
| ---------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| [ohos-native-child-process-binding](./crates/native_child_process)     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-native-child-process-binding)   | [AbilityKit extended Native child-process](https://developer.huawei.com/consumer/cn/doc/doccenter-references/api/capi-childprocess) binding   |
| [ohos-accessibility-binding](./crates/accessibility)                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-accessibility-binding)          | [ArkUI native accessibility provider](https://developer.huawei.com/consumer/cn/doc/doccenter-references/api/capi-arkui-accessibility) binding |
| [ohos-ability-access-control-binding](./crates/ability_access_control) | ![Crates.io Version](https://img.shields.io/crates/v/ohos-ability-access-control-binding) | [ability-access-control](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_ability_access_control-V5) binding             |
| [ohos-arkui-binding](./crates/arkui)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-arkui-binding)                  | [arkui](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_ark_u_i___native_module-V5) binding                             |
| [ohos-arkui-input-binding](./crates/arkui_input)                       | ![Crates.io Version](https://img.shields.io/crates/v/ohos-arkui-input-binding)            | [arkui input](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_ark_u_i___native_module-V5) binding                       |
| [ohos-ashmem-binding](./crates/ashmem)                                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-ashmem-binding)                 | Anonymous shared memory binding                                                                                                               |
| [ohos-asset-binding](./crates/asset)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-asset-binding)                  | [asset](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_asset_api-V5) binding                                           |
| [ohos-audio-binding](./crates/audio)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-audio-binding)                  | [OHAudio](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-ohaudio) binding                                             |
| [ohos-avplayer-binding](./crates/avplayer)                             | ![Crates.io Version](https://img.shields.io/crates/v/ohos-avplayer-binding)               | [AVPlayer](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-avplayer) binding                                           |
| [ohos-bundle-binding](./crates/bundle)                                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-bundle-binding)                 | [bundle](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_bundle-V5) binding                                             |
| [ohos-camera-binding](./crates/camera)                                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-camera-binding)                 | [camera](https://developer.huawei.com/consumer/cn/doc/doccenter-capabilities/native-camera-device-input) binding                              |
| [ohos-device-binding](./crates/device)                                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-device-binding)                 | [deviceinfo](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-deviceinfo) binding                                       |
| [ohos-display-binding](./crates/display)                               | ![Crates.io Version](https://img.shields.io/crates/v/ohos-display-binding)                | [display](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_o_h___display_manager-V5) binding                             |
| [ohos-display-soloist-binding](./crates/native_display_soloist)        | ![Crates.io Version](https://img.shields.io/crates/v/ohos-display-soloist-binding)        | [display-soloist](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_native_display_soloist-V5) binding                    |
| [ohos-drawing-binding](./crates/drawing)                               | ![Crates.io Version](https://img.shields.io/crates/v/ohos-drawing-binding)                | [drawing](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-drawing) binding                                             |
| [ohos-fileshare-binding](./crates/fileshare)                           | ![Crates.io Version](https://img.shields.io/crates/v/ohos-fileshare-binding)              | [FileShare](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-fileshare) binding                                         |
| [ohos-fileuri-binding](./crates/fileuri)                               | ![Crates.io Version](https://img.shields.io/crates/v/ohos-fileuri-binding)                | [FileUri](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-fileuri) binding                                             |
| [ohos-hilog-binding](./crates/hilog)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-hilog-binding)                  | [hilog](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_hi_log-V5) binding                                              |
| [ohos-huks-binding](./crates/huks)                                     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-huks-binding)                   | [HUKS](https://developer.huawei.com/consumer/cn/doc/doccenter-capabilities/huks-key-generation-ndk) binding                                   |
| [ohos-image-binding](./crates/image)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-image-binding)                  | [image](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/image-V5) binding                                                |
| [ohos-image-native-binding](./crates/image_native)                     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-image-native-binding)           | [image](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/image-V5) binding                                                |
| [ohos-ime-binding](./crates/ime)                                       | ![Crates.io Version](https://img.shields.io/crates/v/ohos-ime-binding)                    | [ime](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_input_method-V5) binding                                          |
| [ohos-init-binding](./crates/init)                                     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-init-binding)                   | [init](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/init-V5) binding                                                  |
| [ohos-jsvm-binding](./crates/jsvm)                                     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-jsvm-binding)                   | [JSVM](https://developer.huawei.com/consumer/cn/doc/harmonyos-guides-V5/jsvm-data-types-interfaces-V5) binding                                |
| [ohos-multi-modal-input-binding](./crates/multi_modal_input)           | ![Crates.io Version](https://img.shields.io/crates/v/ohos-multi-modal-input-binding)      | [InputKit](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-input) binding                                              |
| [ohos-native-buffer-binding](./crates/native_buffer)                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-native-buffer-binding)          | [native buffer](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_o_h___native_buffer-V5) binding                         |
| [ohos-native-window-binding](./crates/native_window)                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-native-window-binding)          | [native window](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_o_h___native_image-V5) binding                          |
| [ohos-net-connection-binding](./crates/net_connection)                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-net-connection-binding)         | [net connection](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/js-apis-net-connection-V5) binding                      |
| [ohos-net-stack-binding](./crates/net_stack)                           | ![Crates.io Version](https://img.shields.io/crates/v/ohos-net-stack-binding)              | [net stack](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/js-apis-http-V5) binding                                     |
| [ohos-pasteboard-binding](./crates/pasteboard)                         | ![Crates.io Version](https://img.shields.io/crates/v/ohos-pasteboard-binding)             | [pasteboard](https://developer.huawei.com/consumer/cn/doc/harmonyos-guides-V14/use_pasteboard_to_copy_and_paste-V14) binding                  |
| [ohos-qos-binding](./crates/qos)                                       | ![Crates.io Version](https://img.shields.io/crates/v/ohos-qos-binding)                    | [qos](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-qos) binding                                                     |
| [ohos-resource-manager-binding](./crates/resource_manager)             | ![Crates.io Version](https://img.shields.io/crates/v/ohos-resource-manager-binding)       | [resource manager](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/resourcemanager-V5) binding                           |
| [ohos-scsi-peripheral-binding](./crates/scsi_peripheral)               | ![Crates.io Version](https://img.shields.io/crates/v/ohos-scsi-peripheral-binding)         | SCSI Peripheral DDK (`libscsi.z.so`) binding                                                                                                   |
| [ohos-sensor-binding](./crates/sensor)                                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-sensor-binding)                 | [sensor](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/_sensor) binding                                                   |
| [ohos-udmf-binding](./crates/udmf)                                     | ![Crates.io Version](https://img.shields.io/crates/v/ohos-udmf-binding)                   | [UDMF](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-udmf) binding                                                   |
| [ohos-usb-ddk-binding](./crates/usb_ddk)                               | ![Crates.io Version](https://img.shields.io/crates/v/ohos-usb-ddk-binding)                 | USB DDK (`libusb_ndk.z.so`) binding                                                                                                            |
| [ohos-usb-manager-binding](./crates/usb_manager)                       | ![Crates.io Version](https://img.shields.io/crates/v/ohos-usb-manager-binding)             | USB Manager (`libohusb_manager.so`), SDK and runtime 26.0.1+                                                                                      |
| [ohos-vibrator-binding](./crates/vibrator)                             | ![Crates.io Version](https://img.shields.io/crates/v/ohos-vibrator-binding)               | [vibrator](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/_vibrator) binding                                               |
| [ohos-vsync-binding](./crates/vsync)                                   | ![Crates.io Version](https://img.shields.io/crates/v/ohos-vsync-binding)                  | [vsync](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_native_vsync-V5) binding                                        |
| [ohos-web-binding](./crates/web)                                       | ![Crates.io Version](https://img.shields.io/crates/v/ohos-web-binding)                    | [arkweb](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_web-V5) binding                                                |
| [ohos-window-manager-binding](./crates/window_manager)                 | ![Crates.io Version](https://img.shields.io/crates/v/ohos-window-manager-binding)         | [Native window manager](https://developer.huawei.com/consumer/cn/doc/doccenter-references/api/capi-windowmanager) binding                     |
| [ohos-xcomponent-binding](./crates/xcomponent)                         | ![Crates.io Version](https://img.shields.io/crates/v/ohos-xcomponent-binding)             | [xcomponent](https://developer.huawei.com/consumer/cn/doc/harmonyos-references-V5/_o_h___native_x_component-V5) binding                       |

## HMS Bindings

| Module                                  | Version                                                                   | Description                                                                                                        |
| --------------------------------------- | ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| [hms-opengtx-binding](./crates/opengtx) | ![Crates.io Version](https://img.shields.io/crates/v/hms-opengtx-binding) | [OpenGTX](https://gitee.com/harmonyos_samples/open-gtx-samplecode-clientdemo-cpp/blob/master/readme_en.md) binding |

Low-level `*-sys` crates and the `ohos-enum-derive` helper crate are published separately. Each package directory contains a README with install and usage notes.

| Raw module                                                           | Status            | Description                                                |
| -------------------------------------------------------------------- | ----------------- | ---------------------------------------------------------- |
| [ohos-native-child-process-sys](./sys/ohos-native-child-process-sys) | Unpublished 0.1.0 | Raw AbilityKit Native child-process bindings, API12..API26 |

## Development

The ArkTS host app and its ohosTest/QEMU automation live in
[`examples-ui`](./examples-ui) as a regular workspace package. No submodule
initialization is required.

```sh
pnpm install
pnpm run init

pnpm run ready                 # format, hooks, cargo check, and lint
pnpm run test:ui               # on-device ohosTest suite
pnpm run test:ui:xcomponent    # automated XComponent gesture test on QEMU
```

The root `package.json` replaces the former `justfile`; pnpm manages tools,
prek manages Git hooks, and oxk formats/lints ArkTS. See
[`examples-ui/README.md`](./examples-ui/README.md) for device setup and test details.

Check publishable crates independently after changing API feature gates:

```sh
node tools/check-crate-features.mjs                    # default features on the host
pnpm run check:rust:features                          # each declared API level on aarch64 OHOS
pnpm run lint:rust                                    # Clippy, API 13 through 26 in order
node tools/check-crate-features.mjs --target armv7-unknown-linux-ohos -p ohos-image-native-binding --all-api-levels
```

The checker also disables default features for crates with nonempty defaults.
Each API level is checked with default features disabled, both with and without
optional capabilities. Capabilities that require a higher API (such as net-stack
HTTP at API 20) are excluded from lower levels. Examples are linted separately
with their declared dependencies and features.
Each configuration runs in a separate Cargo invocation so workspace examples and
other packages cannot enable features that hide missing gates or feature forwarding.
Use `--offline` when all dependencies are already cached. PR CI checks host
defaults and runs Clippy with warnings denied on all three OHOS targets,
selecting only API features each crate declares.

The USB DDK and SCSI Peripheral crates accept `api-26` as an alias for
`api-26.0.0`. SCSI Peripheral requires API 18 and USB Manager requires
26.0.1. Both provide their baseline APIs without any feature flags.

## Contribution

![contribution](https://img.shields.io/badge/PR-welcome-green)

[How to add a new crate?](./How-To-Add-A-New-Crate.md)

## License

[MIT](https://github.com/ohos-rs/ohos-native-bindings/blob/master/LICENSE)
