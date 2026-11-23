pub use crate::prelude::*;

/// How recently the wallet last swapped.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TraderProfileResponseLastSwapBucket {
    Under1H,
    Under24H,
    Under7D,
    Older,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TraderProfileResponseLastSwapBucket {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Under1H => serializer.serialize_str("UNDER_1H"),
            Self::Under24H => serializer.serialize_str("UNDER_24H"),
            Self::Under7D => serializer.serialize_str("UNDER_7D"),
            Self::Older => serializer.serialize_str("OLDER"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TraderProfileResponseLastSwapBucket {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNDER_1H" => Ok(Self::Under1H),
            "UNDER_24H" => Ok(Self::Under24H),
            "UNDER_7D" => Ok(Self::Under7D),
            "OLDER" => Ok(Self::Older),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TraderProfileResponseLastSwapBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Under1H => write!(f, "UNDER_1H"),
            Self::Under24H => write!(f, "UNDER_24H"),
            Self::Under7D => write!(f, "UNDER_7D"),
            Self::Older => write!(f, "OLDER"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
