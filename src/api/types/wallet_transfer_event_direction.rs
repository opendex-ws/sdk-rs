pub use crate::prelude::*;

/// Whether the wallet received the funds, sent them, or sent them to
/// itself.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletTransferEventDirection {
    Incoming,
    Outgoing,
    SelfTransfer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletTransferEventDirection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Incoming => serializer.serialize_str("incoming"),
            Self::Outgoing => serializer.serialize_str("outgoing"),
            Self::SelfTransfer => serializer.serialize_str("selfTransfer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletTransferEventDirection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "incoming" => Ok(Self::Incoming),
            "outgoing" => Ok(Self::Outgoing),
            "selfTransfer" => Ok(Self::SelfTransfer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletTransferEventDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incoming => write!(f, "incoming"),
            Self::Outgoing => write!(f, "outgoing"),
            Self::SelfTransfer => write!(f, "selfTransfer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
