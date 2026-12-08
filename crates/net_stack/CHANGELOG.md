# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-net-stack-binding-v0.1.5...ohos-net-stack-binding-v0.1.6) - 2026-12-08

### Fixed

- *(image-native,net-stack,fileuri)* fix FFI memory ownership, out-pointer, and link libraries ([#237](https://github.com/ohos-rs/ohos-native-bindings/pull/237))

### Fixed

- Free `malloc()`-allocated `publicKeyHash` returned by `OH_NetStack_GetPinSetForHostName` once on success right after copying in `CertificatePinning::for_hostname`.

## [0.1.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-net-stack-binding-v0.1.4...ohos-net-stack-binding-v0.1.5) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive

## [0.1.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-net-stack-binding-v0.1.2...ohos-net-stack-binding-v0.1.3) - 2026-08-26

### Other

- updated the following local packages: ohos-net-stack-sys
