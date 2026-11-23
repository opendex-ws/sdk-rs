pub use crate::prelude::*;

/// The literal value `TARGET_REMOVED`, indicating that a trade target was removed. The accompanying update details include the removal action, request, and resulting settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaElevenTradeUpdate {
    #[serde(rename = "TARGET_REMOVED")]
    TargetRemoved,
}
impl fmt::Display for TradeWsUpdateMetaElevenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TargetRemoved => "TARGET_REMOVED",
        };
        write!(f, "{}", s)
    }
}
