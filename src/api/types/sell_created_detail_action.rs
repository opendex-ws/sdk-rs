pub use crate::prelude::*;

/// Identifies this detail as a sell operation; always `SELL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SellCreatedDetailAction {
    #[serde(rename = "SELL")]
    Sell,
}
impl fmt::Display for SellCreatedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sell => "SELL",
        };
        write!(f, "{}", s)
    }
}
