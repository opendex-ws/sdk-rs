pub use crate::prelude::*;

/// Identifies the operation as target removal; always `REMOVE_TARGET` in this response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RemoveTargetTradeResponseExecutionAction {
    #[serde(rename = "REMOVE_TARGET")]
    RemoveTarget,
}
impl fmt::Display for RemoveTargetTradeResponseExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RemoveTarget => "REMOVE_TARGET",
        };
        write!(f, "{}", s)
    }
}
