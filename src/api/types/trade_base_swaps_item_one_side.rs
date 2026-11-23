pub use crate::prelude::*;

/// Identifies this executed swap as the token-sale leg of the trade. This SELL variant does not include a buy strategy and is used for confirmed SELL swaps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeBaseSwapsItemOneSide {
    #[serde(rename = "SELL")]
    Sell,
}
impl fmt::Display for TradeBaseSwapsItemOneSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sell => "SELL",
        };
        write!(f, "{}", s)
    }
}
