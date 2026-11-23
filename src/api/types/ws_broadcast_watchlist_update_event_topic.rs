pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsBroadcastWatchlistUpdateEventTopic {
    WsBroadcastWatchlistUpdateEventTopicZero(WsBroadcastWatchlistUpdateEventTopicZero),

    WsBroadcastWatchlistUpdateEventTopicOne(WsBroadcastWatchlistUpdateEventTopicOne),

    WsBroadcastWatchlistUpdateEventTopicThree(WsBroadcastWatchlistUpdateEventTopicThree),

    WsBroadcastWatchlistUpdateEventTopicFive(WsBroadcastWatchlistUpdateEventTopicFive),

    WsBroadcastWatchlistUpdateEventTopicSeven(WsBroadcastWatchlistUpdateEventTopicSeven),

    String(String),
}

impl WsBroadcastWatchlistUpdateEventTopic {
    pub fn is_ws_broadcast_watchlist_update_event_topic_zero(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEventTopicZero(_))
    }

    pub fn is_ws_broadcast_watchlist_update_event_topic_one(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEventTopicOne(_))
    }

    pub fn is_ws_broadcast_watchlist_update_event_topic_three(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEventTopicThree(_))
    }

    pub fn is_ws_broadcast_watchlist_update_event_topic_five(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEventTopicFive(_))
    }

    pub fn is_ws_broadcast_watchlist_update_event_topic_seven(&self) -> bool {
        matches!(self, Self::WsBroadcastWatchlistUpdateEventTopicSeven(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_ws_broadcast_watchlist_update_event_topic_zero(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event_topic_zero(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEventTopicZero> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_update_event_topic_one(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event_topic_one(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEventTopicOne> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_update_event_topic_three(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event_topic_three(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEventTopicThree> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_update_event_topic_five(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event_topic_five(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEventTopicFive> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_watchlist_update_event_topic_seven(
        &self,
    ) -> Option<&WsBroadcastWatchlistUpdateEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicSeven(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_watchlist_update_event_topic_seven(
        self,
    ) -> Option<WsBroadcastWatchlistUpdateEventTopicSeven> {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicSeven(value) => Some(value),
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

impl fmt::Display for WsBroadcastWatchlistUpdateEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsBroadcastWatchlistUpdateEventTopicZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistUpdateEventTopicOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistUpdateEventTopicThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistUpdateEventTopicFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastWatchlistUpdateEventTopicSeven(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(f, "{}", value),
        }
    }
}
