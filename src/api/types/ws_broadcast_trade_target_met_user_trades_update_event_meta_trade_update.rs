pub use crate::prelude::*;

/// Lifecycle change represented by this frame; always `TARGET_MET`, indicating that the configured trade target was reached.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetMetUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_MET")]
    TargetMet,
}
impl fmt::Display for WsBroadcastTradeTargetMetUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetMet => "TARGET_MET",
        };
        write!(f, "{}", s)
    }
}
