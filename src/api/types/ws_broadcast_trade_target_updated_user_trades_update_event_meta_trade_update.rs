pub use crate::prelude::*;

/// Lifecycle update represented by this frame; always `TARGET_UPDATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_UPDATED")]
    TargetUpdated,
}
impl fmt::Display for WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetUpdated => "TARGET_UPDATED",
        };
        write!(f, "{}", s)
    }
}
