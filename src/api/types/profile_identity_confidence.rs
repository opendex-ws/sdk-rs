pub use crate::prelude::*;

/// How sure the API is that the analytics belong to the handle.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfileIdentityConfidence {
    SwapVerified,
    PlatformWallet,
    LabelOnly,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProfileIdentityConfidence {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SwapVerified => serializer.serialize_str("SWAP_VERIFIED"),
            Self::PlatformWallet => serializer.serialize_str("PLATFORM_WALLET"),
            Self::LabelOnly => serializer.serialize_str("LABEL_ONLY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProfileIdentityConfidence {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "SWAP_VERIFIED" => Ok(Self::SwapVerified),
            "PLATFORM_WALLET" => Ok(Self::PlatformWallet),
            "LABEL_ONLY" => Ok(Self::LabelOnly),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProfileIdentityConfidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SwapVerified => write!(f, "SWAP_VERIFIED"),
            Self::PlatformWallet => write!(f, "PLATFORM_WALLET"),
            Self::LabelOnly => write!(f, "LABEL_ONLY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
