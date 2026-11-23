pub use crate::prelude::*;

/// Event type. Always `TOKEN_FEED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenFeedEventMessageEvent {
    #[serde(rename = "TOKEN_FEED")]
    TokenFeed,
}
impl fmt::Display for WsTokenFeedEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenFeed => "TOKEN_FEED",
        };
        write!(f, "{}", s)
    }
}
