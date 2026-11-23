pub use crate::prelude::*;

/// Event type. Always `TWITTER_EVENT`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTwitterEventEventMessageEvent {
    #[serde(rename = "TWITTER_EVENT")]
    TwitterEvent,
}
impl fmt::Display for WsTwitterEventEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TwitterEvent => "TWITTER_EVENT",
        };
        write!(f, "{}", s)
    }
}
