# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.7](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-resource-manager-binding-v0.3.6...ohos-resource-manager-binding-v0.3.7) - 2026-12-07

### Added

- *(web,resource-manager)* complete ArkWeb engine/cookie/protocol and ResourceManager configuration bindings ([#231](https://github.com/ohos-rs/ohos-native-bindings/pull/231))

### Added

- Expose `Configuration`, `Direction`, `ColorMode`, `DeviceType`, `ScreenDensity::from_raw`, `ResourceManager::configuration` (API 12), and `ResourceManager::resource_configuration` (API 20) backed by `OH_ResourceManager_ReleaseConfiguration` RAII guards.
- Expose typed resource getters (`locales`, `string`, `string_by_name`, `string_array`, `string_array_by_name`, `color`, `color_by_name`, `int`, `int_by_name`, `float`, `float_by_name`, `bool`, `bool_by_name`, `symbol`, `symbol_by_name`) and overlay helpers (`add_resource`, `remove_resource`).

### Fixed

- Fix invalid out-pointer handling in `ResourceManager::media`, `media_base64`, `media_by_name`, and `media_base64_by_name`: pass a writable pointer to `OH_ResourceManager_GetMedia*`, copy the returned bytes, and free the native `malloc()` allocation via `libc::free`.
- Avoid leaking boxed out-pointers on error in `ResourceManager::drawable_descriptor` / `drawable_descriptor_by_name` and reject embedded NUL bytes instead of panicking.

## [0.3.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-resource-manager-binding-v0.3.5...ohos-resource-manager-binding-v0.3.6) - 2026-10-27

### Added

- expand ArkUI, Drawing, ResourceManager, and DeviceInfo bindings ([#199](https://github.com/ohos-rs/ohos-native-bindings/pull/199))

### Added

- Add `ResourceManager::open_raw_file` and `RawFile::read_bounded(limit)` with
  a caller-selected limit and checked partial-read progress.
- Add fallible `ResourceManager::from_napi_value(Unknown<'_>)`, reporting null
  native initialization without retaining the callback's N-API value.

## [0.3.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-resource-manager-binding-v0.3.2...ohos-resource-manager-binding-v0.3.3) - 2026-08-26

### Other

- updated the following local packages: ohos-resource-manager-sys
