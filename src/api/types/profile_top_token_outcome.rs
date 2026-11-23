pub use crate::prelude::*;

/// Sign of a token position's realized PnL.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfileTopTokenOutcome {
    Win,
    Loss,
    Open,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProfileTopTokenOutcome {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Win => serializer.serialize_str("WIN"),
            Self::Loss => serializer.serialize_str("LOSS"),
            Self::Open => serializer.serialize_str("OPEN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProfileTopTokenOutcome {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "WIN" => Ok(Self::Win),
            "LOSS" => Ok(Self::Loss),
            "OPEN" => Ok(Self::Open),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProfileTopTokenOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Win => write!(f, "WIN"),
            Self::Loss => write!(f, "LOSS"),
            Self::Open => write!(f, "OPEN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
