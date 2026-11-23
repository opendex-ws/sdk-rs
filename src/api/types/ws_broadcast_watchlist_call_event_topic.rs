pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsBroadcastWatchlistCallEventTopic {
    WsBroadcastWatchlistCallEventTopicZero(WsBroadcastWatchlistCallEventTopicZero),

    WsBroadcastWatchlistCallEventTopicOne(WsBroadcastWatchlistCallEventTopicOne),

    WsBroadcastWatchlistCallEventTopicThree(WsBroadcastWatchlistCallEventTopicThree),

    WsBroadcastWatchlistCallEventTopicFive(WsBroadcastWatchlistCallEventTopicFive),

    WsBroadcastWatchlistCallEventTopicSeven(WsBroadcastWatchlistCallEventTopicSeven),

    String(String),
}

impl WsBroadcastWatchlistCallEventTopic {
    pub fn is_ws_broadcast_watchlist_call_event_topic_zero(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEventTopicZero(_))
    }

    pub fn is_ws_broadcast_watchlist_call_event_topic_one(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEventTopicOne(_))
    }

    pub fn is_ws_broadcast_watchlist_call_event_topic_three(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEventTopicThree(_))
    }

    pub fn is_ws_broadcast_watchlist_call_event_topic_five(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEventTopicFive(_))
    }

    pub fn is_ws_broadcast_watchlist_call_event_topic_seven(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistCallEventTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_broadcast_watchlist_call_event_topic_zero(
        &self,
    ) -> Option<&WsBroadcastWatchlistCallEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event_topic_zero(
        self,
    ) -> Option<WsBroadcastWatchlistCallEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_call_event_topic_one(
        &self,
    ) -> Option<&WsBroadcastWatchlistCallEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event_topic_one(
        self,
    ) -> Option<WsBroadcastWatchlistCallEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_call_event_topic_three(
        &self,
    ) -> Option<&WsBroadcastWatchlistCallEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event_topic_three(
        self,
    ) -> Option<WsBroadcastWatchlistCallEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_call_event_topic_five(
        &self,
    ) -> Option<&WsBroadcastWatchlistCallEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event_topic_five(
        self,
    ) -> Option<WsBroadcastWatchlistCallEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_call_event_topic_seven(
        &self,
    ) -> Option<&WsBroadcastWatchlistCallEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_call_event_topic_seven(
        self,
    ) -> Option<WsBroadcastWatchlistCallEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicSeven(value) => Some(value),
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

impl fmt::Display for WsBroadcastWatchlistCallEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsBroadcastWatchlistCallEventTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistCallEventTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistCallEventTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistCallEventTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistCallEventTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
