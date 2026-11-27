pub use crate::prelude::*;

/// The currency the user funds a trade with.
/// 
/// Defaults to `Native` so every existing client keeps paying with the chain
/// peg. `Fiat` is only supported on chains with a known USD stablecoin.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PendingBuyCoreBuyWith {
    Native,
    Fiat,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PendingBuyCoreBuyWith {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Native => serializer.serialize_str("NATIVE"),
            Self::Fiat => serializer.serialize_str("FIAT"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PendingBuyCoreBuyWith {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NATIVE" => Ok(Self::Native),
            "FIAT" => Ok(Self::Fiat),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PendingBuyCoreBuyWith {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native => write!(f, "NATIVE"),
            Self::Fiat => write!(f, "FIAT"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
