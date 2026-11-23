pub use crate::prelude::*;

/// Lifecycle represented by this frame: `SELL_SUBMITTED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "SELL_SUBMITTED")]
    SellSubmitted,
}
impl fmt::Display for WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellSubmitted => "SELL_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
