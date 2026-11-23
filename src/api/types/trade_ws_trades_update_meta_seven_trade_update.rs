pub use crate::prelude::*;

/// Identifies an update emitted when a submitted swap meets a trade target. Its value is always `TARGET_MET`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaSevenTradeUpdate {
    #[serde(rename = "TARGET_MET")]
    TargetMet,
}
impl fmt::Display for TradeWsTradesUpdateMetaSevenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetMet => "TARGET_MET",
        };
        write!(f, "{}", s)
    }
}
