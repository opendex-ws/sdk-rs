pub use crate::prelude::*;

/// Identifies the operation that produced this result.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TargetAddedDetailAction {
    #[serde(rename = "ADD_TARGET")]
    AddTarget,
}
impl fmt::Display for TargetAddedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AddTarget => "ADD_TARGET",
        };
        write!(f, "{}", s)
    }
}
