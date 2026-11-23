pub use crate::prelude::*;

/// Identifies the completed action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TargetRemovedDetailAction {
    #[serde(rename = "REMOVE_TARGET")]
    RemoveTarget,
}
impl fmt::Display for TargetRemovedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RemoveTarget => "REMOVE_TARGET",
        };
        write!(f, "{}", s)
    }
}
