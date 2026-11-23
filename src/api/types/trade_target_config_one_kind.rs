pub use crate::prelude::*;

/// Selects the stop-loss variant. The only accepted value is STOP_LOSS.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeTargetConfigOneKind {
    #[serde(rename = "STOP_LOSS")]
    StopLoss,
}
impl fmt::Display for TradeTargetConfigOneKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::StopLoss => "STOP_LOSS",
        };
        write!(f, "{}", s)
    }
}
