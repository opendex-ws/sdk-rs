pub use crate::prelude::*;

/// Identifies the page source to replace. Set this value to `activeTrades`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceActiveTradesCommandSource {
    #[serde(rename = "activeTrades")]
    ActiveTrades,
}
impl fmt::Display for WsUpdateSourceActiveTradesCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ActiveTrades => "activeTrades",
        };
        write!(f, "{}", s)
    }
}
