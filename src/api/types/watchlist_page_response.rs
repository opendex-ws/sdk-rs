pub use crate::prelude::*;

/// Initial watchlist snapshot containing feed, source catalogs, rankings, and optional Telegram session, managed-chat, sender, and topic data for the requested caller views.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistPageResponse {
    /// Feeds for `all`, `callers`, `tg`, `lists`, and `wallets`. The last three are `null` without authentication; any family is `null` when it fails.
    pub feed: WatchlistFeedPageFamily,
    /// Sections that failed to load, and whether retrying may help. A failed section is `null` while the rest still works.
    pub meta: PageMeta,
    /// Rankings for `all`, `callers`, `tg`, `lists`, and `wallets`. The last three are `null` without authentication; any family is `null` when it fails.
    pub ranking: WatchlistRankingPageFamily,
    /// Source catalogs for `all`, `callers`, `tg`, `lists`, and `wallets`. The last three are `null` without authentication; any catalog is `null` when it fails.
    pub sources: WatchlistSourcesPageFamily,
    /// Every sender in the selected Telegram chat. `null` when no chat was requested or the list cannot be read.
    #[serde(rename = "tgChatSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_senders: Option<TgSendersResponse>,
    /// Every forum topic in the selected Telegram chat. `null` when no chat was requested or the list cannot be read.
    #[serde(rename = "tgChatTopics")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_topics: Option<TgTopicsResponse>,
    /// Managed Telegram chats available to the authenticated caller. `null` means the chat inventory was not returned, including for unauthenticated requests or an unavailable Telegram service.
    #[serde(rename = "tgChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chats: Option<Vec<TgManagedChat>>,
    /// Whether the caller has a working Telegram session. `null` for unauthenticated callers or when the status cannot be read.
    #[serde(rename = "tgLoginStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_login_status: Option<TgLoginStatusResponse>,
}

impl WatchlistPageResponse {
    pub fn builder() -> WatchlistPageResponseBuilder {
        <WatchlistPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistPageResponseBuilder {
    feed: Option<WatchlistFeedPageFamily>,
    meta: Option<PageMeta>,
    ranking: Option<WatchlistRankingPageFamily>,
    sources: Option<WatchlistSourcesPageFamily>,
    tg_chat_senders: Option<TgSendersResponse>,
    tg_chat_topics: Option<TgTopicsResponse>,
    tg_chats: Option<Vec<TgManagedChat>>,
    tg_login_status: Option<TgLoginStatusResponse>,
}

impl WatchlistPageResponseBuilder {
    pub fn feed(mut self, value: WatchlistFeedPageFamily) -> Self {
        self.feed = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn ranking(mut self, value: WatchlistRankingPageFamily) -> Self {
        self.ranking = Some(value);
        self
    }

    pub fn sources(mut self, value: WatchlistSourcesPageFamily) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn tg_chat_senders(mut self, value: TgSendersResponse) -> Self {
        self.tg_chat_senders = Some(value);
        self
    }

    pub fn tg_chat_topics(mut self, value: TgTopicsResponse) -> Self {
        self.tg_chat_topics = Some(value);
        self
    }

    pub fn tg_chats(mut self, value: Vec<TgManagedChat>) -> Self {
        self.tg_chats = Some(value);
        self
    }

    pub fn tg_login_status(mut self, value: TgLoginStatusResponse) -> Self {
        self.tg_login_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`feed`](WatchlistPageResponseBuilder::feed)
    /// - [`meta`](WatchlistPageResponseBuilder::meta)
    /// - [`ranking`](WatchlistPageResponseBuilder::ranking)
    /// - [`sources`](WatchlistPageResponseBuilder::sources)
    pub fn build(self) -> Result<WatchlistPageResponse, BuildError> {
        Ok(WatchlistPageResponse {
            feed: self.feed.ok_or_else(|| BuildError::missing_field("feed"))?,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            ranking: self
                .ranking
                .ok_or_else(|| BuildError::missing_field("ranking"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            tg_chat_senders: self.tg_chat_senders,
            tg_chat_topics: self.tg_chat_topics,
            tg_chats: self.tg_chats,
            tg_login_status: self.tg_login_status,
        })
    }
}
