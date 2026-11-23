pub use crate::prelude::*;

/// Identifies the frame as a developer-token full-state update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenDevTokensEventEvent {
    #[serde(rename = "TOKEN_DEV_TOKENS")]
    TokenDevTokens,
}
impl fmt::Display for WsBroadcastTokenDevTokensEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenDevTokens => "TOKEN_DEV_TOKENS",
        };
        write!(f, "{}", s)
    }
}
