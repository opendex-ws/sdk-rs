pub use crate::prelude::*;

/// Holder-distribution category affected by this update: `TOP10`, `SNIPER`, `BUNDLER`, `DEV`, `INSIDER`, or `TRADER`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenHolderDistributionUpdateBucket {
    Top10,
    Sniper,
    Bundler,
    Dev,
    Insider,
    Trader,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenHolderDistributionUpdateBucket {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Top10 => serializer.serialize_str("TOP10"),
            Self::Sniper => serializer.serialize_str("SNIPER"),
            Self::Bundler => serializer.serialize_str("BUNDLER"),
            Self::Dev => serializer.serialize_str("DEV"),
            Self::Insider => serializer.serialize_str("INSIDER"),
            Self::Trader => serializer.serialize_str("TRADER"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenHolderDistributionUpdateBucket {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "TOP10" => Ok(Self::Top10),
            "SNIPER" => Ok(Self::Sniper),
            "BUNDLER" => Ok(Self::Bundler),
            "DEV" => Ok(Self::Dev),
            "INSIDER" => Ok(Self::Insider),
            "TRADER" => Ok(Self::Trader),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenHolderDistributionUpdateBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Top10 => write!(f, "TOP10"),
            Self::Sniper => write!(f, "SNIPER"),
            Self::Bundler => write!(f, "BUNDLER"),
            Self::Dev => write!(f, "DEV"),
            Self::Insider => write!(f, "INSIDER"),
            Self::Trader => write!(f, "TRADER"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
