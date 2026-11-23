pub use crate::prelude::*;

/// Identifies this as a Telegram source; always `TG` in this variant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistListTriggerSourceTwoType {
    #[serde(rename = "TG")]
    Tg,
}
impl fmt::Display for WatchlistListTriggerSourceTwoType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Tg => "TG",
        };
        write!(f, "{}", s)
    }
}
