pub use crate::prelude::*;

/// Identifies the executed action; this response always returns `ADD_TARGET`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AddTargetTradeResponseExecutionAction {
    #[serde(rename = "ADD_TARGET")]
    AddTarget,
}
impl fmt::Display for AddTargetTradeResponseExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AddTarget => "ADD_TARGET",
        };
        write!(f, "{}", s)
    }
}
