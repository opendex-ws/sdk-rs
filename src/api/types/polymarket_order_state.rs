pub use crate::prelude::*;

/// Submission result. `RECONCILIATION_REQUIRED` means the CLOB reply was lost;
/// the server checks the order without posting it again. Read
/// `GET /order-requests/{requestId}` for the result.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PolymarketOrderState {
    Submitted,
    Rejected,
    ReconciliationRequired,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PolymarketOrderState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Submitted => serializer.serialize_str("SUBMITTED"),
            Self::Rejected => serializer.serialize_str("REJECTED"),
            Self::ReconciliationRequired => serializer.serialize_str("RECONCILIATION_REQUIRED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PolymarketOrderState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "SUBMITTED" => Ok(Self::Submitted),
            "REJECTED" => Ok(Self::Rejected),
            "RECONCILIATION_REQUIRED" => Ok(Self::ReconciliationRequired),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PolymarketOrderState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Submitted => write!(f, "SUBMITTED"),
            Self::Rejected => write!(f, "REJECTED"),
            Self::ReconciliationRequired => write!(f, "RECONCILIATION_REQUIRED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
