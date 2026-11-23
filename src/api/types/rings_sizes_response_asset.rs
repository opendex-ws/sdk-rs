pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RingsSizesResponseAsset {
    Sol,
    Usdc,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RingsSizesResponseAsset {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sol => serializer.serialize_str("sol"),
            Self::Usdc => serializer.serialize_str("usdc"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RingsSizesResponseAsset {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sol" => Ok(Self::Sol),
            "usdc" => Ok(Self::Usdc),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RingsSizesResponseAsset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sol => write!(f, "sol"),
            Self::Usdc => write!(f, "usdc"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
