pub use crate::prelude::*;

/// Always `TARGET_REMOVED`, indicating that a trade target was removed. The accompanying `data.detail` contains the removal action, request, and applied settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_REMOVED")]
    TargetRemoved,
}
impl fmt::Display for WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetRemoved => "TARGET_REMOVED",
        };
        write!(f, "{}", s)
    }
}
