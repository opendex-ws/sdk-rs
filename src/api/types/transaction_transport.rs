pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TransactionTransport {
    Mempool,
    Builder,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TransactionTransport {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Mempool => serializer.serialize_str("MEMPOOL"),
            Self::Builder => serializer.serialize_str("BUILDER"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TransactionTransport {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "MEMPOOL" => Ok(Self::Mempool),
            "BUILDER" => Ok(Self::Builder),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TransactionTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mempool => write!(f, "MEMPOOL"),
            Self::Builder => write!(f, "BUILDER"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
