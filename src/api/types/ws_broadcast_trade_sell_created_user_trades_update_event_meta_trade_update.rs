pub use crate::prelude::*;

/// Lifecycle discriminator for this list refresh; always `SELL_CREATED`, indicating that a sell trade was created.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "SELL_CREATED")]
    SellCreated,
}
impl fmt::Display for WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellCreated => "SELL_CREATED",
        };
        write!(f, "{}", s)
    }
}
