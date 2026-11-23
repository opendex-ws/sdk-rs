pub use crate::prelude::*;

/// Constant event name `WATCHLIST_CALL` for this watchlist WebSocket broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistCallEventEvent {
    #[serde(rename = "WATCHLIST_CALL")]
    WatchlistCall,
}
impl fmt::Display for WsBroadcastWatchlistCallEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCall => "WATCHLIST_CALL",
        };
        write!(f, "{}", s)
    }
}
