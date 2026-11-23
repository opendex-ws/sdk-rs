pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTwitterPersonalCommandTopic {
    #[serde(rename = "twitter:personal")]
    TwitterPersonal,
}
impl fmt::Display for WsSubscribeTwitterPersonalCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TwitterPersonal => "twitter:personal",
        };
        write!(f, "{}", s)
    }
}
