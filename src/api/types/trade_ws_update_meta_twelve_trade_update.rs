pub use crate::prelude::*;

/// The literal value `SWAP_QUICK_CONFIRM`, identifying a WebSocket user-trade update for a Solana swap quick confirmation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaTwelveTradeUpdate {
    #[serde(rename = "SWAP_QUICK_CONFIRM")]
    SwapQuickConfirm,
}
impl fmt::Display for TradeWsUpdateMetaTwelveTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapQuickConfirm => "SWAP_QUICK_CONFIRM",
        };
        write!(f, "{}", s)
    }
}
