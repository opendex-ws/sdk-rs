pub use crate::prelude::*;

/// Window the `stats` cover. `pnlSparkline` always covers the last 90 days regardless.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TraderOverviewTimeRange {
    OneDay,
    SevenDay,
    ThirtyDay,
    NinetyDay,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TraderOverviewTimeRange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneDay => serializer.serialize_str("ONE_DAY"),
            Self::SevenDay => serializer.serialize_str("SEVEN_DAY"),
            Self::ThirtyDay => serializer.serialize_str("THIRTY_DAY"),
            Self::NinetyDay => serializer.serialize_str("NINETY_DAY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TraderOverviewTimeRange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ONE_DAY" => Ok(Self::OneDay),
            "SEVEN_DAY" => Ok(Self::SevenDay),
            "THIRTY_DAY" => Ok(Self::ThirtyDay),
            "NINETY_DAY" => Ok(Self::NinetyDay),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TraderOverviewTimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneDay => write!(f, "ONE_DAY"),
            Self::SevenDay => write!(f, "SEVEN_DAY"),
            Self::ThirtyDay => write!(f, "THIRTY_DAY"),
            Self::NinetyDay => write!(f, "NINETY_DAY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
