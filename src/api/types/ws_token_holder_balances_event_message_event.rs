pub use crate::prelude::*;

/// Event type. Always `TOKEN_HOLDER_BALANCES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenHolderBalancesEventMessageEvent {
    #[serde(rename = "TOKEN_HOLDER_BALANCES")]
    TokenHolderBalances,
}
impl fmt::Display for WsTokenHolderBalancesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolderBalances => "TOKEN_HOLDER_BALANCES",
        };
        write!(f, "{}", s)
    }
}
