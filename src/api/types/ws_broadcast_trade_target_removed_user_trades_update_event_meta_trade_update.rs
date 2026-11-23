pub use crate::prelude::*;

/// Lifecycle update type; for this frame it is always `TARGET_REMOVED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_REMOVED")]
    TargetRemoved,
}
impl fmt::Display for WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetRemoved => "TARGET_REMOVED",
        };
        write!(f, "{}", s)
    }
}
