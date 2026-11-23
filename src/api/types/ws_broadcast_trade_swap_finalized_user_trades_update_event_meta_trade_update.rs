pub use crate::prelude::*;

/// Always `SWAP_FINALIZED`, indicating that the broadcast reports completion of a trade swap.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "SWAP_FINALIZED")]
    SwapFinalized,
}
impl fmt::Display for WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapFinalized => "SWAP_FINALIZED",
        };
        write!(f, "{}", s)
    }
}
