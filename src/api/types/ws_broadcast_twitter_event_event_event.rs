pub use crate::prelude::*;

/// The fixed event name for this frame; always `TWITTER_EVENT`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTwitterEventEventEvent {
    #[serde(rename = "TWITTER_EVENT")]
    TwitterEvent,
}
impl fmt::Display for WsBroadcastTwitterEventEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TwitterEvent => "TWITTER_EVENT",
        };
        write!(f, "{}", s)
    }
}
