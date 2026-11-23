pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsWatchlistUpdateEventMessageTopic {
    WsWatchlistUpdateEventMessageTopicZero(WsWatchlistUpdateEventMessageTopicZero),

    WsWatchlistUpdateEventMessageTopicOne(WsWatchlistUpdateEventMessageTopicOne),

    WsWatchlistUpdateEventMessageTopicThree(WsWatchlistUpdateEventMessageTopicThree),

    WsWatchlistUpdateEventMessageTopicFive(WsWatchlistUpdateEventMessageTopicFive),

    WsWatchlistUpdateEventMessageTopicSeven(WsWatchlistUpdateEventMessageTopicSeven),

    String(String),
}

impl WsWatchlistUpdateEventMessageTopic {
    pub fn is_ws_watchlist_update_event_message_topic_zero(&self) -> bool {
        matches!(self, Self::WsWatchlistUpdateEventMessageTopicZero(_))
    }

    pub fn is_ws_watchlist_update_event_message_topic_one(&self) -> bool {
        matches!(self, Self::WsWatchlistUpdateEventMessageTopicOne(_))
    }

    pub fn is_ws_watchlist_update_event_message_topic_three(&self) -> bool {
        matches!(self, Self::WsWatchlistUpdateEventMessageTopicThree(_))
    }

    pub fn is_ws_watchlist_update_event_message_topic_five(&self) -> bool {
        matches!(self, Self::WsWatchlistUpdateEventMessageTopicFive(_))
    }

    pub fn is_ws_watchlist_update_event_message_topic_seven(&self) -> bool {
        matches!(self, Self::WsWatchlistUpdateEventMessageTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_watchlist_update_event_message_topic_zero(
        &self,
    ) -> Option<&WsWatchlistUpdateEventMessageTopicZero> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_update_event_message_topic_zero(
        self,
    ) -> Option<WsWatchlistUpdateEventMessageTopicZero> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_update_event_message_topic_one(
        &self,
    ) -> Option<&WsWatchlistUpdateEventMessageTopicOne> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_update_event_message_topic_one(
        self,
    ) -> Option<WsWatchlistUpdateEventMessageTopicOne> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_update_event_message_topic_three(
        &self,
    ) -> Option<&WsWatchlistUpdateEventMessageTopicThree> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_update_event_message_topic_three(
        self,
    ) -> Option<WsWatchlistUpdateEventMessageTopicThree> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_update_event_message_topic_five(
        &self,
    ) -> Option<&WsWatchlistUpdateEventMessageTopicFive> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_update_event_message_topic_five(
        self,
    ) -> Option<WsWatchlistUpdateEventMessageTopicFive> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_update_event_message_topic_seven(
        &self,
    ) -> Option<&WsWatchlistUpdateEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_update_event_message_topic_seven(
        self,
    ) -> Option<WsWatchlistUpdateEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicSeven(value) => Some(value),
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

impl fmt::Display for WsWatchlistUpdateEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsWatchlistUpdateEventMessageTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistUpdateEventMessageTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistUpdateEventMessageTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistUpdateEventMessageTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistUpdateEventMessageTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
