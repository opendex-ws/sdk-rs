pub use crate::prelude::*;

/// Identifies an invalid Telegram cloud password during QR login. Always `invalid_password`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QrLoginInvalidPasswordEventEventType {
    #[serde(rename = "invalid_password")]
    InvalidPassword,
}
impl fmt::Display for QrLoginInvalidPasswordEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::InvalidPassword => "invalid_password",
        };
        write!(f, "{}", s)
    }
}
