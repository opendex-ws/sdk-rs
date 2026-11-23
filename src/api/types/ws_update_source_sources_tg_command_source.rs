pub use crate::prelude::*;

/// Page source path to replace; An invalid source path returns an error and does not change the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSourcesTgCommandSource {
    #[serde(rename = "sources.tg")]
    SourcesTg,
}
impl fmt::Display for WsUpdateSourceSourcesTgCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourcesTg => "sources.tg",
        };
        write!(f, "{}", s)
    }
}
