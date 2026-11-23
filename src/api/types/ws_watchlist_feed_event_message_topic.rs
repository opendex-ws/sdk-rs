pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsWatchlistFeedEventMessageTopic {
    WsWatchlistFeedEventMessageTopicZero(WsWatchlistFeedEventMessageTopicZero),

    WsWatchlistFeedEventMessageTopicOne(WsWatchlistFeedEventMessageTopicOne),

    WsWatchlistFeedEventMessageTopicThree(WsWatchlistFeedEventMessageTopicThree),

    WsWatchlistFeedEventMessageTopicFive(WsWatchlistFeedEventMessageTopicFive),

    WsWatchlistFeedEventMessageTopicSeven(WsWatchlistFeedEventMessageTopicSeven),

    String(String),
}

impl WsWatchlistFeedEventMessageTopic {
    pub fn is_ws_watchlist_feed_event_message_topic_zero(&self) -> bool {
        matches!(self, Self::WsWatchlistFeedEventMessageTopicZero(_))
    }

    pub fn is_ws_watchlist_feed_event_message_topic_one(&self) -> bool {
        matches!(self, Self::WsWatchlistFeedEventMessageTopicOne(_))
    }

    pub fn is_ws_watchlist_feed_event_message_topic_three(&self) -> bool {
        matches!(self, Self::WsWatchlistFeedEventMessageTopicThree(_))
    }

    pub fn is_ws_watchlist_feed_event_message_topic_five(&self) -> bool {
        matches!(self, Self::WsWatchlistFeedEventMessageTopicFive(_))
    }

    pub fn is_ws_watchlist_feed_event_message_topic_seven(&self) -> bool {
        matches!(self, Self::WsWatchlistFeedEventMessageTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_watchlist_feed_event_message_topic_zero(
        &self,
    ) -> Option<&WsWatchlistFeedEventMessageTopicZero> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_feed_event_message_topic_zero(
        self,
    ) -> Option<WsWatchlistFeedEventMessageTopicZero> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_feed_event_message_topic_one(
        &self,
    ) -> Option<&WsWatchlistFeedEventMessageTopicOne> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_feed_event_message_topic_one(
        self,
    ) -> Option<WsWatchlistFeedEventMessageTopicOne> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_feed_event_message_topic_three(
        &self,
    ) -> Option<&WsWatchlistFeedEventMessageTopicThree> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_feed_event_message_topic_three(
        self,
    ) -> Option<WsWatchlistFeedEventMessageTopicThree> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_feed_event_message_topic_five(
        &self,
    ) -> Option<&WsWatchlistFeedEventMessageTopicFive> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_feed_event_message_topic_five(
        self,
    ) -> Option<WsWatchlistFeedEventMessageTopicFive> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_feed_event_message_topic_seven(
        &self,
    ) -> Option<&WsWatchlistFeedEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_feed_event_message_topic_seven(
        self,
    ) -> Option<WsWatchlistFeedEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistFeedEventMessageTopicSeven(value) => Some(value),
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

impl fmt::Display for WsWatchlistFeedEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsWatchlistFeedEventMessageTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistFeedEventMessageTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistFeedEventMessageTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistFeedEventMessageTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistFeedEventMessageTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
