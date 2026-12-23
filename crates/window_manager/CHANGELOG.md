# Changelog

## [Unreleased]

## [0.2.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.2.0...ohos-window-manager-binding-v0.2.1) - 2026-12-23

### Other

- updated the following local packages: ohos-multi-modal-input-sys, ohos-native-window-manager-sys

## [0.2.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.1.6...ohos-window-manager-binding-v0.2.0) - 2026-12-11

### Added

- *(window-manager)* [**breaking**] type input filter actions, buttons and axes as EnumFrom enums ([#243](https://github.com/ohos-rs/ohos-native-bindings/pull/243))

### Changed

- **Breaking:** Derive `EnumFrom` (`#[fallback] Other(i32)`) for `KeyAction`,
  `MouseAction`, `MouseButton`, `MouseAxis`, and `TouchAction`, and return typed
  enums from `KeyEventRef::action`, `MouseEventRef::{action, button, axis_type}`,
  and `TouchEventRef::action` instead of raw `i32` constants.

## [0.1.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.1.5...ohos-window-manager-binding-v0.1.6) - 2026-12-11

### Added

- *(window-manager)* add safe MouseEventRef/TouchEventRef and closure event filters ([#241](https://github.com/ohos-rs/ohos-native-bindings/pull/241))

### Added

- Add callback-borrowed `MouseEventRef` and `TouchEventRef` wrappers alongside
  `KeyEventRef` behind the `input` capability (`@since 15`, with `api-20` global
  coordinates and `api-24` touch window coordinates/pressure), plus safe
  per-window closure filters (`Window::on_key_event`, `Window::on_mouse_event`,
  `Window::on_touch_event` and `clear_*_event_filter`).

## [0.1.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.1.4...ohos-window-manager-binding-v0.1.5) - 2026-12-08

### Other

- updated the following local packages: ohos-image-native-binding, ohos-multi-modal-input-sys, ohos-native-window-manager-sys

## [0.1.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.1.3...ohos-window-manager-binding-v0.1.4) - 2026-12-02

### Other

- updated the following local packages: ohos-image-native-binding

## [0.1.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-window-manager-binding-v0.1.2...ohos-window-manager-binding-v0.1.3) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive, ohos-image-native-binding

### Added

- Add callback-borrowed `KeyEventRef` and its native window ID query behind the
  explicit `input` capability (API 15), independently of API-level selection.

- Add safe window property, avoid-area, layout, cursor, density, and event
  filter wrappers.
