pub use crate::prelude::*;

/// Event code for creation of a sell trade: `SELL_CREATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaOneTradeUpdate {
    #[serde(rename = "SELL_CREATED")]
    SellCreated,
}
impl fmt::Display for TradeWsTradesUpdateMetaOneTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellCreated => "SELL_CREATED",
        };
        write!(f, "{}", s)
    }
}
