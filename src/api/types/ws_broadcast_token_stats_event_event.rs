pub use crate::prelude::*;

/// Identifies this broadcast as a token statistics snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenStatsEventEvent {
    #[serde(rename = "TOKEN_STATS")]
    TokenStats,
}
impl fmt::Display for WsBroadcastTokenStatsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenStats => "TOKEN_STATS",
        };
        write!(f, "{}", s)
    }
}
