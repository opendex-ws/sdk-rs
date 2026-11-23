pub use crate::prelude::*;

/// Identifies this as an error event; always `error` for a failed Telegram QR login.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QrLoginErrorEventEventType {
    #[serde(rename = "error")]
    Error,
}
impl fmt::Display for QrLoginErrorEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "error",
        };
        write!(f, "{}", s)
    }
}
