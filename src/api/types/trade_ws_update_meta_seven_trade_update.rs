pub use crate::prelude::*;

/// The fixed value `TARGET_MET` identifies an update reporting that a configured trade target was met.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaSevenTradeUpdate {
    #[serde(rename = "TARGET_MET")]
    TargetMet,
}
impl fmt::Display for TradeWsUpdateMetaSevenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetMet => "TARGET_MET",
        };
        write!(f, "{}", s)
    }
}
