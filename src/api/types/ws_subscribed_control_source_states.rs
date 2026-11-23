pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WsSubscribedControlSourceStates {
    TerminalPageSourceStates(TerminalPageSourceStates),

    ScannerPageSourceStates(ScannerPageSourceStates),

    SearchPageSourceStates(SearchPageSourceStates),

    MemepoolPageSourceStates(MemepoolPageSourceStates),

    WatchlistPageSourceStates(WatchlistPageSourceStates),

    TradingPageSourceStates(TradingPageSourceStates),

    BotsPageSourceStates(BotsPageSourceStates),

    UserPageSourceStates(UserPageSourceStates),

    WalletPageSourceStates(WalletPageSourceStates),
}

impl WsSubscribedControlSourceStates {
    pub fn is_terminal_page_source_states(&self) -> bool {
        matches!(self, Self::TerminalPageSourceStates(_))
    }

    pub fn is_scanner_page_source_states(&self) -> bool {
        matches!(self, Self::ScannerPageSourceStates(_))
    }

    pub fn is_search_page_source_states(&self) -> bool {
        matches!(self, Self::SearchPageSourceStates(_))
    }

    pub fn is_memepool_page_source_states(&self) -> bool {
        matches!(self, Self::MemepoolPageSourceStates(_))
    }

    pub fn is_watchlist_page_source_states(&self) -> bool {
        matches!(self, Self::WatchlistPageSourceStates(_))
    }

    pub fn is_trading_page_source_states(&self) -> bool {
        matches!(self, Self::TradingPageSourceStates(_))
    }

    pub fn is_bots_page_source_states(&self) -> bool {
        matches!(self, Self::BotsPageSourceStates(_))
    }

    pub fn is_user_page_source_states(&self) -> bool {
        matches!(self, Self::UserPageSourceStates(_))
    }

    pub fn is_wallet_page_source_states(&self) -> bool {
        matches!(self, Self::WalletPageSourceStates(_))
    }

    pub fn as_terminal_page_source_states(&self) -> Option<&TerminalPageSourceStates> {
        match self {
            Self::TerminalPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_terminal_page_source_states(self) -> Option<TerminalPageSourceStates> {
        match self {
            Self::TerminalPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_scanner_page_source_states(&self) -> Option<&ScannerPageSourceStates> {
        match self {
            Self::ScannerPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_scanner_page_source_states(self) -> Option<ScannerPageSourceStates> {
        match self {
            Self::ScannerPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_search_page_source_states(&self) -> Option<&SearchPageSourceStates> {
        match self {
            Self::SearchPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_search_page_source_states(self) -> Option<SearchPageSourceStates> {
        match self {
            Self::SearchPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_memepool_page_source_states(&self) -> Option<&MemepoolPageSourceStates> {
        match self {
            Self::MemepoolPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_memepool_page_source_states(self) -> Option<MemepoolPageSourceStates> {
        match self {
            Self::MemepoolPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_watchlist_page_source_states(&self) -> Option<&WatchlistPageSourceStates> {
        match self {
            Self::WatchlistPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_watchlist_page_source_states(self) -> Option<WatchlistPageSourceStates> {
        match self {
            Self::WatchlistPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_trading_page_source_states(&self) -> Option<&TradingPageSourceStates> {
        match self {
            Self::TradingPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_trading_page_source_states(self) -> Option<TradingPageSourceStates> {
        match self {
            Self::TradingPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bots_page_source_states(&self) -> Option<&BotsPageSourceStates> {
        match self {
            Self::BotsPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_bots_page_source_states(self) -> Option<BotsPageSourceStates> {
        match self {
            Self::BotsPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_user_page_source_states(&self) -> Option<&UserPageSourceStates> {
        match self {
            Self::UserPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_user_page_source_states(self) -> Option<UserPageSourceStates> {
        match self {
            Self::UserPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_wallet_page_source_states(&self) -> Option<&WalletPageSourceStates> {
        match self {
            Self::WalletPageSourceStates(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_wallet_page_source_states(self) -> Option<WalletPageSourceStates> {
        match self {
            Self::WalletPageSourceStates(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsSubscribedControlSourceStates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TerminalPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ScannerPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::SearchPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::MemepoolPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WatchlistPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TradingPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BotsPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::UserPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WalletPageSourceStates(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
