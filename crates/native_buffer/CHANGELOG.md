# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.8](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-native-buffer-binding-v0.2.7...ohos-native-buffer-binding-v0.2.8) - 2026-12-02

### Added

- *(native-window,native-buffer)* expose format/usage/queue/timestamp ops, lazy mapping, and multi-rect damage flush ([#228](https://github.com/ohos-rs/ohos-native-bindings/pull/228))

### Added

- Derive `PartialEq`, `Eq`, and `Hash` on `NativeBufferFormat` and expose `NativeBufferFormat::as_raw()` and `From<NativeBufferFormat> for i32`.
- Expose `NativeBuffer::seq_num()` and `NativeBufferMapping::{seq_num, byte_len, as_mut_ptr, bytes_uninit_mut}` for buffer-age tracking and direct access to mapped native buffer memory.

### Fixed

- Make API 18 inherit API 17 so native features remain cumulative.

## [0.2.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-native-buffer-binding-v0.2.4...ohos-native-buffer-binding-v0.2.5) - 2026-08-26

### Other

- updated the following local packages: ohos-native-buffer-sys, ohos-native-window-sys
