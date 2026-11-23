pub use crate::prelude::*;

/// Identifies this object as a Telegram source; always `TG`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceIdentityTwoType {
    #[serde(rename = "TG")]
    Tg,
}
impl fmt::Display for WatchlistSourceIdentityTwoType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Tg => "TG",
        };
        write!(f, "{}", s)
    }
}
