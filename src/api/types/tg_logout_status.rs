pub use crate::prelude::*;

/// Result of a Telegram logout attempt. `LOGOUT_SUCCESS` means the session was ended; `NOT_LOGGED_IN` means no session was active.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TgLogoutStatus {
    LogoutSuccess,
    NotLoggedIn,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TgLogoutStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::LogoutSuccess => serializer.serialize_str("LOGOUT_SUCCESS"),
            Self::NotLoggedIn => serializer.serialize_str("NOT_LOGGED_IN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TgLogoutStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "LOGOUT_SUCCESS" => Ok(Self::LogoutSuccess),
            "NOT_LOGGED_IN" => Ok(Self::NotLoggedIn),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TgLogoutStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LogoutSuccess => write!(f, "LOGOUT_SUCCESS"),
            Self::NotLoggedIn => write!(f, "NOT_LOGGED_IN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
