pub use crate::prelude::*;

/// Lifecycle update type. Always `SWAP_FINALIZED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapFinalizedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SWAP_FINALIZED")]
    SwapFinalized,
}
impl fmt::Display for WsBroadcastTradeSwapFinalizedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapFinalized => "SWAP_FINALIZED",
        };
        write!(f, "{}", s)
    }
}
