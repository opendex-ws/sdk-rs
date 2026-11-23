pub use crate::prelude::*;

/// The fixed value `SWAP_FINALIZED` identifies an update reporting that a swap was finalized.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaFiveTradeUpdate {
    #[serde(rename = "SWAP_FINALIZED")]
    SwapFinalized,
}
impl fmt::Display for TradeWsUpdateMetaFiveTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapFinalized => "SWAP_FINALIZED",
        };
        write!(f, "{}", s)
    }
}
