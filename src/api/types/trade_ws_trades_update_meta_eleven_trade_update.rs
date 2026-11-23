pub use crate::prelude::*;

/// Always `TARGET_REMOVED`; the accompanying detail identifies the removed target. Remove the affected trade IDs in `removedTradeIds` from the client view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaElevenTradeUpdate {
    #[serde(rename = "TARGET_REMOVED")]
    TargetRemoved,
}
impl fmt::Display for TradeWsTradesUpdateMetaElevenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetRemoved => "TARGET_REMOVED",
        };
        write!(f, "{}", s)
    }
}
