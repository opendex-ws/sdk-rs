pub use crate::prelude::*;

/// Must be `subscribe` to request a subscription to the specified Telegram watchlist-filter topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistTgFilterCommandType {
    #[serde(rename = "subscribe")]
    Subscribe,
}
impl fmt::Display for WsSubscribeWatchlistTgFilterCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribe => "subscribe",
        };
        write!(f, "{}", s)
    }
}
