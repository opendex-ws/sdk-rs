pub use crate::prelude::*;

/// Event code for creation of a buy trade: `BUY_CREATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaZeroTradeUpdate {
    #[serde(rename = "BUY_CREATED")]
    BuyCreated,
}
impl fmt::Display for TradeWsTradesUpdateMetaZeroTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuyCreated => "BUY_CREATED",
        };
        write!(f, "{}", s)
    }
}
