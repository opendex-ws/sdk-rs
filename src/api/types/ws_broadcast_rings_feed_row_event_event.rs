pub use crate::prelude::*;

/// Event type. Always `RINGS_FEED_ROW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastRingsFeedRowEventEvent {
    #[serde(rename = "RINGS_FEED_ROW")]
    RingsFeedRow,
}
impl fmt::Display for WsBroadcastRingsFeedRowEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RingsFeedRow => "RINGS_FEED_ROW",
        };
        write!(f, "{}", s)
    }
}
