pub use crate::prelude::*;

/// Query configuration for each watchlist ranking source. The `all`, `callers`, `tg`, `lists`, and `wallets` properties select queries for their respective source families; omitted or `null` properties use that family's default query.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingPageSources {
    /// Ranking query across every family the caller can see. It still loads when omitted, using a 30-day `performanceScore` ranking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<WatchlistRankingQuery>,
    /// Ranking query for public caller sources. It still loads when omitted, using a 30-day `performanceScore` ranking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<WatchlistRankingQuery>,
    /// Ranking query for the caller's own saved lists. It still loads when omitted, using a 30-day `performanceScore` ranking. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<WatchlistRankingQuery>,
    /// Ranking query for the caller's own Telegram sources. It still loads when omitted, using a 30-day `performanceScore` ranking. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<WatchlistRankingQuery>,
    /// Ranking query for the caller's own tracked wallets. It still loads when omitted, using a 30-day `performanceScore` ranking. Needs authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WatchlistRankingQuery>,
}

impl WatchlistRankingPageSources {
    pub fn builder() -> WatchlistRankingPageSourcesBuilder {
        <WatchlistRankingPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingPageSourcesBuilder {
    all: Option<WatchlistRankingQuery>,
    callers: Option<WatchlistRankingQuery>,
    lists: Option<WatchlistRankingQuery>,
    tg: Option<WatchlistRankingQuery>,
    wallets: Option<WatchlistRankingQuery>,
}

impl WatchlistRankingPageSourcesBuilder {
    pub fn all(mut self, value: WatchlistRankingQuery) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: WatchlistRankingQuery) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: WatchlistRankingQuery) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: WatchlistRankingQuery) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: WatchlistRankingQuery) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankingPageSources`].
    pub fn build(self) -> Result<WatchlistRankingPageSources, BuildError> {
        Ok(WatchlistRankingPageSources {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
