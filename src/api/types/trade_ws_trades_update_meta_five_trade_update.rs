pub use crate::prelude::*;

/// Identifies an update emitted when a swap is finalized. Its value is always `SWAP_FINALIZED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaFiveTradeUpdate {
    #[serde(rename = "SWAP_FINALIZED")]
    SwapFinalized,
}
impl fmt::Display for TradeWsTradesUpdateMetaFiveTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapFinalized => "SWAP_FINALIZED",
        };
        write!(f, "{}", s)
    }
}
