pub use crate::prelude::*;

/// Public collection that contains this asset.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScannerCollectionAssetCategory {
    Crypto,
    Currencies,
    Treasuries,
    Etfs,
    Metals,
    Stocks,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ScannerCollectionAssetCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Crypto => serializer.serialize_str("crypto"),
            Self::Currencies => serializer.serialize_str("currencies"),
            Self::Treasuries => serializer.serialize_str("treasuries"),
            Self::Etfs => serializer.serialize_str("etfs"),
            Self::Metals => serializer.serialize_str("metals"),
            Self::Stocks => serializer.serialize_str("stocks"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ScannerCollectionAssetCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "crypto" => Ok(Self::Crypto),
            "currencies" => Ok(Self::Currencies),
            "treasuries" => Ok(Self::Treasuries),
            "etfs" => Ok(Self::Etfs),
            "metals" => Ok(Self::Metals),
            "stocks" => Ok(Self::Stocks),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ScannerCollectionAssetCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Crypto => write!(f, "crypto"),
            Self::Currencies => write!(f, "currencies"),
            Self::Treasuries => write!(f, "treasuries"),
            Self::Etfs => write!(f, "etfs"),
            Self::Metals => write!(f, "metals"),
            Self::Stocks => write!(f, "stocks"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
