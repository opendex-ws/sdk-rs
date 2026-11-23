pub use crate::prelude::*;

/// Always `BUY_SUBMITTED`, indicating that the associated buy swap has been submitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "BUY_SUBMITTED")]
    BuySubmitted,
}
impl fmt::Display for WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuySubmitted => "BUY_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
