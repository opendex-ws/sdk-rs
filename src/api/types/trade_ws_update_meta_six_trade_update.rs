pub use crate::prelude::*;

/// The fixed value `PRICE_UPDATED` identifies an update carrying refreshed client-visible trade values after a price-related change.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaSixTradeUpdate {
    #[serde(rename = "PRICE_UPDATED")]
    PriceUpdated,
}
impl fmt::Display for TradeWsUpdateMetaSixTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PriceUpdated => "PRICE_UPDATED",
        };
        write!(f, "{}", s)
    }
}
