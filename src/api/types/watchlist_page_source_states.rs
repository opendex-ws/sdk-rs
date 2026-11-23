pub use crate::prelude::*;

/// Describes the resolved source subscriptions for a watchlist page, including feed, source-catalog, ranking, and Telegram sources.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistPageSourceStates {
    /// Resolved source descriptors for the watchlist feed families: all, callers, tg, lists, and wallets. The property is omitted or `null` when no feed descriptor is resolved; check `sourceFailures` for individual source failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<PageFamilySourceStates>,
    /// Resolved source descriptors for the watchlist ranking families: all, callers, tg, lists, and wallets. The property is omitted or `null` when no ranking descriptor is resolved; check `sourceFailures` for individual source failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranking: Option<PageFamilySourceStates>,
    /// Resolved source descriptors for the watchlist source-catalog families: all, callers, tg, lists, and wallets. The property is omitted or `null` when no source-catalog descriptor is resolved; check `sourceFailures` for individual source failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<PageFamilySourceStates>,
    /// Descriptor for the selected Telegram chat’s sender catalog. Omitted or `null` when no chat is selected or the source is unavailable; check sourceFailures.tgChatSenders for the failure reason. Unauthorized failures are non-retryable, while timeout and dependency-unavailable failures are retryable.
    #[serde(rename = "tgChatSenders")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_senders: Option<PageSourceDescriptor>,
    /// Descriptor for the selected Telegram chat’s topic catalog. Omitted or `null` when no chat is selected or the source is unavailable; check sourceFailures.tgChatTopics for the failure reason. Unauthorized failures are non-retryable, while timeout and dependency-unavailable failures are retryable.
    #[serde(rename = "tgChatTopics")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chat_topics: Option<PageSourceDescriptor>,
    /// Resolved descriptor for the authenticated user’s Telegram chat-list subscription. Omitted or `null` when unauthenticated or activation fails; check sourceFailures.tgChats. Unauthorized failures are non-retryable, while activation timeouts and dependency failures are retryable.
    #[serde(rename = "tgChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_chats: Option<PageSourceDescriptor>,
    /// Resolved descriptor for the authenticated user’s Telegram login-status subscription. Omitted or `null` when unauthenticated or activation fails; check sourceFailures.tgLoginStatus. Unauthorized failures are non-retryable, while activation timeouts and dependency failures are retryable.
    #[serde(rename = "tgLoginStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_login_status: Option<PageSourceDescriptor>,
}

impl WatchlistPageSourceStates {
    pub fn builder() -> WatchlistPageSourceStatesBuilder {
        <WatchlistPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistPageSourceStatesBuilder {
    feed: Option<PageFamilySourceStates>,
    ranking: Option<PageFamilySourceStates>,
    sources: Option<PageFamilySourceStates>,
    tg_chat_senders: Option<PageSourceDescriptor>,
    tg_chat_topics: Option<PageSourceDescriptor>,
    tg_chats: Option<PageSourceDescriptor>,
    tg_login_status: Option<PageSourceDescriptor>,
}

impl WatchlistPageSourceStatesBuilder {
    pub fn feed(mut self, value: PageFamilySourceStates) -> Self {
        self.feed = Some(value);
        self
    }

    pub fn ranking(mut self, value: PageFamilySourceStates) -> Self {
        self.ranking = Some(value);
        self
    }

    pub fn sources(mut self, value: PageFamilySourceStates) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn tg_chat_senders(mut self, value: PageSourceDescriptor) -> Self {
        self.tg_chat_senders = Some(value);
        self
    }

    pub fn tg_chat_topics(mut self, value: PageSourceDescriptor) -> Self {
        self.tg_chat_topics = Some(value);
        self
    }

    pub fn tg_chats(mut self, value: PageSourceDescriptor) -> Self {
        self.tg_chats = Some(value);
        self
    }

    pub fn tg_login_status(mut self, value: PageSourceDescriptor) -> Self {
        self.tg_login_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistPageSourceStates`].
    pub fn build(self) -> Result<WatchlistPageSourceStates, BuildError> {
        Ok(WatchlistPageSourceStates {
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
