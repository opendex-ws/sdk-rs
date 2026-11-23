pub use crate::prelude::*;

/// The fixed value `SWAP_CONFIRMED` identifies an update confirming a swap.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaFourTradeUpdate {
    #[serde(rename = "SWAP_CONFIRMED")]
    SwapConfirmed,
}
impl fmt::Display for TradeWsUpdateMetaFourTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapConfirmed => "SWAP_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
