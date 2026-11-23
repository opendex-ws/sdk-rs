pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BotsLogsLivecursorParamsCategory {
    Config,
    SourceEvent,
    Execution,
    System,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BotsLogsLivecursorParamsCategory {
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

impl<'de> Deserialize<'de> for BotsLogsLivecursorParamsCategory {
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

impl fmt::Display for BotsLogsLivecursorParamsCategory {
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
