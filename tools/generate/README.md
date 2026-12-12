## Generate tool

This tool generates sys crates from the OpenHarmony SDK using `ohrs` and bindgen.

### Run

1. Add the header paths, symbol allowlist and library name in `build/config`.
2. Export the config in `build/config/mod.rs` and register it in `build/main.rs`.
3. Run `ohrs build --arch aarch` from this directory, then format from the workspace root.

The generator processes all registered sys crates. Check the resulting diff before
committing. `native_child_process` uses `AbilityKit/native_child_process.h` and links
`child_process`, following the same registration path as the other components.

To regenerate a selected API without rewriting unrelated sys crates, set
`OHOS_BINDINGS_GENERATE_ONLY=ohos-native-image-sys` (comma-separated crate names).
NativeImage declarations are generated from `native_image/native_image.h`, including
their API gates; maintain declarations through the generator configuration.

Set `SysConfig.baseline` to the library's minimum runtime API. The baseline
is available by default. Only newer versions get Cargo features and
declaration gates. Regeneration removes features at or below the baseline.
For example, the first feature is `api-13` for the API 12 USB DDK baseline
and `api-19` for the API 18 SCSI baseline. USB Manager requires 26.0.1
and currently has no version features.

The generator preserves complete `@since` versions. Only `api-26.0.0` has
a compatibility alias, `api-26`. Later releases inherit the full version name.
Forward each supported feature from the binding to its sys dependency and run
`node tools/check-crate-features.mjs --verify-forwarding-only` from the root.

For opaque records whose comments bindgen drops, the generator recovers annotations
from forward declarations in the included headers and combines them with the
earliest documented uses of shared types. Nested callback fields are parsed as
complete Rust declarations so parameter commas cannot truncate their dependencies.

### Regression tests

With libclang available (set `LIBCLANG_PATH` if needed), run from the workspace root:

```sh
OHOS_BINDINGS_SKIP_GENERATION=1 cargo test -p generate
```

This runs fixture-based generation tests without regenerating workspace bindings
or requiring an OpenHarmony SDK. Leave `OHOS_BINDINGS_SKIP_GENERATION` unset when
generating the sys crates.
