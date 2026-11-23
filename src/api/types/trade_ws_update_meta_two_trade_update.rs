pub use crate::prelude::*;

/// The fixed value `BUY_SUBMITTED` identifies an update reporting that a buy swap was submitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaTwoTradeUpdate {
    #[serde(rename = "BUY_SUBMITTED")]
    BuySubmitted,
}
impl fmt::Display for TradeWsUpdateMetaTwoTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuySubmitted => "BUY_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
