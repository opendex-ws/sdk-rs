pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WatchlistSourceIdentity {
    WatchlistSourceIdentityZero(WatchlistSourceIdentityZero),

    WatchlistSourceIdentityOne(WatchlistSourceIdentityOne),

    WatchlistSourceIdentityTwo(WatchlistSourceIdentityTwo),

    WatchlistSourceIdentityThree(WatchlistSourceIdentityThree),

    WatchlistSourceIdentityFour(WatchlistSourceIdentityFour),

    WatchlistSourceIdentityFive(WatchlistSourceIdentityFive),
}

impl WatchlistSourceIdentity {
    pub fn is_watchlist_source_identity_zero(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityZero(_))
    }

    pub fn is_watchlist_source_identity_one(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityOne(_))
    }

    pub fn is_watchlist_source_identity_two(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityTwo(_))
    }

    pub fn is_watchlist_source_identity_three(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityThree(_))
    }

    pub fn is_watchlist_source_identity_four(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityFour(_))
    }

    pub fn is_watchlist_source_identity_five(&self) -> bool {
        matches!(self, Self::WatchlistSourceIdentityFive(_))
    }

    pub fn as_watchlist_source_identity_zero(&self) -> Option<&WatchlistSourceIdentityZero> {
        match self {
            Self::WatchlistSourceIdentityZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_zero(self) -> Option<WatchlistSourceIdentityZero> {
        match self {
            Self::WatchlistSourceIdentityZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_identity_one(&self) -> Option<&WatchlistSourceIdentityOne> {
        match self {
            Self::WatchlistSourceIdentityOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_one(self) -> Option<WatchlistSourceIdentityOne> {
        match self {
            Self::WatchlistSourceIdentityOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_identity_two(&self) -> Option<&WatchlistSourceIdentityTwo> {
        match self {
            Self::WatchlistSourceIdentityTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_two(self) -> Option<WatchlistSourceIdentityTwo> {
        match self {
            Self::WatchlistSourceIdentityTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_identity_three(&self) -> Option<&WatchlistSourceIdentityThree> {
        match self {
            Self::WatchlistSourceIdentityThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_three(self) -> Option<WatchlistSourceIdentityThree> {
        match self {
            Self::WatchlistSourceIdentityThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_identity_four(&self) -> Option<&WatchlistSourceIdentityFour> {
        match self {
            Self::WatchlistSourceIdentityFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_four(self) -> Option<WatchlistSourceIdentityFour> {
        match self {
            Self::WatchlistSourceIdentityFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_source_identity_five(&self) -> Option<&WatchlistSourceIdentityFive> {
        match self {
            Self::WatchlistSourceIdentityFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_source_identity_five(self) -> Option<WatchlistSourceIdentityFive> {
        match self {
            Self::WatchlistSourceIdentityFive(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WatchlistSourceIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WatchlistSourceIdentityZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceIdentityOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceIdentityTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceIdentityThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceIdentityFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistSourceIdentityFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
