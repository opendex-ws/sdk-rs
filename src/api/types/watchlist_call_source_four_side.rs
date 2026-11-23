pub use crate::prelude::*;

/// Direction of the wallet trade that generated the call: `BUY` means the wallet bought the token, and `SELL` means it sold the token.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WatchlistCallSourceFourSide {
    Buy,
    Sell,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WatchlistCallSourceFourSide {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Buy => serializer.serialize_str("BUY"),
            Self::Sell => serializer.serialize_str("SELL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WatchlistCallSourceFourSide {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "BUY" => Ok(Self::Buy),
            "SELL" => Ok(Self::Sell),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WatchlistCallSourceFourSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Buy => write!(f, "BUY"),
            Self::Sell => write!(f, "SELL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
