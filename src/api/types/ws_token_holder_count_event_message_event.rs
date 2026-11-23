pub use crate::prelude::*;

/// Event type. Always `TOKEN_HOLDER_COUNT`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenHolderCountEventMessageEvent {
    #[serde(rename = "TOKEN_HOLDER_COUNT")]
    TokenHolderCount,
}
impl fmt::Display for WsTokenHolderCountEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolderCount => "TOKEN_HOLDER_COUNT",
        };
        write!(f, "{}", s)
    }
}
