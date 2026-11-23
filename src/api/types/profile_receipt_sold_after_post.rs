pub use crate::prelude::*;

/// When the author first sold after posting. `NEVER` when still holding or
/// never bought.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfileReceiptSoldAfterPost {
    BeforePost,
    Under1H,
    Under24H,
    Under7D,
    Later,
    Never,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProfileReceiptSoldAfterPost {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BeforePost => serializer.serialize_str("BEFORE_POST"),
            Self::Under1H => serializer.serialize_str("UNDER_1H"),
            Self::Under24H => serializer.serialize_str("UNDER_24H"),
            Self::Under7D => serializer.serialize_str("UNDER_7D"),
            Self::Later => serializer.serialize_str("LATER"),
            Self::Never => serializer.serialize_str("NEVER"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProfileReceiptSoldAfterPost {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "BEFORE_POST" => Ok(Self::BeforePost),
            "UNDER_1H" => Ok(Self::Under1H),
            "UNDER_24H" => Ok(Self::Under24H),
            "UNDER_7D" => Ok(Self::Under7D),
            "LATER" => Ok(Self::Later),
            "NEVER" => Ok(Self::Never),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProfileReceiptSoldAfterPost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeforePost => write!(f, "BEFORE_POST"),
            Self::Under1H => write!(f, "UNDER_1H"),
            Self::Under24H => write!(f, "UNDER_24H"),
            Self::Under7D => write!(f, "UNDER_7D"),
            Self::Later => write!(f, "LATER"),
            Self::Never => write!(f, "NEVER"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
