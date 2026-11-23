pub use crate::prelude::*;

/// Selects the token source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTokenCommandSource {
    #[serde(rename = "token")]
    Token,
}
impl fmt::Display for WsUpdateSourceTokenCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Token => "token",
        };
        write!(f, "{}", s)
    }
}
