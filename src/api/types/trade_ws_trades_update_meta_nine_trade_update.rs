pub use crate::prelude::*;

/// Identifies an update reporting that a trade target was added. Its value is always `TARGET_ADDED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaNineTradeUpdate {
    #[serde(rename = "TARGET_ADDED")]
    TargetAdded,
}
impl fmt::Display for TradeWsTradesUpdateMetaNineTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetAdded => "TARGET_ADDED",
        };
        write!(f, "{}", s)
    }
}
