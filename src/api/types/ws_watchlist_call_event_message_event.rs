pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_CALL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistCallEventMessageEvent {
    #[serde(rename = "WATCHLIST_CALL")]
    WatchlistCall,
}
impl fmt::Display for WsWatchlistCallEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCall => "WATCHLIST_CALL",
        };
        write!(f, "{}", s)
    }
}
