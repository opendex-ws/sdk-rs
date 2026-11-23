pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistUpdateEventMessageEvent {
    #[serde(rename = "WATCHLIST_UPDATE")]
    WatchlistUpdate,
}
impl fmt::Display for WsWatchlistUpdateEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistUpdate => "WATCHLIST_UPDATE",
        };
        write!(f, "{}", s)
    }
}
