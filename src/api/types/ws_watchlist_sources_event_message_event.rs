pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_SOURCES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistSourcesEventMessageEvent {
    #[serde(rename = "WATCHLIST_SOURCES")]
    WatchlistSources,
}
impl fmt::Display for WsWatchlistSourcesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSources => "WATCHLIST_SOURCES",
        };
        write!(f, "{}", s)
    }
}
