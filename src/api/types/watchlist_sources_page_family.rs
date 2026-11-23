pub use crate::prelude::*;

/// Groups the `all`, `callers`, `tg`, `lists`, and `wallets` watchlist source catalogs. Each catalog may be paginated and may be `null` or absent when unavailable.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistSourcesPageFamily {
    /// Every source the caller can see: public callers, plus their own Telegram, list, and wallet sources when authenticated. `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistSourcesResponse>,
    /// Public caller sources, cursor-paginated and optionally filtered by name. `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistSourcesResponse>,
    /// The caller's own saved lists, cursor-paginated and optionally filtered by name. `null` when unauthenticated or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistSourcesResponse>,
    /// The caller's own Telegram sources, cursor-paginated and optionally filtered by name. `null` when unauthenticated or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistSourcesResponse>,
    /// The caller's own tracked wallets, cursor-paginated and optionally filtered by name. `null` when unauthenticated or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistSourcesResponse>,
}

impl WatchlistSourcesPageFamily {
    pub fn builder() -> WatchlistSourcesPageFamilyBuilder {
        <WatchlistSourcesPageFamilyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourcesPageFamilyBuilder {
    all: Option<WatchlistSourcesResponse>,
    callers: Option<WatchlistSourcesResponse>,
    lists: Option<WatchlistSourcesResponse>,
    tg: Option<WatchlistSourcesResponse>,
    wallets: Option<WatchlistSourcesResponse>,
}

impl WatchlistSourcesPageFamilyBuilder {
    pub fn all(mut self, value: WatchlistSourcesResponse) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistSourcesResponse) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistSourcesResponse) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistSourcesResponse) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistSourcesResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourcesPageFamily`].
    pub fn build(self) -> Result<WatchlistSourcesPageFamily, BuildError> {
        Ok(WatchlistSourcesPageFamily {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
