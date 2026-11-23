pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsBroadcastWatchlistFeedEventTopic {
    WsBroadcastWatchlistFeedEventTopicZero(WsBroadcastWatchlistFeedEventTopicZero),

    WsBroadcastWatchlistFeedEventTopicOne(WsBroadcastWatchlistFeedEventTopicOne),

    WsBroadcastWatchlistFeedEventTopicThree(WsBroadcastWatchlistFeedEventTopicThree),

    WsBroadcastWatchlistFeedEventTopicFive(WsBroadcastWatchlistFeedEventTopicFive),

    WsBroadcastWatchlistFeedEventTopicSeven(WsBroadcastWatchlistFeedEventTopicSeven),

    String(String),
}

impl WsBroadcastWatchlistFeedEventTopic {
    pub fn is_ws_broadcast_watchlist_feed_event_topic_zero(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEventTopicZero(_))
    }

    pub fn is_ws_broadcast_watchlist_feed_event_topic_one(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEventTopicOne(_))
    }

    pub fn is_ws_broadcast_watchlist_feed_event_topic_three(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEventTopicThree(_))
    }

    pub fn is_ws_broadcast_watchlist_feed_event_topic_five(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEventTopicFive(_))
    }

    pub fn is_ws_broadcast_watchlist_feed_event_topic_seven(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistFeedEventTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_broadcast_watchlist_feed_event_topic_zero(
        &self,
    ) -> Option<&WsBroadcastWatchlistFeedEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event_topic_zero(
        self,
    ) -> Option<WsBroadcastWatchlistFeedEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_feed_event_topic_one(
        &self,
    ) -> Option<&WsBroadcastWatchlistFeedEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event_topic_one(
        self,
    ) -> Option<WsBroadcastWatchlistFeedEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_feed_event_topic_three(
        &self,
    ) -> Option<&WsBroadcastWatchlistFeedEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event_topic_three(
        self,
    ) -> Option<WsBroadcastWatchlistFeedEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_feed_event_topic_five(
        &self,
    ) -> Option<&WsBroadcastWatchlistFeedEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event_topic_five(
        self,
    ) -> Option<WsBroadcastWatchlistFeedEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_feed_event_topic_seven(
        &self,
    ) -> Option<&WsBroadcastWatchlistFeedEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_feed_event_topic_seven(
        self,
    ) -> Option<WsBroadcastWatchlistFeedEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsBroadcastWatchlistFeedEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsBroadcastWatchlistFeedEventTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistFeedEventTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistFeedEventTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistFeedEventTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistFeedEventTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
