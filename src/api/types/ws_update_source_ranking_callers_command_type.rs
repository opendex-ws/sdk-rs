pub use crate::prelude::*;

/// Set to `update_source` to replace the `ranking.callers` source on a page subscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceRankingCallersCommandType {
    #[serde(rename = "update_source")]
    UpdateSource,
}
impl fmt::Display for WsUpdateSourceRankingCallersCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSource => "update_source",
        };
        write!(f, "{}", s)
    }
}
