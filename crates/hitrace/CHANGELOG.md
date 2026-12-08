# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-hitrace-binding-v0.1.0...ohos-hitrace-binding-v0.2.0) - 2026-12-08

### Added

- *(hitrace)* [**breaking**] derive EnumFrom, type chain/listener APIs, and complete HiTrace bindings ([#234](https://github.com/ohos-rs/ohos-native-bindings/pull/234))

### Breaking

- `begin_chain`, `current_id`, `set_id`, `create_span`, and `is_id_valid` now use typed `TraceId` and `TraceFlags` instead of raw `sys::HiTraceId` and `i32`.
- `register_trace_listener` and `unregister_trace_listener` (`api-22`) now return `Result<_, TraceListenerError>` instead of raw `Result<_, i32>`.
- Removed the redundant `count` alias; use `count_trace` instead.

### Added

- Derive `EnumFrom` (`ohos-enum-derive`) for `OutputLevel` (`api-19`), `TraceFlag`, `TracepointType`, and `CommunicationMode`, and add `TraceFlags` bitflags.
- Add `TraceId` covering the complete HiTraceChain C API (`OH_HiTrace_InitId`, `IdFromBytes`, `IdToBytes`, `IsFlagEnabled`, `EnableFlag` with `&mut self`, `GetFlags`/`SetFlags`, `GetChainId`/`SetChainId`, `GetSpanId`/`SetSpanId`, `GetParentSpanId`/`SetParentSpanId`, `SetId`, and format-string-safe `Tracepoint`), plus top-level `tracepoint`.
- Add `TraceListenerError` (`api-22`) implementing `Display` and `std::error::Error`.
- Add RAII guards `AsyncScope`, `AsyncScopeEx` (`api-19`), `ChainScope` (no-op on drop when nested inside an existing chain), and `TraceListener` (`api-22`).

## [0.1.0](https://github.com/ohos-rs/ohos-native-bindings/releases/tag/ohos-hitrace-binding-v0.1.0) - 2026-11-19

### Added

- expose ArkUI RenderNode, drawing rounded-rect, dialog keyboard avoid and HiTrace bindings ([#212](https://github.com/ohos-rs/ohos-native-bindings/pull/212))
