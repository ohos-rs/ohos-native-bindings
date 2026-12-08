# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.11](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-binding-v0.0.10...ohos-image-native-binding-v0.0.11) - 2026-12-08

### Fixed

- *(image-native,net-stack,fileuri)* fix FFI memory ownership, out-pointer, and link libraries ([#237](https://github.com/ohos-rs/ohos-native-bindings/pull/237))

### Fixed

- Fix double-free and use-after-free in `ImageSourceInfo::mime_type` by copying the borrowed `Image_String` buffer returned by `OH_ImageSourceInfo_GetMimeType` into Rust-owned storage without calling `libc::free`.
- Fix process-wide static cache corruption and double-free in `ImageSource::supported_formats` and `ImagePacker::supported_formats` by copying `Image_MimeType` entries without freeing native cache pointers.
- Copy native-allocated `Image_String` outputs into Rust-owned storage and immediately free the `malloc()` buffer once on success inside `output_string`, removing foreign-pointer retention from `ImageString`.
- Fix invalid null out-pointer in `PixelMap::metadata` by passing a pointer to zero-initialized stack storage instead of `&mut ptr::null_mut()`.

## [0.0.10](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-binding-v0.0.9...ohos-image-native-binding-v0.0.10) - 2026-12-02

### Other

- updated the following local packages: ohos-native-buffer-binding

## [0.0.9](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-binding-v0.0.8...ohos-image-native-binding-v0.0.9) - 2026-11-27

### Other

- updated the following local packages: ohos-enum-derive

### Fixed

- Forward API levels directly to the native-buffer binding.
- Gate the native color-space handle and its export behind API 13 so default-feature builds and package verification succeed.

## [0.0.6](https://github.com/ohos-rs/ohos-native-bindings/compare/ohos-image-native-binding-v0.0.5...ohos-image-native-binding-v0.0.6) - 2026-08-26

### Other

- updated the following local packages: ohos-native-buffer-sys, ohos-resource-manager-sys, ohos-image-native-sys, ohos-native-buffer-binding
