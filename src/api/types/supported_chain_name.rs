pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SupportedChainName {
    Eth,
    Sepolia,
    Sol,
    Base,
    Bsc,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SupportedChainName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Eth => serializer.serialize_str("ETH"),
            Self::Sepolia => serializer.serialize_str("SEPOLIA"),
            Self::Sol => serializer.serialize_str("SOL"),
            Self::Base => serializer.serialize_str("BASE"),
            Self::Bsc => serializer.serialize_str("BSC"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SupportedChainName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ETH" => Ok(Self::Eth),
            "SEPOLIA" => Ok(Self::Sepolia),
            "SOL" => Ok(Self::Sol),
            "BASE" => Ok(Self::Base),
            "BSC" => Ok(Self::Bsc),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SupportedChainName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Eth => write!(f, "ETH"),
            Self::Sepolia => write!(f, "SEPOLIA"),
            Self::Sol => write!(f, "SOL"),
            Self::Base => write!(f, "BASE"),
            Self::Bsc => write!(f, "BSC"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
