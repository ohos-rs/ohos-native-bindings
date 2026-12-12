# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-xcomponent-binding-v0.6.3...ohos-xcomponent-binding-v0.7.0) - 2026-12-12

### Added

- *(xcomponent)* [**breaking**] expose the triggering input source on touch events ([#246](https://github.com/ohos-rs/ohos-native-bindings/pull/246))

### Breaking

- Add `TouchEventData::source` to distinguish mouse-generated touches from
  touchscreen input, even when the contact tool is unknown. The callback
  queries the triggering contact ID on API 12 and later. Failed queries and
  conversions from the raw touch struct yield `EventSource::Unknown`.
  Update exhaustive struct literals with `source: EventSource::Unknown` or
  `..Default::default()` and use `..` in patterns that omit the new field.

### Fixed

- Limit the reported touch count and allocation to the capacity of the
  native contact array when the platform supplies an excessive count.

## [0.6.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-xcomponent-binding-v0.6.2...ohos-xcomponent-binding-v0.6.3) - 2026-12-08

### Other

- updated the following local packages: ohos-xcomponent-sys

## [0.6.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-xcomponent-binding-v0.6.1...ohos-xcomponent-binding-v0.6.2) - 2026-11-27

### Fixed

- support #[fallback] in EnumFrom and guard FFI enum/callback conversions ([#220](https://github.com/ohos-rs/ohos-native-bindings/pull/220))

## [0.6.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-xcomponent-binding-v0.6.0...ohos-xcomponent-binding-v0.6.1) - 2026-11-19

### Other

- updated the following local packages: ohos-xcomponent-sys

### Breaking

- Upgrade `ohos-arkui-input-binding` to 0.2 and
  `ohos-accessibility-binding` to 0.2. Public input callbacks and accessibility
  provider APIs expose types from these new, incompatible dependency versions.
  Consumers passing these types across crate boundaries must upgrade together.

### Fixed

- Forward API levels to the optional hilog dependency without enabling it.
- Gate callback-only imports so Clippy succeeds with the callbacks feature disabled.

### Added

- Add `NativeXComponent::set_need_soft_keyboard(bool)` (API 12).
- Add frame-callback unregistration with Rust callback cleanup.
- Add API 25/26 feature forwarding for XComponent and ArkUI input bindings.

## [0.4.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-xcomponent-binding-v0.3.2...ohos-xcomponent-binding-v0.4.0) - 2026-08-26

### Added

- xcomponent arkui gesture ([#141](https://github.com/ohos-rs/ohos-native-bindings/pull/141))

### Fixed

- fix some binding issues ([#133](https://github.com/ohos-rs/ohos-native-bindings/pull/133))

### Other

- migrate examples UI workspace ([#143](https://github.com/ohos-rs/ohos-native-bindings/pull/143))
