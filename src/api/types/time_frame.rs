pub use crate::prelude::*;

/// Token-activity time window: 5M (5 minutes), 1H (1 hour), 6H (6 hours), or 24H (24 hours).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TimeFrame {
    FiveM,
    OneH,
    SixH,
    TwentyFourH,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TimeFrame {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::FiveM => serializer.serialize_str("5M"),
            Self::OneH => serializer.serialize_str("1H"),
            Self::SixH => serializer.serialize_str("6H"),
            Self::TwentyFourH => serializer.serialize_str("24H"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TimeFrame {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "5M" => Ok(Self::FiveM),
            "1H" => Ok(Self::OneH),
            "6H" => Ok(Self::SixH),
            "24H" => Ok(Self::TwentyFourH),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TimeFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FiveM => write!(f, "5M"),
            Self::OneH => write!(f, "1H"),
            Self::SixH => write!(f, "6H"),
            Self::TwentyFourH => write!(f, "24H"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
