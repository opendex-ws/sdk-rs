pub use crate::prelude::*;

/// Identifies this item as a `TG` (Telegram) source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemTwoType {
    #[serde(rename = "TG")]
    Tg,
}
impl fmt::Display for WatchlistSourceItemTwoType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Tg => "TG",
        };
        write!(f, "{}", s)
    }
}
