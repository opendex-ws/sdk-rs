pub use crate::prelude::*;

/// Identifies this executed swap as the token-purchase leg of the trade.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeBaseSwapsItemZeroSide {
    #[serde(rename = "BUY")]
    Buy,
}
impl fmt::Display for TradeBaseSwapsItemZeroSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Buy => "BUY",
        };
        write!(f, "{}", s)
    }
}
