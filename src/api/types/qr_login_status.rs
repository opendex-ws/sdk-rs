pub use crate::prelude::*;

/// Current state of a Telegram QR-login session. `new_qr` means a new QR code is available; `success` means login completed; `password_required` means a Telegram cloud password is required; `invalid_password` means the submitted password was rejected; and `error` means the login could not proceed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QrLoginStatus {
    NewQr,
    Success,
    PasswordRequired,
    InvalidPassword,
    Error,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QrLoginStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NewQr => serializer.serialize_str("new_qr"),
            Self::Success => serializer.serialize_str("success"),
            Self::PasswordRequired => serializer.serialize_str("password_required"),
            Self::InvalidPassword => serializer.serialize_str("invalid_password"),
            Self::Error => serializer.serialize_str("error"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QrLoginStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "new_qr" => Ok(Self::NewQr),
            "success" => Ok(Self::Success),
            "password_required" => Ok(Self::PasswordRequired),
            "invalid_password" => Ok(Self::InvalidPassword),
            "error" => Ok(Self::Error),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QrLoginStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewQr => write!(f, "new_qr"),
            Self::Success => write!(f, "success"),
            Self::PasswordRequired => write!(f, "password_required"),
            Self::InvalidPassword => write!(f, "invalid_password"),
            Self::Error => write!(f, "error"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
