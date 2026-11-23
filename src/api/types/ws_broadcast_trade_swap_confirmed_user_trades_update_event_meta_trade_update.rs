pub use crate::prelude::*;

/// Identifies the trading lifecycle represented by this frame. Its value is `SWAP_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "SWAP_CONFIRMED")]
    SwapConfirmed,
}
impl fmt::Display for WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapConfirmed => "SWAP_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
