pub use crate::prelude::*;

/// Event type. Always `TOKEN_FEED_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenFeedUpdateEventMessageEvent {
    #[serde(rename = "TOKEN_FEED_UPDATE")]
    TokenFeedUpdate,
}
impl fmt::Display for WsTokenFeedUpdateEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenFeedUpdate => "TOKEN_FEED_UPDATE",
        };
        write!(f, "{}", s)
    }
}
