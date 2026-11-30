# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-fileshare-binding-v0.2.4...ohos-fileshare-binding-v0.3.0) - 2026-11-30

### Fixed

- *(fileshare)* [**breaking**] expose per-URI policy failures in FileShareError ([#226](https://github.com/ohos-rs/ohos-native-bindings/pull/226))

### Breaking

- `persist_permission`, `revoke_permission`, `activate_permission`, and
  `deactivate_permission` now return `Result<(), FileShareError>` instead of
  `Result<Vec<PolicyErrorResult>, FileShareError>`, matching the OpenHarmony
  NDK contract where per-URI failures are returned alongside `ERR_EPERM`.
- `FileShareError::OperationNotPermitted` now carries `Vec<PolicyErrorResult>`
  with the per-URI failure records returned by the system (empty when none are
  provided).
- `FileShareError::Unknown` now carries the raw unrecognized
  `FileManagement_ErrCode`.
- Removed the unused `FileShareError::ConversionError` variant.

### Added

- Added `FileShareError::policy_errors(&self) -> &[PolicyErrorResult]` to
  inspect per-URI policy failure details on errors.
- Implemented `std::fmt::Display` for `PolicyErrorCode` and
  `PolicyErrorResult`, and included per-URI failure details and unknown error
  codes in `FileShareError`'s `Display` output.

### Fixed

- Preserve per-URI `PolicyErrorResult` details on `ERR_EPERM` instead of
  dropping them on the error branch.
- Guard native policy error and persistent-permission buffers with RAII drop
  guards so early returns or panics cannot leak native memory.
- Validate policy and URI lengths against `c_uint` bounds before FFI calls and
  decode diagnostic C strings lossily so non-UTF-8 paths or messages do not
  mask `ERR_EPERM`.

## [0.2.3](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-fileshare-binding-v0.2.2...ohos-fileshare-binding-v0.2.3) - 2026-08-26

### Other

- updated the following local packages: ohos-fileshare-sys
