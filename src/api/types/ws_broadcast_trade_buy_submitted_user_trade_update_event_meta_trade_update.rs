pub use crate::prelude::*;

/// Lifecycle event represented by the frame; always `BUY_SUBMITTED`, meaning that a buy swap was submitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "BUY_SUBMITTED")]
    BuySubmitted,
}
impl fmt::Display for WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuySubmitted => "BUY_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
