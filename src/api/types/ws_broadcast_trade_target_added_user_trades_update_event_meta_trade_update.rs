pub use crate::prelude::*;

/// Identifies the trading lifecycle represented by this frame; for this event, it is always `TARGET_ADDED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_ADDED")]
    TargetAdded,
}
impl fmt::Display for WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetAdded => "TARGET_ADDED",
        };
        write!(f, "{}", s)
    }
}
