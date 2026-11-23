pub use crate::prelude::*;

/// Topic for subscribing to live search-page updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageSearchCommandTopic {
    #[serde(rename = "page:search")]
    PageSearch,
}
impl fmt::Display for WsSubscribePageSearchCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageSearch => "page:search",
        };
        write!(f, "{}", s)
    }
}
