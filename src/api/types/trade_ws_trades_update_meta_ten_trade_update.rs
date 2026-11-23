pub use crate::prelude::*;

/// Identifies an update reporting that a trade target was updated. Its value is always `TARGET_UPDATED`; the accompanying details describe the resulting target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaTenTradeUpdate {
    #[serde(rename = "TARGET_UPDATED")]
    TargetUpdated,
}
impl fmt::Display for TradeWsTradesUpdateMetaTenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetUpdated => "TARGET_UPDATED",
        };
        write!(f, "{}", s)
    }
}
