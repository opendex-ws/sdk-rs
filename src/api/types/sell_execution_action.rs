pub use crate::prelude::*;

/// Identifies this execution as a sell operation; the value is always `SELL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SellExecutionAction {
    #[serde(rename = "SELL")]
    Sell,
}
impl fmt::Display for SellExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sell => "SELL",
        };
        write!(f, "{}", s)
    }
}
