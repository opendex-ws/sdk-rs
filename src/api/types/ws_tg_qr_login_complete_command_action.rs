pub use crate::prelude::*;

/// Specifies the Telegram QR-login operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTgQrLoginCompleteCommandAction {
    #[serde(rename = "complete")]
    Complete,
}
impl fmt::Display for WsTgQrLoginCompleteCommandAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Complete => "complete",
        };
        write!(f, "{}", s)
    }
}
