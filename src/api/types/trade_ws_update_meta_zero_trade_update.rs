pub use crate::prelude::*;

/// The fixed value `BUY_CREATED` identifies an update reporting that a buy trade was created.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaZeroTradeUpdate {
    #[serde(rename = "BUY_CREATED")]
    BuyCreated,
}
impl fmt::Display for TradeWsUpdateMetaZeroTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuyCreated => "BUY_CREATED",
        };
        write!(f, "{}", s)
    }
}
