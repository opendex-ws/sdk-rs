pub use crate::prelude::*;

/// The fixed value `SELL_SUBMITTED` identifies an update reporting that a sell swap was submitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaThreeTradeUpdate {
    #[serde(rename = "SELL_SUBMITTED")]
    SellSubmitted,
}
impl fmt::Display for TradeWsUpdateMetaThreeTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellSubmitted => "SELL_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
