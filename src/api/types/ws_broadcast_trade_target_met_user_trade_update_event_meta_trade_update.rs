pub use crate::prelude::*;

/// Identifies this update as `TARGET_MET`, indicating that a configured trade target was reached.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetMetUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TARGET_MET")]
    TargetMet,
}
impl fmt::Display for WsBroadcastTradeTargetMetUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetMet => "TARGET_MET",
        };
        write!(f, "{}", s)
    }
}
