pub use crate::prelude::*;

/// Identifies the execution record as an `UPDATE_TARGET` action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateTargetTradeResponseExecutionAction {
    #[serde(rename = "UPDATE_TARGET")]
    UpdateTarget,
}
impl fmt::Display for UpdateTargetTradeResponseExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateTarget => "UPDATE_TARGET",
        };
        write!(f, "{}", s)
    }
}
