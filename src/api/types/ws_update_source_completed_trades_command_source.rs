pub use crate::prelude::*;

/// Identifies the source being replaced; this command accepts only `completedTrades`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceCompletedTradesCommandSource {
    #[serde(rename = "completedTrades")]
    CompletedTrades,
}
impl fmt::Display for WsUpdateSourceCompletedTradesCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CompletedTrades => "completedTrades",
        };
        write!(f, "{}", s)
    }
}
