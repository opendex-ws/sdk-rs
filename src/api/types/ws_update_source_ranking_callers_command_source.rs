pub use crate::prelude::*;

/// Identifies the source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingCallersCommandSource {
    #[serde(rename = "ranking.callers")]
    RankingCallers,
}
impl fmt::Display for WsUpdateSourceRankingCallersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RankingCallers => "ranking.callers",
        };
        write!(f, "{}", s)
    }
}
