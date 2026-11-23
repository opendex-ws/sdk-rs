pub use crate::prelude::*;

/// Classifies a bot log entry as CONFIG (configuration activity), SOURCE_EVENT (source-triggered event), EXECUTION (trade execution outcome), or SYSTEM (automatic-buy failure).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BotLogCategory {
    Config,
    SourceEvent,
    Execution,
    System,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BotLogCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Config => serializer.serialize_str("CONFIG"),
            Self::SourceEvent => serializer.serialize_str("SOURCE_EVENT"),
            Self::Execution => serializer.serialize_str("EXECUTION"),
            Self::System => serializer.serialize_str("SYSTEM"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BotLogCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CONFIG" => Ok(Self::Config),
            "SOURCE_EVENT" => Ok(Self::SourceEvent),
            "EXECUTION" => Ok(Self::Execution),
            "SYSTEM" => Ok(Self::System),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BotLogCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config => write!(f, "CONFIG"),
            Self::SourceEvent => write!(f, "SOURCE_EVENT"),
            Self::Execution => write!(f, "EXECUTION"),
            Self::System => write!(f, "SYSTEM"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
