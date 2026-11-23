pub use crate::prelude::*;

/// Lifecycle change represented by this frame; always TARGET_UPDATED, indicating that a trade target was updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_UPDATED")]
    TargetUpdated,
}
impl fmt::Display for WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetUpdated => "TARGET_UPDATED",
        };
        write!(f, "{}", s)
    }
}
