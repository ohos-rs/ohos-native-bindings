use std::fmt;
use std::str::FromStr;

use once_cell::sync::Lazy;
use regex::Regex;

/// Keep integer API levels distinct from SDK releases with a minor and patch.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct ApiVersion(pub u32, pub Option<(u32, u32)>);

pub(crate) const BASELINE_API_VERSION: ApiVersion = ApiVersion(12, None);
pub(crate) const API_26: ApiVersion = ApiVersion(26, Some((0, 0)));

impl FromStr for ApiVersion {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> anyhow::Result<Self> {
        let mut parts = value.split('.');
        let major = parts.next().unwrap().parse()?;
        match (parts.next(), parts.next(), parts.next()) {
            (None, None, None) if major == 26 => Ok(API_26),
            (None, None, None) => Ok(Self(major, None)),
            (Some(minor), Some(patch), None) => {
                Ok(Self(major, Some((minor.parse()?, patch.parse()?))))
            }
            _ => anyhow::bail!("invalid API version {value}"),
        }
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        if let Some((minor, patch)) = self.1 {
            write!(f, ".{minor}.{patch}")?;
        }
        Ok(())
    }
}

impl ApiVersion {
    pub(crate) fn since(text: &str) -> Option<Self> {
        static SINCE: Lazy<Regex> =
            Lazy::new(|| Regex::new(r"[@\\]since\s+(\d+(?:\.\d+)*)").unwrap());
        SINCE
            .captures_iter(text)
            .filter_map(|cap| cap[1].parse().ok())
            .min()
    }
}
