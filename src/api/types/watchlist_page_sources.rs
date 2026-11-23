pub use crate::prelude::*;

/// Optional parameters for the watchlist feed, source catalogs, rankings, and Telegram sections. Feed, source-catalog, and ranking entries use default queries when omitted or `null`; Telegram chat catalogs are requested only when an object with a `chatId` is provided.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistPageSources {
    /// Feed queries for the `all`, `callers`, `tg`, `lists`, and `wallets` views. Each still loads when omitted. The last three need authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<WatchlistFeedPageSources>,
    /// Ranking queries for the `all`, `callers`, `tg`, `lists`, and `wallets` families. Each still loads when omitted. The last three need authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranking: Option<WatchlistRankingPageSources>,
    /// Cursor and search for the `all`, `callers`, `tg`, `lists`, and `wallets` catalogs. Each still loads when omitted. The last three need authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<WatchlistSourcePageSources>,
    /// Chat whose senders to list. Omit it to skip the catalog. The caller needs Telegram connected, or the whole page request fails.
    #[serde(rename = "tgChatSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_senders: Option<TgChatCatalogPageSource>,
    /// Chat whose forum topics to list. Omit it to skip the catalog. The caller needs Telegram connected, or the whole page request fails.
    #[serde(rename = "tgChatTopics")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_topics: Option<TgChatCatalogPageSource>,
    /// Empty marker. The chat list still loads when you omit it, and is `null` for unauthenticated callers.
    #[serde(rename = "tgChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chats: Option<FixedPageSource>,
    /// Empty marker. The status still loads when you omit it, and is `null` for unauthenticated callers.
    #[serde(rename = "tgLoginStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_login_status: Option<FixedPageSource>,
}

impl WatchlistPageSources {
    pub fn builder() -> WatchlistPageSourcesBuilder {
        <WatchlistPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistPageSourcesBuilder {
    feed: Option<WatchlistFeedPageSources>,
    ranking: Option<WatchlistRankingPageSources>,
    sources: Option<WatchlistSourcePageSources>,
    tg_chat_senders: Option<TgChatCatalogPageSource>,
    tg_chat_topics: Option<TgChatCatalogPageSource>,
    tg_chats: Option<FixedPageSource>,
    tg_login_status: Option<FixedPageSource>,
}

impl WatchlistPageSourcesBuilder {
    pub fn feed(mut self, value: WatchlistFeedPageSources) -> Self {
        self.feed = Some(value);
        self
    }

    pub fn ranking(mut self, value: WatchlistRankingPageSources) -> Self {
        self.ranking = Some(value);
        self
    }

    pub fn sources(mut self, value: WatchlistSourcePageSources) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn tg_chat_senders(mut self, value: TgChatCatalogPageSource) -> Self {
        self.tg_chat_senders = Some(value);
        self
    }

    pub fn tg_chat_topics(mut self, value: TgChatCatalogPageSource) -> Self {
        self.tg_chat_topics = Some(value);
        self
    }

    pub fn tg_chats(mut self, value: FixedPageSource) -> Self {
        self.tg_chats = Some(value);
        self
    }

    pub fn tg_login_status(mut self, value: FixedPageSource) -> Self {
        self.tg_login_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistPageSources`].
    pub fn build(self) -> Result<WatchlistPageSources, BuildError> {
        Ok(WatchlistPageSources {
            feed: self.feed,
            ranking: self.ranking,
            sources: self.sources,
            tg_chat_senders: self.tg_chat_senders,
            tg_chat_topics: self.tg_chat_topics,
            tg_chats: self.tg_chats,
            tg_login_status: self.tg_login_status,
        })
    }
}
