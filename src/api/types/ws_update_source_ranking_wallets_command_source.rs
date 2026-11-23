pub use crate::prelude::*;

/// Source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingWalletsCommandSource {
    #[serde(rename = "ranking.wallets")]
    RankingWallets,
}
impl fmt::Display for WsUpdateSourceRankingWalletsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RankingWallets => "ranking.wallets",
        };
        write!(f, "{}", s)
    }
}
