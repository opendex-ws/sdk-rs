pub use crate::prelude::*;

/// User List Trigger Type
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserListTriggerType {
    TokenCall,
    PairUpdate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserListTriggerType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TokenCall => serializer.serialize_str("TOKEN_CALL"),
            Self::PairUpdate => serializer.serialize_str("PAIR_UPDATE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserListTriggerType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "TOKEN_CALL" => Ok(Self::TokenCall),
            "PAIR_UPDATE" => Ok(Self::PairUpdate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserListTriggerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TokenCall => write!(f, "TOKEN_CALL"),
            Self::PairUpdate => write!(f, "PAIR_UPDATE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
