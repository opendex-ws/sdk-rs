pub use crate::prelude::*;

/// Outcome for this input: `CREATED`, `ALREADY_EXISTS` when the user already tracks it, `DUPLICATE_INPUT` for a repeat of an earlier item, `INVALID` for a bad address or blank name, or `FAILED`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateWalletSourceBulkResultStatus {
    Created,
    AlreadyExists,
    DuplicateInput,
    Invalid,
    Failed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateWalletSourceBulkResultStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Created => serializer.serialize_str("CREATED"),
            Self::AlreadyExists => serializer.serialize_str("ALREADY_EXISTS"),
            Self::DuplicateInput => serializer.serialize_str("DUPLICATE_INPUT"),
            Self::Invalid => serializer.serialize_str("INVALID"),
            Self::Failed => serializer.serialize_str("FAILED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateWalletSourceBulkResultStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CREATED" => Ok(Self::Created),
            "ALREADY_EXISTS" => Ok(Self::AlreadyExists),
            "DUPLICATE_INPUT" => Ok(Self::DuplicateInput),
            "INVALID" => Ok(Self::Invalid),
            "FAILED" => Ok(Self::Failed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateWalletSourceBulkResultStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => write!(f, "CREATED"),
            Self::AlreadyExists => write!(f, "ALREADY_EXISTS"),
            Self::DuplicateInput => write!(f, "DUPLICATE_INPUT"),
            Self::Invalid => write!(f, "INVALID"),
            Self::Failed => write!(f, "FAILED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
