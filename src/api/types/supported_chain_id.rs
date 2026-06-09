pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SupportedChainId {
    Ethereum,
    EthereumSepolia,
    Solana,
    Base,
    Bnb,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SupportedChainId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ethereum => serializer.serialize_str("1"),
            Self::EthereumSepolia => serializer.serialize_str("11155111"),
            Self::Solana => serializer.serialize_str("900"),
            Self::Base => serializer.serialize_str("8453"),
            Self::Bnb => serializer.serialize_str("56"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SupportedChainId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1" => Ok(Self::Ethereum),
            "11155111" => Ok(Self::EthereumSepolia),
            "900" => Ok(Self::Solana),
            "8453" => Ok(Self::Base),
            "56" => Ok(Self::Bnb),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SupportedChainId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ethereum => write!(f, "1"),
            Self::EthereumSepolia => write!(f, "11155111"),
            Self::Solana => write!(f, "900"),
            Self::Base => write!(f, "8453"),
            Self::Bnb => write!(f, "56"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
