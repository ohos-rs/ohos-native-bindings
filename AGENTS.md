# Native binding constraints

- Native capabilities must be selected by Cargo features and linked through the matching `*-sys` package. Runtime capability loading through `libloading`, `dlopen`, `dlsym`, or equivalent symbol probes is forbidden.
- Keep FFI declarations in `sys/*` and ownership, lifetime validation, null checks and native error handling in the owning binding crate. Applications and framework facades consume binding APIs, not `*-sys` dependencies or locally copied FFI declarations.
- Generated sys declarations must come from SDK headers through `tools/generate`. Add missing headers to the owning generator config and regenerate; do not append handwritten declarations to generated `lib.rs` files.
- Features introducing newer APIs must state their minimum runtime API. Runtime version checks do not make a linked symbol compatible with older loaders. With a feature disabled, its native symbols must not be referenced.
- Every `api-N` feature must inherit the previous API and explicitly forward the same API to each direct native binding/sys dependency that exposes it. Do not rely on a sibling's transitive feature unification. Optional dependencies use `dependency?/api-N`; activate a required capability separately with `dep:dependency`. If a dependency ends at an older API, retain that level through the inherited chain rather than referencing a nonexistent feature. Run `node tools/check-crate-features.mjs --verify-forwarding-only`; the regular CI feature matrix runs this check automatically.

## Binding review checklist

- Preserve native error codes in their original integer type, including unknown codes. Check the SDK success constant and pass failures through a single variant such as `Native(i32)`. Do not mirror individual system errors as Rust variants or per-code helpers. Keep binding validation errors separate.
- Prefer `ohos_enum_derive::EnumFrom` from `ohos-enum-derive` for SDK enum conversions. Preserve API feature gates on variants. Use `try_from_raw` or an explicit fallback when decoding unknown native values.
- Inline simple operations such as checked length conversions at the call site. Only introduce a free function when it serves a clear purpose, such as an FFI callback or shared ownership and validation logic.
- Keep test-only code out of binding `src/` directories. Do not add test modules, mock symbols, conditional branches or public hooks solely for tests. Put regression tests in `tests/` or a dedicated test harness and exercise observable binding behavior. Skip tests that only verify their own mocks.
- Host regressions must use statically linked substitutes or Rust mocks. They must not reintroduce dynamic loaders.

## Commits and pull requests

Use `<area>: <Imperative sentence>` for commit subjects and PR titles. Choose
one lowercase area such as `arkui`, `native_window`, `ci` or `release`. Start
the sentence with a capital letter, omit the final period and aim for 72
characters. Avoid `feat`, `fix` and `chore` prefixes. For a breaking change,
write `<area>!: <Imperative sentence>` and explain the migration. Preserve
the `!` in the squash title or include a `BREAKING CHANGE:` footer in the
merged commit. See the examples in README.md.
