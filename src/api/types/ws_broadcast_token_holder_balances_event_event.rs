pub use crate::prelude::*;

/// Identifies a holder-balance broadcast frame. Always `TOKEN_HOLDER_BALANCES`; use it to dispatch the frame and interpret `data` as a holder-balance update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenHolderBalancesEventEvent {
    #[serde(rename = "TOKEN_HOLDER_BALANCES")]
    TokenHolderBalances,
}
impl fmt::Display for WsBroadcastTokenHolderBalancesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolderBalances => "TOKEN_HOLDER_BALANCES",
        };
        write!(f, "{}", s)
    }
}
