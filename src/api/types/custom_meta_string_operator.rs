pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CustomMetaStringOperator {
    Eq,
    Contains,
    ItemContains,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CustomMetaStringOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Eq => serializer.serialize_str("eq"),
            Self::Contains => serializer.serialize_str("contains"),
            Self::ItemContains => serializer.serialize_str("itemContains"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CustomMetaStringOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "eq" => Ok(Self::Eq),
            "contains" => Ok(Self::Contains),
            "itemContains" => Ok(Self::ItemContains),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CustomMetaStringOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Eq => write!(f, "eq"),
            Self::Contains => write!(f, "contains"),
            Self::ItemContains => write!(f, "itemContains"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
