pub use crate::prelude::*;

/// Selects the take-profit variant. The only accepted value is TAKE_PROFIT.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeTargetConfigZeroKind {
    #[serde(rename = "TAKE_PROFIT")]
    TakeProfit,
}
impl fmt::Display for TradeTargetConfigZeroKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TakeProfit => "TAKE_PROFIT",
        };
        write!(f, "{}", s)
    }
}
