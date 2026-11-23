pub use crate::prelude::*;

/// Identifies an update reporting that the affected trade's price changed. Its value is always `PRICE_UPDATED`; no update is emitted when the price is unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaSixTradeUpdate {
    #[serde(rename = "PRICE_UPDATED")]
    PriceUpdated,
}
impl fmt::Display for TradeWsTradesUpdateMetaSixTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PriceUpdated => "PRICE_UPDATED",
        };
        write!(f, "{}", s)
    }
}
