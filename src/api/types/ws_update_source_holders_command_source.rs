pub use crate::prelude::*;

/// Identifies the source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceHoldersCommandSource {
    #[serde(rename = "holders")]
    Holders,
}
impl fmt::Display for WsUpdateSourceHoldersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Holders => "holders",
        };
        write!(f, "{}", s)
    }
}
