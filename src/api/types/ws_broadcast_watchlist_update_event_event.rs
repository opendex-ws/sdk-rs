pub use crate::prelude::*;

/// Fixed event name `WATCHLIST_UPDATE`, identifying this frame as a watchlist item update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistUpdateEventEvent {
    #[serde(rename = "WATCHLIST_UPDATE")]
    WatchlistUpdate,
}
impl fmt::Display for WsBroadcastWatchlistUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistUpdate => "WATCHLIST_UPDATE",
        };
        write!(f, "{}", s)
    }
}
