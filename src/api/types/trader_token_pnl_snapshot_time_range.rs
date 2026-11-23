pub use crate::prelude::*;

/// Token-PnL history period represented by this snapshot.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TraderTokenPnlSnapshotTimeRange {
    OneHour,
    OneDay,
    NinetyDay,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TraderTokenPnlSnapshotTimeRange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneHour => serializer.serialize_str("ONE_HOUR"),
            Self::OneDay => serializer.serialize_str("ONE_DAY"),
            Self::NinetyDay => serializer.serialize_str("NINETY_DAY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TraderTokenPnlSnapshotTimeRange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ONE_HOUR" => Ok(Self::OneHour),
            "ONE_DAY" => Ok(Self::OneDay),
            "NINETY_DAY" => Ok(Self::NinetyDay),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TraderTokenPnlSnapshotTimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneHour => write!(f, "ONE_HOUR"),
            Self::OneDay => write!(f, "ONE_DAY"),
            Self::NinetyDay => write!(f, "NINETY_DAY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
