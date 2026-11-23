pub use crate::prelude::*;

/// Event type. Always `TOKEN_DEV_TOKENS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenDevTokensEventMessageEvent {
    #[serde(rename = "TOKEN_DEV_TOKENS")]
    TokenDevTokens,
}
impl fmt::Display for WsTokenDevTokensEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenDevTokens => "TOKEN_DEV_TOKENS",
        };
        write!(f, "{}", s)
    }
}
