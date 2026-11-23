pub use crate::prelude::*;

/// Identifies this frame as a token-feed state broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenFeedEventEvent {
    #[serde(rename = "TOKEN_FEED")]
    TokenFeed,
}
impl fmt::Display for WsBroadcastTokenFeedEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenFeed => "TOKEN_FEED",
        };
        write!(f, "{}", s)
    }
}
