pub use crate::prelude::*;

/// Groups watchlist ranking pages by source scope: all visible sources, callers, Telegram sources, saved lists, and wallets. A property is `null` when that ranking is unavailable, including when authentication is required or its sub-request fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingPageFamily {
    /// Rankings across every family the caller can see. Unauthenticated callers see public callers only. `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistRankingResponse>,
    /// Rankings for public caller sources, available without authentication. `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistRankingResponse>,
    /// Paginated ranking results for saved-list sources. This field is `null` for unauthenticated requests or when the list ranking is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistRankingResponse>,
    /// Paginated ranking results for the authenticated user's Telegram watchlist sources. This field is `null` for unauthenticated requests or when the Telegram ranking is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistRankingResponse>,
    /// Rankings for the caller's own tracked wallets. `null` when unauthenticated or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistRankingResponse>,
}

impl WatchlistRankingPageFamily {
    pub fn builder() -> WatchlistRankingPageFamilyBuilder {
        <WatchlistRankingPageFamilyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingPageFamilyBuilder {
    all: Option<WatchlistRankingResponse>,
    callers: Option<WatchlistRankingResponse>,
    lists: Option<WatchlistRankingResponse>,
    tg: Option<WatchlistRankingResponse>,
    wallets: Option<WatchlistRankingResponse>,
}

impl WatchlistRankingPageFamilyBuilder {
    pub fn all(mut self, value: WatchlistRankingResponse) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistRankingResponse) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistRankingResponse) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistRankingResponse) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistRankingResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankingPageFamily`].
    pub fn build(self) -> Result<WatchlistRankingPageFamily, BuildError> {
        Ok(WatchlistRankingPageFamily {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
