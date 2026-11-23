pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CustomMetaCountOperator {
    CountEq,
    CountGte,
    CountLte,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CustomMetaCountOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CountEq => serializer.serialize_str("countEq"),
            Self::CountGte => serializer.serialize_str("countGte"),
            Self::CountLte => serializer.serialize_str("countLte"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CustomMetaCountOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "countEq" => Ok(Self::CountEq),
            "countGte" => Ok(Self::CountGte),
            "countLte" => Ok(Self::CountLte),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CustomMetaCountOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CountEq => write!(f, "countEq"),
            Self::CountGte => write!(f, "countGte"),
            Self::CountLte => write!(f, "countLte"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
