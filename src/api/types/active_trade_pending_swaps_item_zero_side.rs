pub use crate::prelude::*;

/// Identifies this pending swap as a buy. The value is always `BUY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ActiveTradePendingSwapsItemZeroSide {
    #[serde(rename = "BUY")]
    Buy,
}
impl fmt::Display for ActiveTradePendingSwapsItemZeroSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Buy => "BUY",
        };
        write!(f, "{}", s)
    }
}
