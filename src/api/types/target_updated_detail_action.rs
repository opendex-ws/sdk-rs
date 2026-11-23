pub use crate::prelude::*;

/// Identifies the action that produced this detail; always `UPDATE_TARGET`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TargetUpdatedDetailAction {
    #[serde(rename = "UPDATE_TARGET")]
    UpdateTarget,
}
impl fmt::Display for TargetUpdatedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateTarget => "UPDATE_TARGET",
        };
        write!(f, "{}", s)
    }
}
