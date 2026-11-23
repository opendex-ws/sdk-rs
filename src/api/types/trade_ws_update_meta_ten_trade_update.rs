pub use crate::prelude::*;

/// The fixed value `TARGET_UPDATED` identifies an update reporting that a trade target was updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaTenTradeUpdate {
    #[serde(rename = "TARGET_UPDATED")]
    TargetUpdated,
}
impl fmt::Display for TradeWsUpdateMetaTenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetUpdated => "TARGET_UPDATED",
        };
        write!(f, "{}", s)
    }
}
