pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WatchlistSourceItem {
    WatchlistSourceItemZero(WatchlistSourceItemZero),

    WatchlistSourceItemOne(WatchlistSourceItemOne),

    WatchlistSourceItemTwo(WatchlistSourceItemTwo),

    WatchlistSourceItemSourceDetails(WatchlistSourceItemSourceDetails),

    WatchlistSourceItemFour(WatchlistSourceItemFour),

    WatchlistSourceItemFive(WatchlistSourceItemFive),
}

impl WatchlistSourceItem {
    pub fn is_watchlist_source_item_zero(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemZero(_))
    }

    pub fn is_watchlist_source_item_one(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemOne(_))
    }

    pub fn is_watchlist_source_item_two(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemTwo(_))
    }

    pub fn is_watchlist_source_item_source_details(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemSourceDetails(_))
    }

    pub fn is_watchlist_source_item_four(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemFour(_))
    }

    pub fn is_watchlist_source_item_five(&self) -> bool {
        matches!(self, Self::WatchlistSourceItemFive(_))
    }

    pub fn as_watchlist_source_item_zero(&self) -> Option<&WatchlistSourceItemZero> {
        match self {
            Self::WatchlistSourceItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_zero(self) -> Option<WatchlistSourceItemZero> {
        match self {
            Self::WatchlistSourceItemZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_item_one(&self) -> Option<&WatchlistSourceItemOne> {
        match self {
            Self::WatchlistSourceItemOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_one(self) -> Option<WatchlistSourceItemOne> {
        match self {
            Self::WatchlistSourceItemOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_item_two(&self) -> Option<&WatchlistSourceItemTwo> {
        match self {
            Self::WatchlistSourceItemTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_two(self) -> Option<WatchlistSourceItemTwo> {
        match self {
            Self::WatchlistSourceItemTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_item_source_details(
        &self,
    ) -> Option<&WatchlistSourceItemSourceDetails> {
        match self {
            Self::WatchlistSourceItemSourceDetails(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_source_details(
        self,
    ) -> Option<WatchlistSourceItemSourceDetails> {
        match self {
            Self::WatchlistSourceItemSourceDetails(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_item_four(&self) -> Option<&WatchlistSourceItemFour> {
        match self {
            Self::WatchlistSourceItemFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_four(self) -> Option<WatchlistSourceItemFour> {
        match self {
            Self::WatchlistSourceItemFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_item_five(&self) -> Option<&WatchlistSourceItemFive> {
        match self {
            Self::WatchlistSourceItemFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_item_five(self) -> Option<WatchlistSourceItemFive> {
        match self {
            Self::WatchlistSourceItemFive(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WatchlistSourceItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WatchlistSourceItemZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceItemOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceItemTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceItemSourceDetails(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceItemFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceItemFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
