pub use crate::prelude::*;

/// Always `TARGET_ADDED`, identifying this frame as reporting a newly added trade target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_ADDED")]
    TargetAdded,
}
impl fmt::Display for WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetAdded => "TARGET_ADDED",
        };
        write!(f, "{}", s)
    }
}
