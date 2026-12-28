# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.5...ohos-camera-binding-v0.3.6) - 2026-12-28

### Other

- Expose permission-free camera device discovery ([#254](https://github.com/ohos-rs/ohos-native-bindings/pull/254))

### Added

- Added `supported_cameras()`, `CameraDeviceInfo`, `CameraType`, and `CameraConnection` for permission-free camera device discovery without opening a `CameraInput`, requiring a surface, or acquiring the `CameraSession` lease.

### Fixed

- Validate native camera device list pointers and 32-bit slice length bounds before constructing device slices.

## [0.3.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.4...ohos-camera-binding-v0.3.5) - 2026-12-13

### Other

- updated the following local packages: ohos-xcomponent-binding

## [0.3.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.3...ohos-camera-binding-v0.3.4) - 2026-12-08

### Other

- updated the following local packages: ohos-image-native-binding, ohos-xcomponent-binding, ohos-camera-sys

## [0.3.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.2...ohos-camera-binding-v0.3.3) - 2026-12-02

### Other

- updated the following local packages: ohos-image-native-binding

## [0.3.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.1...ohos-camera-binding-v0.3.2) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive, ohos-xcomponent-binding, ohos-image-native-binding

## [0.3.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.3.0...ohos-camera-binding-v0.3.1) - 2026-11-19

### Other

- updated the following local packages: ohos-xcomponent-binding

### Breaking

- Upgrade the optional `ohos-xcomponent-binding` dependency to 0.6.
  `CameraXComponentAttachment::attach` accepts its `NativeXComponent` type;
  consumers enabling `xcomponent` must use the matching dependency version.

## [0.1.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-camera-binding-v0.1.2...ohos-camera-binding-v0.1.3) - 2026-08-26

### Other

- updated the following local packages: ohos-native-window-sys, ohos-xcomponent-binding, ohos-camera-sys, ohos-image-native-binding
