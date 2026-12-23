# ohos-preferences-binding

Use [OpenHarmony Preferences](https://developer.huawei.com/consumer/cn/doc/harmonyos-references/capi-oh-preferences-h) to store and retrieve key-value pairs.
The default build requires **API 13** or newer. No feature flag is needed for the baseline APIs.

```rust,no_run
use ohos_preferences_binding::{Preferences, Result};

fn save_settings() -> Result<()> {
    let store = Preferences::open("settings")?;
    store.set_bool("notifications", true)?;
    store.set_int("volume", 7)?;
    store.set_string("language", "中文")?;
    assert_eq!(store.get_string("language")?, "中文");
    store.delete("volume")?;
    store.close()
}
```

Drop closes the handle automatically. Call `close` to check the native status.
XML stores persist changes on close. Native failures preserve the original
status in `PreferencesError::Native(i32)`. The `code()` method returns `None` for
binding errors such as an interior NUL byte in a string input.

## Runtime requirements

| Cargo feature | Minimum runtime API | Additional operations |
| --- | --- | --- |
| Default | 13 | Open and close, bundle and data group options, integer, Boolean and string access, delete a key, observe keys |
| `api-18` | 18 | Query support for XML or GSKV and select the backend with `PreferencesOptions::set_storage_type` |
| `api-23` | 23 | Read and write `Value` including 64-bit integers, doubles, arrays and blobs, get all pairs, test keys, flush XML, clear the cache, delete a store and observe across processes |

Features are cumulative. Select a level supported by the target SDK and every
device loading the binary. A runtime check cannot protect a linked symbol.

```rust,no_run
# #[cfg(feature = "api-23")]
# fn example() -> ohos_preferences_binding::Result<()> {
use ohos_preferences_binding::{PreferencesOptions, StorageType, Value};

let mut options = PreferencesOptions::new("history")?;
options.set_storage_type(StorageType::Xml)?;
let store = options.open()?;
store.set_value("recent", &Value::Int64Array(vec![1, 2, 3]))?;
store.flush()?;
store.close()
# }
```

## Change notifications

Keep the subscription alive while observing. A callback may run on a native
thread and receives owned copies of the changed pairs. Dropping the subscription
unregisters it. Use `unsubscribe` to inspect the native status. A callback that
already started may finish after unregistration.

```rust,no_run
use ohos_preferences_binding::{Preferences, Result};

fn observe_settings(store: &Preferences) -> Result<()> {
    let subscription = store.observe(&["language"], |changes| {
        println!("{changes:?}");
    })?;
    store.set_string("language", "en")?;
    // Keep the subscription for as long as notifications are needed.
    subscription.unsubscribe()
}
```

## License

MIT OR Apache-2.0
