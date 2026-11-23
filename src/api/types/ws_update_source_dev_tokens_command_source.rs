pub use crate::prelude::*;

/// Data source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceDevTokensCommandSource {
    #[serde(rename = "devTokens")]
    DevTokens,
}
impl fmt::Display for WsUpdateSourceDevTokensCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::DevTokens => "devTokens",
        };
        write!(f, "{}", s)
    }
}
