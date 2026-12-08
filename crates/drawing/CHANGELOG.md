# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.11](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.10...ohos-drawing-binding-v0.2.11) - 2026-12-08

### Other

- updated the following local packages: ohos-native-drawing-sys

## [0.2.10](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.9...ohos-drawing-binding-v0.2.10) - 2026-11-27

### Fixed

- support #[fallback] in EnumFrom and guard FFI enum/callback conversions ([#220](https://github.com/ohos-rs/ohos-native-bindings/pull/220))

## [0.2.9](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.8...ohos-drawing-binding-v0.2.9) - 2026-11-19

### Added

- expose ArkUI RenderNode, drawing rounded-rect, dialog keyboard avoid and HiTrace bindings ([#212](https://github.com/ohos-rs/ohos-native-bindings/pull/212))

## [0.2.8](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.7...ohos-drawing-binding-v0.2.8) - 2026-11-09

### Added

- *(drawing)* expose half-leading text style control ([#206](https://github.com/ohos-rs/ohos-native-bindings/pull/206))

### Added

- Add `TextStyle::set_half_leading` to distribute extra line height equally above
  and below text (API 11).

## [0.2.7](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.6...ohos-drawing-binding-v0.2.7) - 2026-10-29

### Added

- *(drawing)* add owned native command recordings ([#202](https://github.com/ohos-rs/ohos-native-bindings/pull/202))

## [0.2.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.5...ohos-drawing-binding-v0.2.6) - 2026-10-27

### Added

- expand ArkUI, Drawing, ResourceManager, and DeviceInfo bindings ([#199](https://github.com/ohos-rs/ohos-native-bindings/pull/199))

- Add owned typography ranges, placeholders, metrics, decorations and ellipsis;
  add fallible `TypographyBuilder::try_add_text` for earlier APIs' C-string limits.
- Add owned image blur and color blend filters, and preserve full 3×3 matrices.

### Breaking

- The unpublished placeholder helper now takes a complete SDK `PlaceholderSpan`;
  the caller selects alignment, baseline and offset.
- The unpublished decoration helper now takes a combinable `TextDecoration`
  mask, including overline. Interior NULs are not replaced on older text APIs;
  `try_add_text` returns an error and existing `add_text` retains its panic contract.

### Added

- Add owned text-shadow construction and `TextStyle::add_shadow` wrappers.
- Add API 25/26 feature forwarding to the native drawing sys crate.

## [0.2.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-drawing-binding-v0.2.2...ohos-drawing-binding-v0.2.3) - 2026-08-26

### Other

- updated the following local packages: ohos-native-drawing-sys
