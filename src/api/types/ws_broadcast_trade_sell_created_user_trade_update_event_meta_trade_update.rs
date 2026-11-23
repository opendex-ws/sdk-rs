pub use crate::prelude::*;

/// Identifies the trading lifecycle represented by this frame. Its value is always `SELL_CREATED`, indicating that a sell trade was created.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SELL_CREATED")]
    SellCreated,
}
impl fmt::Display for WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellCreated => "SELL_CREATED",
        };
        write!(f, "{}", s)
    }
}
