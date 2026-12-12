use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::ops::Bound::{Excluded, Unbounded};
use std::path::Path;

use anyhow::Context;
use toml_edit::{value, Array, DocumentMut};

use super::api::{ApiVersion, API_26};

/// Synchronize API entries without rewriting other features or package metadata.
/// Dependencies in the same run use their planned levels regardless of generation order.
pub(crate) fn sync_manifest_api_features(
    path: &Path,
    baseline: ApiVersion,
    versions: &BTreeSet<ApiVersion>,
    selected: &HashMap<&str, ApiVersion>,
) -> anyhow::Result<()> {
    let original = fs::read_to_string(path)?;
    let mut doc = original.parse::<DocumentMut>()?;
    let mut dependencies = Vec::new();
    for (name, dep) in doc
        .get("dependencies")
        .and_then(|v| v.as_table())
        .into_iter()
        .flatten()
    {
        let package = dep.get("package").and_then(|v| v.as_str()).unwrap_or(name);
        if !package.ends_with("-sys") {
            continue;
        }
        let optional = dep.get("optional").and_then(|v| v.as_bool()) == Some(true);
        let prefix = if optional {
            format!("{name}?")
        } else {
            name.to_owned()
        };
        let available = if let Some(&minimum) = selected.get(package) {
            let mut names: BTreeSet<_> = versions
                .range((Excluded(minimum), Unbounded))
                .map(|v| format!("api-{v}"))
                .collect();
            if names.contains("api-26.0.0") {
                names.insert("api-26".to_owned());
            }
            names
        } else {
            // A targeted run can depend on a sys crate with an older feature set.
            let sys = path.ancestors().nth(2).context("missing sys directory")?;
            let manifest =
                fs::read_to_string(sys.join(package).join("Cargo.toml"))?.parse::<DocumentMut>()?;
            manifest["features"]
                .as_table()
                .context("missing dependency features")?
                .iter()
                .map(|(key, _)| key.to_owned())
                .collect()
        };
        dependencies.push((prefix, available));
    }

    let mut planned = Vec::new();
    let mut previous = None;
    for &version in versions.range((Excluded(baseline), Unbounded)) {
        let feature = format!("api-{version}");
        let mut enabled: Vec<String> = previous.into_iter().collect();
        for (name, available) in &dependencies {
            if available.contains(&feature) {
                enabled.push(format!("{name}/{feature}"));
            } else if version == API_26 && available.contains("api-26") {
                enabled.push(format!("{name}/api-26"));
            }
        }
        planned.push((feature.clone(), enabled));
        if version == API_26 {
            let mut alias = vec![feature.clone()];
            for (name, available) in &dependencies {
                if available.contains("api-26") {
                    alias.push(format!("{name}/api-26"));
                }
            }
            planned.push(("api-26".to_owned(), alias));
        }
        previous = Some(feature);
    }

    let features = doc["features"]
        .as_table_mut()
        .context("missing features table")?;
    features
        .retain(|name, _| !name.starts_with("api-") || planned.iter().any(|(key, _)| key == name));
    for (name, enabled) in planned {
        // Leave existing comments and formatting intact on repeated runs.
        if features
            .get(&name)
            .and_then(|item| item.as_array())
            .is_some_and(|entries| {
                entries
                    .iter()
                    .map(|v| v.as_str())
                    .eq(enabled.iter().map(|s| Some(s.as_str())))
            })
        {
            continue;
        }
        features.insert(&name, value(Array::from_iter(enabled)));
    }
    let updated = doc.to_string();
    if updated != original {
        fs::write(path, updated)?;
    }
    Ok(())
}
