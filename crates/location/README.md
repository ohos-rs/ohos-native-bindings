# ohos-location-binding

Use [OpenHarmony LocationKit](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-oh-location-h) to query the system location switch and subscribe to location updates.
The default build requires **API 13** or newer. No feature flag is needed for the baseline APIs.

```rust,no_run
use ohos_location_binding::{
    is_locating_enabled, LocationRequestConfig, Result, UseScene,
};

fn track_location() -> Result<()> {
    if !is_locating_enabled()? {
        return Ok(());
    }

    let mut config = LocationRequestConfig::new()?;
    config.set_use_scene(UseScene::Navigation).set_interval(2)?;

    let subscription = config.start(|location| {
        let basic = location.basic_info();
        println!("({}, {})", basic.latitude, basic.longitude);
        if let Ok(extra) = location.additional_info() {
            println!("{extra}");
        }
    })?;

    // Keep the subscription alive while receiving updates.
    subscription.stop()
}
```

Starting and stopping locating requires the `ohos.permission.APPROXIMATELY_LOCATION`
permission. Native failures preserve the original `Location_ResultCode` in
`LocationError::Native(u32)`. The `code()` method returns `None` for binding
validation errors such as an interval smaller than 1 second.

## Runtime requirements

| Cargo feature | Minimum runtime API | Operations |
| --- | --- | --- |
| Default | 13 | Query location switch status, configure use or power consumption scenes and intervals, start and stop locating, read basic and JSON additional location info |

Features from `api-14` through `api-26.0.1` (`api-26` aliases `api-26.0.0`) are
forwarded to `ohos-location-sys` for workspace version alignment.

## Subscription lifecycle

Keep [`LocationSubscription`] alive while locating. Callbacks run on a native
thread and receive a borrowed [`LocationInfo`] that is valid only for the
duration of the callback. Dropping the subscription stops locating
automatically; call [`LocationSubscription::try_stop`] to retry on native stop
errors without giving up ownership, or [`LocationSubscription::stop`] to consume
the subscription and inspect the native status. An in-flight callback that
already started may finish after stopping, and late callbacks delivered after
stopping are ignored.

## License

MIT OR Apache-2.0
