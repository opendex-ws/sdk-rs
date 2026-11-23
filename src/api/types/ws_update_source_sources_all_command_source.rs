pub use crate::prelude::*;

/// Identifies the page source to replace. For this command, send the literal `sources.all`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSourcesAllCommandSource {
    #[serde(rename = "sources.all")]
    SourcesAll,
}
impl fmt::Display for WsUpdateSourceSourcesAllCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourcesAll => "sources.all",
        };
        write!(f, "{}", s)
    }
}
