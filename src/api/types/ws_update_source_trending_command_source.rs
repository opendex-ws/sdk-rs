pub use crate::prelude::*;

/// Identifies the scanner source configuration being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTrendingCommandSource {
    #[serde(rename = "trending")]
    Trending,
}
impl fmt::Display for WsUpdateSourceTrendingCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Trending => "trending",
        };
        write!(f, "{}", s)
    }
}
