pub use crate::prelude::*;

/// Source to apply to the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingTgCommandSource {
    #[serde(rename = "ranking.tg")]
    RankingTg,
}
impl fmt::Display for WsUpdateSourceRankingTgCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RankingTg => "ranking.tg",
        };
        write!(f, "{}", s)
    }
}
