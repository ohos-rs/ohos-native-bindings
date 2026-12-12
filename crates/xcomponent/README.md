# ohos-xcomponent-binding

This crate is a binding for the xcomponent module in OpenHarmony.

## Install

```shell
cargo add ohos-xcomponent-binding
```

## Usage

Add this crate to your native module and import it from Rust code:

```rust
use ohos_xcomponent_binding as xcomponent;

// Use the safe Rust APIs exposed by `ohos-xcomponent-binding` from your native module.
```

`ohos-xcomponent-binding` exposes the original native touch event stream through
`on_touch_event`. The callback's `TouchEventData::source` identifies the device
that triggered the event. For example, a mouse may also generate touch events
with `source == EventSource::Mouse` and an unknown contact tool. If the source
query fails or the event was converted from the raw struct alone, the source
is `EventSource::Unknown`.

For semantic tap, pan, or swipe recognition, create the
XComponent as an ArkUI native node and attach the system recognizers provided by
`ohos-arkui-binding`; see that crate's XComponent gesture example.

## License

MIT OR Apache-2.0
