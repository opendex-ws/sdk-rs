pub use crate::prelude::*;

/// Event discriminator for this WebSocket broadcast. Always `WATCHLIST_SOURCES`; use it to identify the frame before interpreting its data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistSourcesEventEvent {
    #[serde(rename = "WATCHLIST_SOURCES")]
    WatchlistSources,
}
impl fmt::Display for WsBroadcastWatchlistSourcesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSources => "WATCHLIST_SOURCES",
        };
        write!(f, "{}", s)
    }
}
