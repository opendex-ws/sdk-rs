pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CustomMetaNumberOperator {
    Eq,
    Gte,
    Lte,
    ItemEq,
    ItemGte,
    ItemLte,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CustomMetaNumberOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Eq => serializer.serialize_str("eq"),
            Self::Gte => serializer.serialize_str("gte"),
            Self::Lte => serializer.serialize_str("lte"),
            Self::ItemEq => serializer.serialize_str("itemEq"),
            Self::ItemGte => serializer.serialize_str("itemGte"),
            Self::ItemLte => serializer.serialize_str("itemLte"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CustomMetaNumberOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "eq" => Ok(Self::Eq),
            "gte" => Ok(Self::Gte),
            "lte" => Ok(Self::Lte),
            "itemEq" => Ok(Self::ItemEq),
            "itemGte" => Ok(Self::ItemGte),
            "itemLte" => Ok(Self::ItemLte),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CustomMetaNumberOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Eq => write!(f, "eq"),
            Self::Gte => write!(f, "gte"),
            Self::Lte => write!(f, "lte"),
            Self::ItemEq => write!(f, "itemEq"),
            Self::ItemGte => write!(f, "itemGte"),
            Self::ItemLte => write!(f, "itemLte"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
