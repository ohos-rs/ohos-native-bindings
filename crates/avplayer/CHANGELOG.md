# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-avplayer-binding-v0.1.2...ohos-avplayer-binding-v0.1.3) - 2026-12-08

### Added

- *(avplayer)* add safe closure on_info and on_error callbacks ([#236](https://github.com/ohos-rs/ohos-native-bindings/pull/236))

### Added

- add safe closure callback registration (`AvPlayer::on_info` and `AvPlayer::on_error`) with panic isolation and drain-before-free ownership

## [0.1.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-avplayer-binding-v0.1.1...ohos-avplayer-binding-v0.1.2) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive

## [0.1.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-avplayer-binding-v0.1.0...ohos-avplayer-binding-v0.1.1) - 2026-11-23

### Added

- add audio & multimodal-input bindings and complete display/udmf/pasteboard/avplayer/arkui/web APIs ([#214](https://github.com/ohos-rs/ohos-native-bindings/pull/214))
