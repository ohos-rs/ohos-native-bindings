# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-audio-binding-v0.1.1...ohos-audio-binding-v0.1.2) - 2026-12-09

### Fixed

- *(audio)* share a single userData callback table across AudioStreamBuilder setters ([#238](https://github.com/ohos-rs/ohos-native-bindings/pull/238))

### Fixed

- share a single heap-allocated `RendererCallbacks` `userData` context across `AudioStreamBuilder` renderer callback setters (`write_data_callback`, `output_device_change_callback`, `interrupt_callback`, `error_callback`) so OpenHarmony's shared `OHAudioStreamBuilder::userData_` slot cannot overwrite another callback's context and trigger type-confusion UB or crashes

## [0.1.1](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-audio-binding-v0.1.0...ohos-audio-binding-v0.1.1) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive

## [0.1.0](https://github.com/ohos-rs/ohos-native-bindings/releases/tag/ohos-audio-binding-v0.1.0) - 2026-11-23

### Added

- add audio & multimodal-input bindings and complete display/udmf/pasteboard/avplayer/arkui/web APIs ([#214](https://github.com/ohos-rs/ohos-native-bindings/pull/214))
