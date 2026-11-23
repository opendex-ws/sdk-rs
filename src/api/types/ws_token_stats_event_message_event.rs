pub use crate::prelude::*;

/// Event type. Always `TOKEN_STATS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenStatsEventMessageEvent {
    #[serde(rename = "TOKEN_STATS")]
    TokenStats,
}
impl fmt::Display for WsTokenStatsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenStats => "TOKEN_STATS",
        };
        write!(f, "{}", s)
    }
}
