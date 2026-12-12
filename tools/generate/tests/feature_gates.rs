use std::collections::{BTreeMap, BTreeSet, HashMap};

#[path = "../build/api.rs"]
mod api;
#[path = "../build/feature_gates.rs"]
mod feature_gates;
#[path = "../build/header_since.rs"]
mod header_since;
#[path = "../build/manifest.rs"]
mod manifest;

use api::{ApiVersion, API_26, BASELINE_API_VERSION};

fn generate_fixture() -> (String, BTreeMap<String, ApiVersion>) {
    let headers = header_since::IncludedHeaders::default();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opaque_api.h");
    let raw = bindgen::Builder::default()
        .header_contents("wrapper.h", "#include <opaque_api.h>")
        .clang_arg(format!("-I{}", path.parent().unwrap().display()))
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .parse_callbacks(Box::new(headers.clone()))
        .allowlist_type("ArkUI_.*")
        .allowlist_type("OH_Camera.*")
        .allowlist_function("OH_Camera.*")
        .generate_comments(true)
        .layout_tests(false)
        .generate()
        .unwrap()
        .to_string();
    let since = header_since::HeaderSinceInventory::default()
        .for_headers(headers.paths())
        .unwrap();
    (raw, since)
}

fn gated_structs(source: &str) -> BTreeMap<String, ApiVersion> {
    let file = syn::parse_file(source).unwrap();
    let mut result = BTreeMap::new();
    for item in file.items {
        if let syn::Item::Struct(item) = item {
            for attr in item.attrs.iter().filter(|attr| attr.path().is_ident("cfg")) {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("feature") {
                        let value: syn::LitStr = meta.value()?.parse()?;
                        if let Some(api) = value.value().strip_prefix("api-") {
                            result.insert(item.ident.to_string(), api.parse().unwrap());
                        }
                    }
                    Ok(())
                })
                .unwrap();
            }
        }
    }
    result
}

