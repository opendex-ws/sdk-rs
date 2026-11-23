pub use crate::prelude::*;

/// Identifies this pending swap as a sell. The value is always `SELL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ActiveTradePendingSwapsItemOneSide {
    #[serde(rename = "SELL")]
    Sell,
}
impl fmt::Display for ActiveTradePendingSwapsItemOneSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sell => "SELL",
        };
        write!(f, "{}", s)
    }
}
