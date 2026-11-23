pub use crate::prelude::*;

/// Token-2022 transfer hook. `NONE`: no hook. `SAFE`: reviewed, a holder
/// can always sell into the pool. `UNSAFE`: reviewed, can block sells
/// (likely honeypot). `UNKNOWN`: not reviewed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenMarketAuditHook {
    None,
    Unknown,
    Safe,
    Unsafe,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenMarketAuditHook {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::None => serializer.serialize_str("NONE"),
            Self::Unknown => serializer.serialize_str("UNKNOWN"),
            Self::Safe => serializer.serialize_str("SAFE"),
            Self::Unsafe => serializer.serialize_str("UNSAFE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenMarketAuditHook {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NONE" => Ok(Self::None),
            "UNKNOWN" => Ok(Self::Unknown),
            "SAFE" => Ok(Self::Safe),
            "UNSAFE" => Ok(Self::Unsafe),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenMarketAuditHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "NONE"),
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::Safe => write!(f, "SAFE"),
            Self::Unsafe => write!(f, "UNSAFE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
