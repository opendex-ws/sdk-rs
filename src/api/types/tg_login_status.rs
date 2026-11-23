pub use crate::prelude::*;

/// Result of a Telegram login attempt. `CODE_SENT` means a verification code was sent, and `LOGIN_SUCCESS` means Telegram authentication succeeded.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TgLoginStatus {
    CodeSent,
    LoginSuccess,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TgLoginStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CodeSent => serializer.serialize_str("CODE_SENT"),
            Self::LoginSuccess => serializer.serialize_str("LOGIN_SUCCESS"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TgLoginStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "CODE_SENT" => Ok(Self::CodeSent),
            "LOGIN_SUCCESS" => Ok(Self::LoginSuccess),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TgLoginStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CodeSent => write!(f, "CODE_SENT"),
            Self::LoginSuccess => write!(f, "LOGIN_SUCCESS"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
