pub use crate::prelude::*;

/// Source to replace; set to `ranking.all`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingAllCommandSource {
    #[serde(rename = "ranking.all")]
    RankingAll,
}
impl fmt::Display for WsUpdateSourceRankingAllCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RankingAll => "ranking.all",
        };
        write!(f, "{}", s)
    }
}
