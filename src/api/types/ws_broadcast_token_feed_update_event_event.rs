pub use crate::prelude::*;

/// The fixed event name `TOKEN_FEED_UPDATE` for an updated item on a token-scoped watchlist feed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenFeedUpdateEventEvent {
    #[serde(rename = "TOKEN_FEED_UPDATE")]
    TokenFeedUpdate,
}
impl fmt::Display for WsBroadcastTokenFeedUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenFeedUpdate => "TOKEN_FEED_UPDATE",
        };
        write!(f, "{}", s)
    }
}
