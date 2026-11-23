pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsWatchlistCallEventMessageTopic {
    WsWatchlistCallEventMessageTopicZero(WsWatchlistCallEventMessageTopicZero),

    WsWatchlistCallEventMessageTopicOne(WsWatchlistCallEventMessageTopicOne),

    WsWatchlistCallEventMessageTopicThree(WsWatchlistCallEventMessageTopicThree),

    WsWatchlistCallEventMessageTopicFive(WsWatchlistCallEventMessageTopicFive),

    WsWatchlistCallEventMessageTopicSeven(WsWatchlistCallEventMessageTopicSeven),

    String(String),
}

impl WsWatchlistCallEventMessageTopic {
    pub fn is_ws_watchlist_call_event_message_topic_zero(&self) -> bool {
        matches!(self, Self::WsWatchlistCallEventMessageTopicZero(_))
    }

    pub fn is_ws_watchlist_call_event_message_topic_one(&self) -> bool {
        matches!(self, Self::WsWatchlistCallEventMessageTopicOne(_))
    }

    pub fn is_ws_watchlist_call_event_message_topic_three(&self) -> bool {
        matches!(self, Self::WsWatchlistCallEventMessageTopicThree(_))
    }

    pub fn is_ws_watchlist_call_event_message_topic_five(&self) -> bool {
        matches!(self, Self::WsWatchlistCallEventMessageTopicFive(_))
    }

    pub fn is_ws_watchlist_call_event_message_topic_seven(&self) -> bool {
        matches!(self, Self::WsWatchlistCallEventMessageTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_watchlist_call_event_message_topic_zero(
        &self,
    ) -> Option<&WsWatchlistCallEventMessageTopicZero> {
        match self {
            Self::WsWatchlistCallEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_call_event_message_topic_zero(
        self,
    ) -> Option<WsWatchlistCallEventMessageTopicZero> {
        match self {
            Self::WsWatchlistCallEventMessageTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_call_event_message_topic_one(
        &self,
    ) -> Option<&WsWatchlistCallEventMessageTopicOne> {
        match self {
            Self::WsWatchlistCallEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_call_event_message_topic_one(
        self,
    ) -> Option<WsWatchlistCallEventMessageTopicOne> {
        match self {
            Self::WsWatchlistCallEventMessageTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_call_event_message_topic_three(
        &self,
    ) -> Option<&WsWatchlistCallEventMessageTopicThree> {
        match self {
            Self::WsWatchlistCallEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_call_event_message_topic_three(
        self,
    ) -> Option<WsWatchlistCallEventMessageTopicThree> {
        match self {
            Self::WsWatchlistCallEventMessageTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_call_event_message_topic_five(
        &self,
    ) -> Option<&WsWatchlistCallEventMessageTopicFive> {
        match self {
            Self::WsWatchlistCallEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_call_event_message_topic_five(
        self,
    ) -> Option<WsWatchlistCallEventMessageTopicFive> {
        match self {
            Self::WsWatchlistCallEventMessageTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_watchlist_call_event_message_topic_seven(
        &self,
    ) -> Option<&WsWatchlistCallEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistCallEventMessageTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_watchlist_call_event_message_topic_seven(
        self,
    ) -> Option<WsWatchlistCallEventMessageTopicSeven> {
        match self {
            Self::WsWatchlistCallEventMessageTopicSeven(value) => Some(value),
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

impl fmt::Display for WsWatchlistCallEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsWatchlistCallEventMessageTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistCallEventMessageTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistCallEventMessageTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistCallEventMessageTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsWatchlistCallEventMessageTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
