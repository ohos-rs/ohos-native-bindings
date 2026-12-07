# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.3.5...ohos-web-binding-v0.3.6) - 2026-12-07

### Added

- *(web,resource-manager)* complete ArkWeb engine/cookie/protocol and ResourceManager configuration bindings ([#231](https://github.com/ohos-rs/ohos-native-bindings/pull/231))

### Added

- Forward `api-24`, `api-25`, and `api-26` features to `ohos-web-sys`.
- Expose `WebEngine::set_active_version` (API 20), `WebEngineVersion::as_raw` / `From<WebEngineVersion> for u32`, and `WebEngine::set_lazy_initialize_in_cookie_manager` (API 22).
- Expose `CookieManager::try_new`, `CookieManager::is_available`, `CookieManager::save_cookie_async` (API 20), `CookieManager::fetch_cookie_sync_with_partitioned` (API 26), and serialized `CookieManager::fetch_cookie_async` (API 26).
- Expose `Controller::try_new`, `Controller::is_available`, `Controller::delete_javascript_register`, `Controller::register_async_javascript_proxy`, `Controller::last_javascript_proxy_calling_frame_url` (API 14), `Web::delete_javascript_register`, `Web::clear_scheme_handlers`, `Web::load_data` (API 15), and `CustomProtocol::set_service_worker_handler` / `clear_service_worker_handlers`.
- Expose `ArkWebResponse::try_new`, `ResourceHandle::raw`, `ResourceHandle::fail_with_error`, `ResourceHandle::fail_with_error_v2` (API 20), and `ResourceHandle::destroy`.

### Fixed

- Implement `Drop` for `ArkWebResponse` to call `OH_ArkWeb_DestroyResponse` instead of leaking native response objects.
- Guard `CommonString` and `CommonBytes` against null native pointers before reading or releasing.
- Avoid leaking `CustomProtocolHandler` in `Web::custom_protocol` when `OH_ArkWeb_SetSchemeHandler` returns `false`, and return an error instead of panicking on interior NULs.

## [0.3.5](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.3.4...ohos-web-binding-v0.3.5) - 2026-11-28

### Added

- *(web)* expose ResourceRequest identity and user data APIs ([#222](https://github.com/ohos-rs/ohos-native-bindings/pull/222))

### Added

- Expose `ResourceRequest::raw()`, `ResourceRequest::as_id()`, `ResourceRequest::set_user_token()` / `user_token()`, `ResourceRequest::set_user_data()` / `user_data()`, and derive `Debug`, `PartialEq`, `Eq`, and `Hash` on `ResourceRequest` so custom protocol handlers can correlate and attach per-request state across `on_request_start` and `on_request_stop`.

### Fixed

- Reclaim `CustomProtocolHandlerContext` user data on `CustomProtocolHandler::drop` and guard `on_request_start` / `on_request_stop` FFI callbacks against null pointers and unwinding panics.

## [0.3.4](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.3.3...ohos-web-binding-v0.3.4) - 2026-11-27

### Fixed

- support #[fallback] in EnumFrom and guard FFI enum/callback conversions ([#220](https://github.com/ohos-rs/ohos-native-bindings/pull/220))

## [0.3.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.3.2...ohos-web-binding-v0.3.3) - 2026-11-23

### Added

- add audio & multimodal-input bindings and complete display/udmf/pasteboard/avplayer/arkui/web APIs ([#214](https://github.com/ohos-rs/ohos-native-bindings/pull/214))

## [0.3.2](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.3.1...ohos-web-binding-v0.3.2) - 2026-11-12

### Added

- *(web)* expose Controller and Web run_javascript bindings ([#210](https://github.com/ohos-rs/ohos-native-bindings/pull/210))

### Added

- Add `Web::run_javascript` and `Controller::run_javascript` for evaluating
  JavaScript on an attached `Web` component and receiving the single-shot result
  bytes via a `Send + 'static` completion callback.
- Add `WebEngine::active_version` (API 20) and `WebEngine::is_evergreen`
  (API 23), selected and linked through Cargo features.

### Breaking changes

- HTTP body reads consume the stream and initialize lazily. Single reads return
  ownership with the bytes; full reads and errors close the stream.
- Report typed errors through one completion callback; initialize explicitly only
  when metadata is needed before reading.
- Prevent overlapping operations through ownership, preserve the current position,
  and handle synchronous callbacks without recursive reads through EOF.
- Keep native streams and output buffers owned by the pending operation until
  completion, without shared handles or self-retaining reference cycles.

## [0.2.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-web-binding-v0.2.2...ohos-web-binding-v0.2.3) - 2026-08-26

### Other

- migrate examples UI workspace ([#143](https://github.com/ohos-rs/ohos-native-bindings/pull/143))
