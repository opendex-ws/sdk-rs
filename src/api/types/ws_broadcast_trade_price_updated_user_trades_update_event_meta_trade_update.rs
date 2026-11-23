pub use crate::prelude::*;

/// Always `PRICE_UPDATED`, indicating that the trade records changed because a price update was applied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "PRICE_UPDATED")]
    PriceUpdated,
}
impl fmt::Display for WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PriceUpdated => "PRICE_UPDATED",
        };
        write!(f, "{}", s)
    }
}
