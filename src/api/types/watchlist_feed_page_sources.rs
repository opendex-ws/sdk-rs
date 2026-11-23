pub use crate::prelude::*;

/// Filters and pagination cursors for each watchlist page feed source. Each property accepts a WatchlistFeedQuery; `null` or omission uses that source’s default query.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistFeedPageSources {
    /// Filters and cursor for the combined feed. It still loads when omitted. Unauthenticated callers see caller rows only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistFeedQuery>,
    /// Filters and pagination cursor for the public caller-source watchlist feed. Null or omission uses the default query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistFeedQuery>,
    /// Filters and pagination cursor for the saved-list watchlist feed. Null or omission uses the default query. This feed requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistFeedQuery>,
    /// Filters and pagination cursor for the Telegram-source watchlist feed. Null or omission uses the default query. This feed requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistFeedQuery>,
    /// Filters and pagination cursor for the wallet-source watchlist feed. Null or omission uses the default query. This feed requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistFeedQuery>,
}

impl WatchlistFeedPageSources {
    pub fn builder() -> WatchlistFeedPageSourcesBuilder {
        <WatchlistFeedPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistFeedPageSourcesBuilder {
    all: Option<WatchlistFeedQuery>,
    callers: Option<WatchlistFeedQuery>,
    lists: Option<WatchlistFeedQuery>,
    tg: Option<WatchlistFeedQuery>,
    wallets: Option<WatchlistFeedQuery>,
}

impl WatchlistFeedPageSourcesBuilder {
    pub fn all(mut self, value: WatchlistFeedQuery) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistFeedQuery) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistFeedQuery) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistFeedQuery) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistFeedQuery) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistFeedPageSources`].
    pub fn build(self) -> Result<WatchlistFeedPageSources, BuildError> {
        Ok(WatchlistFeedPageSources {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
