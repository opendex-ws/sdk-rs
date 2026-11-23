pub use crate::prelude::*;

/// Event type. Always `TOKEN_FEED_CALL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenFeedCallEventEvent {
    #[serde(rename = "TOKEN_FEED_CALL")]
    TokenFeedCall,
}
impl fmt::Display for WsBroadcastTokenFeedCallEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenFeedCall => "TOKEN_FEED_CALL",
        };
        write!(f, "{}", s)
    }
}
