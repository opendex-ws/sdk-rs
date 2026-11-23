pub use crate::prelude::*;

/// Source configuration to replace; the only accepted value for this command is `calls`. A source that is not valid for the target page subscription is rejected with an error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceCallsCommandSource {
    #[serde(rename = "calls")]
    Calls,
}
impl fmt::Display for WsUpdateSourceCallsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Calls => "calls",
        };
        write!(f, "{}", s)
    }
}
