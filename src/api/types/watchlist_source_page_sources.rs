pub use crate::prelude::*;

/// Optional selectors for the unified, caller, Telegram, saved-list, and wallet watchlist source catalogs. Each selector controls pagination and literal, case-insensitive name search; omitting it, setting it to `null`, or providing an empty object uses default pagination and search without disabling that catalog.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistSourcePageSources {
    /// Cursor and search for the combined source catalog. It still loads when omitted, and covers callers plus the caller's own sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistSourcesPageSource>,
    /// Cursor and search for the public caller-source catalog. It still loads when you omit it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistSourcesPageSource>,
    /// Cursor and search for the caller's own saved-list catalog. It still loads when omitted. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistSourcesPageSource>,
    /// Cursor and search for the caller's own Telegram-source catalog. It still loads when omitted. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistSourcesPageSource>,
    /// Cursor and search for the caller's own wallet-source catalog. It still loads when omitted. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistSourcesPageSource>,
}

impl WatchlistSourcePageSources {
    pub fn builder() -> WatchlistSourcePageSourcesBuilder {
        <WatchlistSourcePageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourcePageSourcesBuilder {
    all: Option<WatchlistSourcesPageSource>,
    callers: Option<WatchlistSourcesPageSource>,
    lists: Option<WatchlistSourcesPageSource>,
    tg: Option<WatchlistSourcesPageSource>,
    wallets: Option<WatchlistSourcesPageSource>,
}

impl WatchlistSourcePageSourcesBuilder {
    pub fn all(mut self, value: WatchlistSourcesPageSource) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistSourcesPageSource) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistSourcesPageSource) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistSourcesPageSource) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistSourcesPageSource) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourcePageSources`].
    pub fn build(self) -> Result<WatchlistSourcePageSources, BuildError> {
        Ok(WatchlistSourcePageSources {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
