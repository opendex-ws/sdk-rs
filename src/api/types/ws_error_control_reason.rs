pub use crate::prelude::*;

/// Optional machine-readable reason code for the failure. Use it to select recovery behavior; use `message` for the human-readable explanation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WsErrorControlReason {
    CursorExpired,
    CursorKeyMismatch,
    CursorInvalid,
    ParamsInvalid,
    TopicInvalid,
    SeedTimeout,
    NotFound,
    Unauthorized,
    Internal,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WsErrorControlReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CursorExpired => serializer.serialize_str("CURSOR_EXPIRED"),
            Self::CursorKeyMismatch => serializer.serialize_str("CURSOR_KEY_MISMATCH"),
            Self::CursorInvalid => serializer.serialize_str("CURSOR_INVALID"),
            Self::ParamsInvalid => serializer.serialize_str("PARAMS_INVALID"),
            Self::TopicInvalid => serializer.serialize_str("TOPIC_INVALID"),
            Self::SeedTimeout => serializer.serialize_str("SEED_TIMEOUT"),
            Self::NotFound => serializer.serialize_str("NOT_FOUND"),
            Self::Unauthorized => serializer.serialize_str("UNAUTHORIZED"),
            Self::Internal => serializer.serialize_str("INTERNAL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WsErrorControlReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CURSOR_EXPIRED" => Ok(Self::CursorExpired),
            "CURSOR_KEY_MISMATCH" => Ok(Self::CursorKeyMismatch),
            "CURSOR_INVALID" => Ok(Self::CursorInvalid),
            "PARAMS_INVALID" => Ok(Self::ParamsInvalid),
            "TOPIC_INVALID" => Ok(Self::TopicInvalid),
            "SEED_TIMEOUT" => Ok(Self::SeedTimeout),
            "NOT_FOUND" => Ok(Self::NotFound),
            "UNAUTHORIZED" => Ok(Self::Unauthorized),
            "INTERNAL" => Ok(Self::Internal),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WsErrorControlReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CursorExpired => write!(f, "CURSOR_EXPIRED"),
            Self::CursorKeyMismatch => write!(f, "CURSOR_KEY_MISMATCH"),
            Self::CursorInvalid => write!(f, "CURSOR_INVALID"),
            Self::ParamsInvalid => write!(f, "PARAMS_INVALID"),
            Self::TopicInvalid => write!(f, "TOPIC_INVALID"),
            Self::SeedTimeout => write!(f, "SEED_TIMEOUT"),
            Self::NotFound => write!(f, "NOT_FOUND"),
            Self::Unauthorized => write!(f, "UNAUTHORIZED"),
            Self::Internal => write!(f, "INTERNAL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
