pub use crate::prelude::*;

/// The action represented by this execution result. Always `BUY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BuyExecutionAction {
    #[serde(rename = "BUY")]
    Buy,
}
impl fmt::Display for BuyExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Buy => "BUY",
        };
        write!(f, "{}", s)
    }
}
