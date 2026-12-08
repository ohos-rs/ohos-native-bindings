# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-sys-v0.0.5...ohos-image-native-sys-v0.0.6) - 2026-12-08

### Fixed

- *(image-native,net-stack,fileuri)* fix FFI memory ownership, out-pointer, and link libraries ([#237](https://github.com/ohos-rs/ohos-native-bindings/pull/237))

### Fixed

- Link `image_packer`, `image_common`, and `picture` dynamic libraries so `OH_ImagePackerNative_*`, `OH_PictureMetadata_*`, and `OH_PictureNative_*` symbols resolve cleanly.

## [0.0.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-sys-v0.0.3...ohos-image-native-sys-v0.0.4) - 2026-08-26

### Added

- xcomponent arkui gesture ([#141](https://github.com/ohos-rs/ohos-native-bindings/pull/141))

### Fixed

- fix some binding issues ([#133](https://github.com/ohos-rs/ohos-native-bindings/pull/133))
