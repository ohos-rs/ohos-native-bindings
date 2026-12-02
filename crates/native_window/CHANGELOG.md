# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-native-window-binding-v0.3.4...ohos-native-window-binding-v0.3.5) - 2026-12-02

### Added

- *(native-window,native-buffer)* expose format/usage/queue/timestamp ops, lazy mapping, and multi-rect damage flush ([#228](https://github.com/ohos-rs/ohos-native-bindings/pull/228))

### Added

- Expose `NativeWindowError::code()` and derive `Clone`, `Copy`, `PartialEq`, and `Eq` on `NativeWindowError`.
- Expose `NativeWindow::{format, set_format, usage, set_usage, buffer_queue_size, set_desired_present_timestamp}` and `NativeWindow::request_buffer_unmapped()` for configuring pixel format/CPU usage and avoiding redundant `mmap`/`munmap` on cached buffers.
- Expose `NativeWindowBuffer::{stride_bytes, seq_num, is_mapped, try_bytes, abort, flush, flush_with_damage}` and `region_from_top_left()` for lazy mapping, multi-rect damage flushing, and buffer-age tracking across 32-bit and 64-bit OpenHarmony targets.

## [0.3.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-native-window-binding-v0.3.3...ohos-native-window-binding-v0.3.4) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive

### Fixed

- Restore cumulative API 16/17 selection and direct native-buffer forwarding.

## [0.3.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-native-window-binding-v0.2.4...ohos-native-window-binding-v0.3.0) - 2026-08-26

### Fixed

- *(ime)* isolate editor sessions and recover stale proxies ([#142](https://github.com/ohos-rs/ohos-native-bindings/pull/142))
