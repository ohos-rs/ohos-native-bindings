# ohos-multi-modal-input-sys

Raw Rust bindings for handling multimodal input events with [OpenHarmony InputKit](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-oh-input-manager-h).

```shell
cargo add ohos-multi-modal-input-sys --features api-22
```

The bindings are generated from `multimodalinput/oh_input_manager.h`.
The default build targets API 12. Enable the corresponding `api-*` feature
for APIs introduced in later versions.

The crate owns the canonical `Input_*` event types used by other native APIs,
including `ohos-native-window-manager-sys`.

## License

MIT OR Apache-2.0
