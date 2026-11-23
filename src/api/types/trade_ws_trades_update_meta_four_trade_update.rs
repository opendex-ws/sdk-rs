pub use crate::prelude::*;

/// Event code for confirmation of a swap: `SWAP_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaFourTradeUpdate {
    #[serde(rename = "SWAP_CONFIRMED")]
    SwapConfirmed,
}
impl fmt::Display for TradeWsTradesUpdateMetaFourTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapConfirmed => "SWAP_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
