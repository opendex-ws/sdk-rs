pub use crate::prelude::*;

/// Source type being replaced. Set this field to `bots`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceBotsCommandSource {
    #[serde(rename = "bots")]
    Bots,
}
impl fmt::Display for WsUpdateSourceBotsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Bots => "bots",
        };
        write!(f, "{}", s)
    }
}
