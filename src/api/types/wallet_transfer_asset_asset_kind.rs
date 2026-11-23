pub use crate::prelude::*;

/// Whether the asset is native SOL or a token.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletTransferAssetAssetKind {
    Sol,
    Token,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletTransferAssetAssetKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sol => serializer.serialize_str("sol"),
            Self::Token => serializer.serialize_str("token"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletTransferAssetAssetKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sol" => Ok(Self::Sol),
            "token" => Ok(Self::Token),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletTransferAssetAssetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sol => write!(f, "sol"),
            Self::Token => write!(f, "token"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
