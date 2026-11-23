pub use crate::prelude::*;

/// Lifecycle represented by this frame: `SELL_SUBMITTED`, indicating that a sell swap was submitted but not necessarily confirmed or finalized.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SELL_SUBMITTED")]
    SellSubmitted,
}
impl fmt::Display for WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellSubmitted => "SELL_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
