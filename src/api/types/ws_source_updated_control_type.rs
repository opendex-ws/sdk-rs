pub use crate::prelude::*;

/// Control-message discriminator; always `source_updated` for a successful page-source replacement acknowledgement.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSourceUpdatedControlType {
    #[serde(rename = "source_updated")]
    SourceUpdated,
}
impl fmt::Display for WsSourceUpdatedControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourceUpdated => "source_updated",
        };
        write!(f, "{}", s)
    }
}
