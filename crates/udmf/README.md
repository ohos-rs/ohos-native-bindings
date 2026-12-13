# ohos-udmf-binding

This crate is a binding for the UDMF module in OpenHarmony.

## Install

```shell
cargo add ohos-udmf-binding
```

## Usage

Add this crate to your native module and import it from Rust code:

```rust
use ohos_udmf_binding as udmf;

// Use the safe Rust APIs exposed by `ohos-udmf-binding` from your native module.
```

## General entries and type identifiers

`UdmfRecord::add_general_entry(type_id, bytes)` copies a custom entry into the
native record. The SDK validates the supported identifiers and size (the
general-entry API accepts up to 4 KiB). Use typed UDS methods for standard UDS
records such as plain text, HTML and pixel maps.

The upstream `OH_UdmfRecord_AddGeneralEntry` rejects `count == 0`.
Empty input returns `UdmfError::EmptyEntry` before a native call, with no sentinel
encoding. General entries store an `ARRAY_BUFFER`; built-in plain-text and
HTML UDS records are not readable as raw bytes through `general_entry`.
For other apps' standard text clipboards, call `plain_text()` / `html()` on
`UdmfRecord` or `UdmfRecordRef`, then the existing UDS content getters.
These typed methods return independently owned UDS instances (API 12).
Both upstream facts are in
[`framework/ndkimpl/data/udmf.cpp`](https://github.com/openharmony/distributeddatamgr_udmf/blob/master/framework/ndkimpl/data/udmf.cpp)
(`OH_UdmfRecord_AddGeneralEntry` and `GetValueFromUint8Array`).

`UdmfRecord::general_entry` and `UdmfRecordRef::general_entry` return owned
byte vectors copied from record-owned storage. `types()` returns copied
identifiers on owned records, borrowed records and `UdmfData`.
`UdmfData::has_type(&str)` queries the SDK directly. These APIs are available
at the crate's baseline API 12 and reject interior NUL identifiers.

Native type arrays and entry buffers stay owned by the record/data container;
Rust return values remain valid after the native cache changes or is destroyed.
See the [UDMF API reference](https://github.com/openharmony/docs/blob/master/en/application-dev/reference/apis-arkdata/capi-udmf-h.md)
and [native cache implementation](https://github.com/openharmony/distributeddatamgr_udmf/blob/master/framework/ndkimpl/data/udmf.cpp)
for the source ownership contract.

## Hyperlinks and binary records

Hyperlinks work on API 12. Both `UdmfRecord` and `UdmfRecordRef` return a
hyperlink handle that remains usable after the original record is dropped.

```rust,no_run
use ohos_udmf_binding::{UdmfError, UdmfRecord, UdsHyperlink};

# fn example() -> Result<(), UdmfError> {
let link = UdsHyperlink::new()?;
link.set_url("https://example.org/")?;
link.set_description("Example")?;
let record = UdmfRecord::try_new()?;
record.add_hyperlink(&link)?;
let received = record.hyperlink()?;
assert_eq!(received.url()?, "https://example.org/");
assert_eq!(received.description()?, "Example");
# Ok(())
# }
```

Enable `api-13` for typed array buffers. The SDK assigns the type when it
adds a buffer to a record, so this call takes an exclusive borrow. A buffer
returned by `array_buffer()` owns its storage. Its byte slice borrows that
storage for the lifetime of the buffer.

```rust,no_run
use ohos_udmf_binding::{UdmfError, UdmfRecord, UdsArrayBuffer};

# fn example() -> Result<(), UdmfError> {
let mut bytes = UdsArrayBuffer::from_bytes(&[0, 1, 255])?;
let record = UdmfRecord::try_new()?;
record.add_array_buffer("com.example.binary", &mut bytes)?;
let received = record.array_buffer("com.example.binary")?;
drop(record);
assert_eq!(received.as_bytes()?, &[0, 1, 255]);
# Ok(())
# }
```

The [native array buffer functions](https://github.com/openharmony/distributeddatamgr_udmf/blob/master/framework/ndkimpl/data/udmf.cpp)
use the general-entry representation and share its size limit. Use
`general_entry()` for an owned Rust vector on API 12 or later.

In an API 26 emulator drag test, ArkTS `ApplicationDefinedRecord` with
`applicationDefinedType` and `rawData` preserved the exact RTF and WAV
bytes. For the same identifiers, `new UnifiedRecord(type, arrayBuffer)`
produced a different representation. Both native getters returned
`20400000` in that case. A matching identifier alone does not guarantee a
readable binary payload.

## License

MIT OR Apache-2.0
