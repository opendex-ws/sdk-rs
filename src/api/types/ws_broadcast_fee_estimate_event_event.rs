pub use crate::prelude::*;

/// Event type. Always `FEE_ESTIMATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastFeeEstimateEventEvent {
    #[serde(rename = "FEE_ESTIMATE")]
    FeeEstimate,
}
impl fmt::Display for WsBroadcastFeeEstimateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeeEstimate => "FEE_ESTIMATE",
        };
        write!(f, "{}", s)
    }
}
