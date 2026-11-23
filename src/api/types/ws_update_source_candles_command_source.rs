pub use crate::prelude::*;

/// Source to configure for the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceCandlesCommandSource {
    #[serde(rename = "candles")]
    Candles,
}
impl fmt::Display for WsUpdateSourceCandlesCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Candles => "candles",
        };
        write!(f, "{}", s)
    }
}
