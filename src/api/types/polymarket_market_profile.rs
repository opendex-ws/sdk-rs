pub use crate::prelude::*;

/// Exchange to check or approve. Use `neg_risk` for negative-risk CTF markets
/// and `v2` for Polymarket Protocol V2 markets (ExchangeV3, binary and
/// negative-risk).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PolymarketMarketProfile {
    Normal,
    NegRisk,
    V2,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PolymarketMarketProfile {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Normal => serializer.serialize_str("normal"),
            Self::NegRisk => serializer.serialize_str("neg_risk"),
            Self::V2 => serializer.serialize_str("v2"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PolymarketMarketProfile {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "normal" => Ok(Self::Normal),
            "neg_risk" => Ok(Self::NegRisk),
            "v2" => Ok(Self::V2),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PolymarketMarketProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normal => write!(f, "normal"),
            Self::NegRisk => write!(f, "neg_risk"),
            Self::V2 => write!(f, "v2"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
