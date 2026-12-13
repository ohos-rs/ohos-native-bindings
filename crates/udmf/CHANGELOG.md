# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.1.3...ohos-udmf-binding-v0.1.4) - 2026-12-13

### Added

- *(arkui,udmf)* expose drag offers, hyperlinks and typed array buffers ([#248](https://github.com/ohos-rs/ohos-native-bindings/pull/248))

### Added

- Added `UdsHyperlink` and `UdmfRecord::add_hyperlink` for URLs and descriptions on API 12. Both owned and borrowed records support `hyperlink()`.
- Added `UdsArrayBuffer`, `UdmfRecord::add_array_buffer` and `array_buffer()` on owned and borrowed records behind `api-13`. The returned buffer owns the native storage and lends its bytes through `as_bytes()`.

## [0.1.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.1.2...ohos-udmf-binding-v0.1.3) - 2026-12-08

### Other

- updated the following local packages: ohos-image-native-binding, ohos-udmf-sys

## [0.1.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.1.1...ohos-udmf-binding-v0.1.2) - 2026-12-02

### Other

- updated the following local packages: ohos-image-native-binding

## [0.1.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.1.0...ohos-udmf-binding-v0.1.1) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive, ohos-image-native-binding

## [0.1.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.0.8...ohos-udmf-binding-v0.1.0) - 2026-11-23

### Added

- add audio & multimodal-input bindings and complete display/udmf/pasteboard/avplayer/arkui/web APIs ([#214](https://github.com/ohos-rs/ohos-native-bindings/pull/214))

### Added

- Add API-12 general-entry byte copies and type enumeration for owned and
  borrowed records, plus data-container type enumeration and membership queries.
- Add API-12 `plain_text()` / `html()` typed getters on owned and borrowed
  records for interoperation with standard text clipboards.
- Reject empty general-entry input before native calls with `UdmfError::EmptyEntry`.

- Add fallible file-URI records and typed file URI/type getters and setters (API 13).
- Add fallible data and record allocation.

### Breaking

- `UdmfError` has a new `EmptyEntry` variant. Update exhaustive matches.

### Fixed

- Release owned UDMF containers on drop. Return lifetime-bound, non-owning records from `record`/`records`; these methods and `add_record` now require mutable container access.

## [0.0.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-udmf-binding-v0.0.5...ohos-udmf-binding-v0.0.6) - 2026-08-26

### Other

- updated the following local packages: ohos-udmf-sys, ohos-image-native-binding
