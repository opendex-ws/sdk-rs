pub use crate::prelude::*;

/// Selects the Telegram QR login operation; set to `start` to begin a login session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTgQrLoginStartCommandAction {
    #[serde(rename = "start")]
    Start,
}
impl fmt::Display for WsTgQrLoginStartCommandAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Start => "start",
        };
        write!(f, "{}", s)
    }
}
