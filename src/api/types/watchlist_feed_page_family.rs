pub use crate::prelude::*;

/// Watchlist feed pages grouped by source family. Each populated property contains a paginated feed; a property is `null` when its subrequest is unavailable.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistFeedPageFamily {
    /// Combined paginated feed across the visible caller, Telegram, list, and wallet sources. Unauthenticated requests contain caller items only. Null indicates that this subrequest was unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistFeedResponse>,
    /// Paginated feed of items attributed to public caller sources. Null indicates that this subrequest was unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistFeedResponse>,
    /// Paginated feed of items attributed to the authenticated user's list sources. Null is returned for unauthenticated requests or when this subrequest is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistFeedResponse>,
    /// Paginated feed of items attributed to the authenticated user's Telegram sources. Null is returned for unauthenticated requests or when this subrequest is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistFeedResponse>,
    /// Paginated feed of items attributed to the authenticated user's wallet sources. Null is returned for unauthenticated requests or when this subrequest is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistFeedResponse>,
}

impl WatchlistFeedPageFamily {
    pub fn builder() -> WatchlistFeedPageFamilyBuilder {
        <WatchlistFeedPageFamilyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistFeedPageFamilyBuilder {
    all: Option<WatchlistFeedResponse>,
    callers: Option<WatchlistFeedResponse>,
    lists: Option<WatchlistFeedResponse>,
    tg: Option<WatchlistFeedResponse>,
    wallets: Option<WatchlistFeedResponse>,
}

impl WatchlistFeedPageFamilyBuilder {
    pub fn all(mut self, value: WatchlistFeedResponse) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistFeedResponse) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistFeedResponse) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistFeedResponse) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistFeedResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistFeedPageFamily`].
    pub fn build(self) -> Result<WatchlistFeedPageFamily, BuildError> {
        Ok(WatchlistFeedPageFamily {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
