pub use crate::prelude::*;

/// The fixed value `SELL_CREATED` identifies an update reporting that a sell trade was created.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaOneTradeUpdate {
    #[serde(rename = "SELL_CREATED")]
    SellCreated,
}
impl fmt::Display for TradeWsUpdateMetaOneTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellCreated => "SELL_CREATED",
        };
        write!(f, "{}", s)
    }
}
