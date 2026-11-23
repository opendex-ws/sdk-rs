pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WatchlistListTriggerSource {
    WatchlistListTriggerSourceZero(WatchlistListTriggerSourceZero),

    WatchlistListTriggerSourceId(WatchlistListTriggerSourceId),

    WatchlistListTriggerSourceTwo(WatchlistListTriggerSourceTwo),

    WatchlistListTriggerSourceThree(WatchlistListTriggerSourceThree),

    WatchlistListTriggerSourceFour(WatchlistListTriggerSourceFour),
}

impl WatchlistListTriggerSource {
    pub fn is_watchlist_list_trigger_source_zero(&self) -> bool {
        matches!(self, Self::WatchlistListTriggerSourceZero(_))
    }

    pub fn is_watchlist_list_trigger_source_id(&self) -> bool {
        matches!(self, Self::WatchlistListTriggerSourceId(_))
    }

    pub fn is_watchlist_list_trigger_source_two(&self) -> bool {
        matches!(self, Self::WatchlistListTriggerSourceTwo(_))
    }

    pub fn is_watchlist_list_trigger_source_three(&self) -> bool {
        matches!(self, Self::WatchlistListTriggerSourceThree(_))
    }

    pub fn is_watchlist_list_trigger_source_four(&self) -> bool {
        matches!(self, Self::WatchlistListTriggerSourceFour(_))
    }

    pub fn as_watchlist_list_trigger_source_zero(&self) -> Option<&WatchlistListTriggerSourceZero> {
        match self {
            Self::WatchlistListTriggerSourceZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_list_trigger_source_zero(self) -> Option<WatchlistListTriggerSourceZero> {
        match self {
            Self::WatchlistListTriggerSourceZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_list_trigger_source_id(&self) -> Option<&WatchlistListTriggerSourceId> {
        match self {
            Self::WatchlistListTriggerSourceId(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_list_trigger_source_id(self) -> Option<WatchlistListTriggerSourceId> {
        match self {
            Self::WatchlistListTriggerSourceId(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_list_trigger_source_two(&self) -> Option<&WatchlistListTriggerSourceTwo> {
        match self {
            Self::WatchlistListTriggerSourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_list_trigger_source_two(self) -> Option<WatchlistListTriggerSourceTwo> {
        match self {
            Self::WatchlistListTriggerSourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_list_trigger_source_three(
        &self,
    ) -> Option<&WatchlistListTriggerSourceThree> {
        match self {
            Self::WatchlistListTriggerSourceThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_list_trigger_source_three(
        self,
    ) -> Option<WatchlistListTriggerSourceThree> {
        match self {
            Self::WatchlistListTriggerSourceThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_list_trigger_source_four(&self) -> Option<&WatchlistListTriggerSourceFour> {
        match self {
            Self::WatchlistListTriggerSourceFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_list_trigger_source_four(self) -> Option<WatchlistListTriggerSourceFour> {
        match self {
            Self::WatchlistListTriggerSourceFour(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WatchlistListTriggerSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WatchlistListTriggerSourceZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistListTriggerSourceId(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistListTriggerSourceTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistListTriggerSourceThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistListTriggerSourceFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
