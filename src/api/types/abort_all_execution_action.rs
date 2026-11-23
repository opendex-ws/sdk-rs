pub use crate::prelude::*;

/// Action discriminator for aborting all applicable swaps; always `ABORT_ALL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AbortAllExecutionAction {
    #[serde(rename = "ABORT_ALL")]
    AbortAll,
}
impl fmt::Display for AbortAllExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AbortAll => "ABORT_ALL",
        };
        write!(f, "{}", s)
    }
}
