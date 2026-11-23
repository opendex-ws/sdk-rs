pub use crate::prelude::*;

/// Whether a transfer party is a platform-managed wallet or an external address.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TransferEntityType {
    Slot,
    External,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TransferEntityType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Slot => serializer.serialize_str("slot"),
            Self::External => serializer.serialize_str("external"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TransferEntityType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "slot" => Ok(Self::Slot),
            "external" => Ok(Self::External),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TransferEntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Slot => write!(f, "slot"),
            Self::External => write!(f, "external"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
