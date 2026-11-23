pub use crate::prelude::*;

/// Source path to update; set this value to `sources.lists`. The source must belong to the existing page subscription identified by `subId`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSourcesListsCommandSource {
    #[serde(rename = "sources.lists")]
    SourcesLists,
}
impl fmt::Display for WsUpdateSourceSourcesListsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourcesLists => "sources.lists",
        };
        write!(f, "{}", s)
    }
}
