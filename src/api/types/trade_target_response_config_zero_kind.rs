pub use crate::prelude::*;

/// Identifies a take-profit target configuration. This value is always `TAKE_PROFIT`; the configuration includes `trigger` and `sellPct` and has no `mode`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeTargetResponseConfigZeroKind {
    #[serde(rename = "TAKE_PROFIT")]
    TakeProfit,
}
impl fmt::Display for TradeTargetResponseConfigZeroKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TakeProfit => "TAKE_PROFIT",
        };
        write!(f, "{}", s)
    }
}
