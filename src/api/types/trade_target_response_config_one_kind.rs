pub use crate::prelude::*;

/// Identifies a stop-loss target configuration. This value is always `STOP_LOSS`; the response includes `trigger`, `sellPct`, and `mode`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeTargetResponseConfigOneKind {
    #[serde(rename = "STOP_LOSS")]
    StopLoss,
}
impl fmt::Display for TradeTargetResponseConfigOneKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::StopLoss => "STOP_LOSS",
        };
        write!(f, "{}", s)
    }
}
