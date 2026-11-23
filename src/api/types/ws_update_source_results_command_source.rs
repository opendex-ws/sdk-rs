pub use crate::prelude::*;

/// Identifies the subscription source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceResultsCommandSource {
    #[serde(rename = "results")]
    Results,
}
impl fmt::Display for WsUpdateSourceResultsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Results => "results",
        };
        write!(f, "{}", s)
    }
}
