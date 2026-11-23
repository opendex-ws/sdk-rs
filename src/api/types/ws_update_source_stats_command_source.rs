pub use crate::prelude::*;

/// Identifies the page source to replace. Another value causes an error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceStatsCommandSource {
    #[serde(rename = "stats")]
    Stats,
}
impl fmt::Display for WsUpdateSourceStatsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Stats => "stats",
        };
        write!(f, "{}", s)
    }
}
