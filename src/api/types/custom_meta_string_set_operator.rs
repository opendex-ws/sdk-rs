pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CustomMetaStringSetOperator {
    In,
    ContainsAny,
    ContainsAll,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CustomMetaStringSetOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::In => serializer.serialize_str("in"),
            Self::ContainsAny => serializer.serialize_str("containsAny"),
            Self::ContainsAll => serializer.serialize_str("containsAll"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CustomMetaStringSetOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "in" => Ok(Self::In),
            "containsAny" => Ok(Self::ContainsAny),
            "containsAll" => Ok(Self::ContainsAll),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CustomMetaStringSetOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::In => write!(f, "in"),
            Self::ContainsAny => write!(f, "containsAny"),
            Self::ContainsAll => write!(f, "containsAll"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
