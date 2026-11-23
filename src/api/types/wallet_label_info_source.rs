pub use crate::prelude::*;

/// Which platform supplied the label. Absent when the stored value does not
/// normalize to a known platform.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletLabelInfoSource {
    Fomo,
    Pumpfun,
    Kol,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletLabelInfoSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fomo => serializer.serialize_str("FOMO"),
            Self::Pumpfun => serializer.serialize_str("PUMPFUN"),
            Self::Kol => serializer.serialize_str("KOL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletLabelInfoSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "FOMO" => Ok(Self::Fomo),
            "PUMPFUN" => Ok(Self::Pumpfun),
            "KOL" => Ok(Self::Kol),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletLabelInfoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fomo => write!(f, "FOMO"),
            Self::Pumpfun => write!(f, "PUMPFUN"),
            Self::Kol => write!(f, "KOL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
