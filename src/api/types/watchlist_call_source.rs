pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WatchlistCallSource {
    WatchlistCallSourceZero(WatchlistCallSourceZero),

    WatchlistCallSourceId(WatchlistCallSourceId),

    WatchlistCallSourceTwo(WatchlistCallSourceTwo),

    WatchlistCallSourceThree(WatchlistCallSourceThree),

    WatchlistCallSourceFour(WatchlistCallSourceFour),
}

impl WatchlistCallSource {
    pub fn is_watchlist_call_source_zero(&self) -> bool {
        matches!(self, Self::WatchlistCallSourceZero(_))
    }

    pub fn is_watchlist_call_source_id(&self) -> bool {
        matches!(self, Self::WatchlistCallSourceId(_))
    }

    pub fn is_watchlist_call_source_two(&self) -> bool {
        matches!(self, Self::WatchlistCallSourceTwo(_))
    }

    pub fn is_watchlist_call_source_three(&self) -> bool {
        matches!(self, Self::WatchlistCallSourceThree(_))
    }

    pub fn is_watchlist_call_source_four(&self) -> bool {
        matches!(self, Self::WatchlistCallSourceFour(_))
    }

    pub fn as_watchlist_call_source_zero(&self) -> Option<&WatchlistCallSourceZero> {
        match self {
            Self::WatchlistCallSourceZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_call_source_zero(self) -> Option<WatchlistCallSourceZero> {
        match self {
            Self::WatchlistCallSourceZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_call_source_id(&self) -> Option<&WatchlistCallSourceId> {
        match self {
            Self::WatchlistCallSourceId(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_call_source_id(self) -> Option<WatchlistCallSourceId> {
        match self {
            Self::WatchlistCallSourceId(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_call_source_two(&self) -> Option<&WatchlistCallSourceTwo> {
        match self {
            Self::WatchlistCallSourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_call_source_two(self) -> Option<WatchlistCallSourceTwo> {
        match self {
            Self::WatchlistCallSourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_call_source_three(&self) -> Option<&WatchlistCallSourceThree> {
        match self {
            Self::WatchlistCallSourceThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_call_source_three(self) -> Option<WatchlistCallSourceThree> {
        match self {
            Self::WatchlistCallSourceThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_call_source_four(&self) -> Option<&WatchlistCallSourceFour> {
        match self {
            Self::WatchlistCallSourceFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_call_source_four(self) -> Option<WatchlistCallSourceFour> {
        match self {
            Self::WatchlistCallSourceFour(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WatchlistCallSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WatchlistCallSourceZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistCallSourceId(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistCallSourceTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistCallSourceThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistCallSourceFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
