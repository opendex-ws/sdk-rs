pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BrowseRequestView {
    Public,
    Active,
    Saved,
    Owned,
    PublishedOwned,
    PrivateOwned,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BrowseRequestView {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Public => serializer.serialize_str("PUBLIC"),
            Self::Active => serializer.serialize_str("ACTIVE"),
            Self::Saved => serializer.serialize_str("SAVED"),
            Self::Owned => serializer.serialize_str("OWNED"),
            Self::PublishedOwned => serializer.serialize_str("PUBLISHED_OWNED"),
            Self::PrivateOwned => serializer.serialize_str("PRIVATE_OWNED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BrowseRequestView {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "PUBLIC" => Ok(Self::Public),
            "ACTIVE" => Ok(Self::Active),
            "SAVED" => Ok(Self::Saved),
            "OWNED" => Ok(Self::Owned),
            "PUBLISHED_OWNED" => Ok(Self::PublishedOwned),
            "PRIVATE_OWNED" => Ok(Self::PrivateOwned),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BrowseRequestView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Public => write!(f, "PUBLIC"),
            Self::Active => write!(f, "ACTIVE"),
            Self::Saved => write!(f, "SAVED"),
            Self::Owned => write!(f, "OWNED"),
            Self::PublishedOwned => write!(f, "PUBLISHED_OWNED"),
            Self::PrivateOwned => write!(f, "PRIVATE_OWNED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
