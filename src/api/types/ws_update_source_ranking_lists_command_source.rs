pub use crate::prelude::*;

/// Source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingListsCommandSource {
    #[serde(rename = "ranking.lists")]
    RankingLists,
}
impl fmt::Display for WsUpdateSourceRankingListsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RankingLists => "ranking.lists",
        };
        write!(f, "{}", s)
    }
}
