pub use crate::prelude::*;

/// Always `SWAP_QUICK_CONFIRM`, identifying a Solana swap quick-confirmation update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SWAP_QUICK_CONFIRM")]
    SwapQuickConfirm,
}
impl fmt::Display for WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapQuickConfirm => "SWAP_QUICK_CONFIRM",
        };
        write!(f, "{}", s)
    }
}
