pub use crate::prelude::*;

/// The fixed value `TARGET_ADDED` identifies an update reporting that a trade target was added.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaNineTradeUpdate {
    #[serde(rename = "TARGET_ADDED")]
    TargetAdded,
}
impl fmt::Display for TradeWsUpdateMetaNineTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetAdded => "TARGET_ADDED",
        };
        write!(f, "{}", s)
    }
}