#[test]
fn nested_callback_infers_opaque_since_without_header_metadata() {
    let (raw, _) = generate_fixture();
    let (output, _, usage) =
        feature_gates::add_feature_gates(&raw, BASELINE_API_VERSION, &BTreeMap::new(), None);
    assert!(output.contains(r#"#[cfg(feature = "api-26.0.0")]"#));
    assert!(!output.contains(r#"#[cfg(feature = "api-26")]"#));
    assert_eq!(usage.get("ArkUI_ParallelGestureEvent"), Some(&API_26));
    assert_eq!(gated_structs(&output)["ArkUI_ParallelGestureEvent"], API_26);

    // Changing only the callback's layout must not change its dependencies.
    let start = raw.find("    pub setGestureParallelTo:").unwrap();
    let end = start + raw[start..].find("\n}").unwrap();
    let compact = format!(
        "{}{}{}",
        &raw[..start],
        raw[start..end]
            .lines()
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" "),
        &raw[end..],
    );
    let (compact_output, _, _) =
        feature_gates::add_feature_gates(&compact, BASELINE_API_VERSION, &BTreeMap::new(), None);
    assert_eq!(gated_structs(&output), gated_structs(&compact_output));
}

#[test]
fn filtered_functions_do_not_erase_opaque_header_since() {
    let (raw, since) = generate_fixture();
    assert!(!raw.contains("OH_MetadataObjectExt_GetType"));
    assert_eq!(since["OH_Camera_MetadataObjectExt"], API_26);

    // Exercise both local and cross-crate passes, as the real generator does.
    let (_, _, usage) = feature_gates::add_feature_gates(&raw, BASELINE_API_VERSION, &since, None);
    let mut global_usage = HashMap::new();
    feature_gates::merge_symbol_usage_min(&mut global_usage, &usage);
    let (output, _, _) =
        feature_gates::add_feature_gates(&raw, BASELINE_API_VERSION, &since, Some(&global_usage));
    let gates = gated_structs(&output);
    assert_eq!(gates["ArkUI_ParallelGestureEvent"], API_26);
    assert_eq!(gates["OH_Camera_MetadataObjectExt"], API_26);
    assert!(!output.contains("OH_MetadataObjectExt_GetType"));
}

#[test]
fn multiline_impl_fn_does_not_swallow_following_extern_gates() {
    let raw = r#"
#[doc = " @since 12"]
pub struct SampleId {
    pub _bitfield_1: [u8; 8usize],
}
impl SampleId {
    #[inline]
    pub fn new_bitfield_1(
        valid: u64,
        chain_id: u64,
    ) -> [u8; 8usize] {
        let _ = (valid, chain_id);
        [0; 8]
    }
}
#[doc = " @since 19"]
pub type Sample_Level = u32;
extern "C" {
    #[doc = " @since 19"]
    pub fn OH_Sample_StartEx(level: Sample_Level);
}
#[doc = " @since 22"]
pub type OH_Sample_Listener = ::std::option::Option<unsafe extern "C" fn(enabled: bool)>;
extern "C" {
    #[doc = " @since 22"]
    pub fn OH_Sample_Register(cb: OH_Sample_Listener) -> i32;
}
"#;
    let (output, versions, _) =
        feature_gates::add_feature_gates(raw, BASELINE_API_VERSION, &BTreeMap::new(), None);
    assert!(versions.contains(&ApiVersion(19, None)));
    assert!(versions.contains(&ApiVersion(22, None)));
    let file = syn::parse_file(&output).unwrap();
    let has_api_cfg = |attrs: &[syn::Attribute], expected: &str| {
        attrs.iter().any(|attr| {
            let mut matched = false;
            if attr.path().is_ident("cfg") {
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("feature") {
                        let value: syn::LitStr = meta.value()?.parse()?;
                        matched = value.value() == expected;
                    }
                    Ok(())
                });
            }
            matched
        })
    };
    let mut saw_start_ex = false;
    let mut saw_register = false;
    for item in file.items {
        match item {
            syn::Item::Impl(item_impl) => {
                for impl_item in item_impl.items {
                    if let syn::ImplItem::Fn(func) = impl_item {
                        assert!(
                            !has_api_cfg(&func.attrs, "api-19")
                                && !has_api_cfg(&func.attrs, "api-22"),
                            "impl fn should not inherit later extern gates"
                        );
                    }
                }
            }
            syn::Item::ForeignMod(foreign) => {
                for foreign_item in foreign.items {
                    if let syn::ForeignItem::Fn(func) = foreign_item {
                        if func.sig.ident == "OH_Sample_StartEx" {
                            saw_start_ex = true;
                            assert!(has_api_cfg(&func.attrs, "api-19"));
                        } else if func.sig.ident == "OH_Sample_Register" {
                            saw_register = true;
                            assert!(has_api_cfg(&func.attrs, "api-22"));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    assert!(saw_start_ex);
    assert!(saw_register);
}

#[test]
fn baseline_and_patch_gates_preserve_exact_sdk_versions() {
    let (raw, since) = generate_fixture();
    let patch = "26.0.1".parse::<ApiVersion>().unwrap();
    for baseline in [API_26, patch] {
        let (output, versions, _) = feature_gates::add_feature_gates(&raw, baseline, &since, None);
        assert!(versions.is_empty());
        assert!(!output.contains("cfg(feature = \"api-"));
        assert!(output.contains("pub setGestureParallelTo"));
    }

    let updated = raw.replace(
        "Callback setter. @since 26.0.0",
        "Callback setter. @since 26.0.1",
    );
    let (output, versions, _) = feature_gates::add_feature_gates(&updated, API_26, &since, None);
    assert_eq!(versions, BTreeSet::from([patch]));
    assert!(output.contains("    #[cfg(feature = \"api-26.0.1\")]\n    pub setGestureParallelTo"));
}

#[test]
fn only_versions_above_the_baseline_get_features_and_aliases() {
    use std::fs;
    use std::path::Path;
    use toml_edit::DocumentMut;

    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("usb-ddk.toml");
    fs::write(
        &path,
        include_str!("../../../sys/ohos-usb-ddk-sys/Cargo.toml"),
    )
    .unwrap();
    let patch = "26.0.1".parse::<ApiVersion>().unwrap();
    let api18 = ApiVersion(18, None);
    let versions = BTreeSet::from([
        ApiVersion(17, None),
        api18,
        ApiVersion(19, None),
        API_26,
        patch,
    ]);
    manifest::sync_manifest_api_features(&path, api18, &versions, &HashMap::new()).unwrap();
    let manifest = fs::read_to_string(&path)
        .unwrap()
        .parse::<DocumentMut>()
        .unwrap();
    let features = &manifest["features"];
    assert!(features.get("api-17").is_none());
    assert!(features.get("api-18").is_none());
    assert!(features["api-19"].as_array().unwrap().is_empty());
    assert_eq!(features["api-26.0.0"][0].as_str(), Some("api-19"));
    assert_eq!(features["api-26"][0].as_str(), Some("api-26.0.0"));
    assert_eq!(features["api-26.0.1"][0].as_str(), Some("api-26.0.0"));

    manifest::sync_manifest_api_features(&path, API_26, &versions, &HashMap::new()).unwrap();
    let manifest = fs::read_to_string(&path)
        .unwrap()
        .parse::<DocumentMut>()
        .unwrap();
    let features = manifest["features"].as_table().unwrap();
    assert_eq!(features.len(), 2);
    assert!(features["api-26.0.1"].as_array().unwrap().is_empty());

    manifest::sync_manifest_api_features(&path, patch, &versions, &HashMap::new()).unwrap();
    let manifest = fs::read_to_string(&path)
        .unwrap()
        .parse::<DocumentMut>()
        .unwrap();
    let features = manifest["features"].as_table().unwrap();
    assert_eq!(features.len(), 1);
    assert!(features["default"].as_array().unwrap().is_empty());
}
