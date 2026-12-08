# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-fileuri-binding-v0.2.4...ohos-fileuri-binding-v0.2.5) - 2026-12-08

### Fixed

- *(image-native,net-stack,fileuri)* fix FFI memory ownership, out-pointer, and link libraries ([#237](https://github.com/ohos-rs/ohos-native-bindings/pull/237))

### Fixed

- Copy and immediately free `malloc()`-allocated `OH_FileUri_Get*` result strings only on `ERR_OK`, preventing leaks on UTF-8 conversion errors and avoiding error-path double-frees.

## [0.2.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-fileuri-binding-v0.2.2...ohos-fileuri-binding-v0.2.3) - 2026-08-26

### Other

- updated the following local packages: ohos-fileuri-sys
