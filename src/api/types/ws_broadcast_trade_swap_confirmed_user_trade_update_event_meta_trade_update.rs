pub use crate::prelude::*;

/// Lifecycle update type. Always `SWAP_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SWAP_CONFIRMED")]
    SwapConfirmed,
}
impl fmt::Display for WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapConfirmed => "SWAP_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
