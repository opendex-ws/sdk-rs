pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LeaderboardTimeframe {
    One,
    Three,
    Seven,
    Thirty,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LeaderboardTimeframe {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::One => serializer.serialize_str("1"),
            Self::Three => serializer.serialize_str("3"),
            Self::Seven => serializer.serialize_str("7"),
            Self::Thirty => serializer.serialize_str("30"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LeaderboardTimeframe {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1" => Ok(Self::One),
            "3" => Ok(Self::Three),
            "7" => Ok(Self::Seven),
            "30" => Ok(Self::Thirty),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LeaderboardTimeframe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One => write!(f, "1"),
            Self::Three => write!(f, "3"),
            Self::Seven => write!(f, "7"),
            Self::Thirty => write!(f, "30"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
