pub use crate::prelude::*;

/// Indicates that the Telegram QR-login session requires the account’s cloud password. Always `password_required`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QrLoginPasswordRequiredEventEventType {
    #[serde(rename = "password_required")]
    PasswordRequired,
}
impl fmt::Display for QrLoginPasswordRequiredEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PasswordRequired => "password_required",
        };
        write!(f, "{}", s)
    }
}
