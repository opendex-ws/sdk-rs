pub use crate::prelude::*;

/// Lifecycle identifier for the list update. This frame always uses `BUY_CREATED`, indicating that a buy trade was created.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "BUY_CREATED")]
    BuyCreated,
}
impl fmt::Display for WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuyCreated => "BUY_CREATED",
        };
        write!(f, "{}", s)
    }
}
