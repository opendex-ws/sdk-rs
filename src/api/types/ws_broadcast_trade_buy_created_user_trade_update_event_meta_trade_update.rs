pub use crate::prelude::*;

/// Identifies the trade lifecycle update carried by this frame. It is always `BUY_CREATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "BUY_CREATED")]
    BuyCreated,
}
impl fmt::Display for WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuyCreated => "BUY_CREATED",
        };
        write!(f, "{}", s)
    }
}
