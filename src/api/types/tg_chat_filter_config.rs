pub use crate::prelude::*;

/// Message-selection settings for a tracked Telegram chat. The boolean flags select pinned, administrator, bot, regular-user, reply, and forwarded messages. Non-empty sender and topic lists restrict matching messages; empty lists impose no restriction.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgChatFilterConfig {
    /// Whether to include messages sent by chat administrators.
    pub admin: bool,
    /// Whether to include messages sent by bots.
    pub bot: bool,
    /// Whether to include forwarded messages.
    pub forwarded: bool,
    /// Whether to include messages pinned in the chat.
    pub pinned: bool,
    /// Whether to include messages that are replies to other messages.
    pub reply: bool,
    /// Senders whose messages pass. An empty list means no sender restriction.
    pub senders: Vec<TgSenderEntry>,
    /// Forum topics whose messages pass. An empty list means no topic restriction.
    pub topics: Vec<TgTopicEntry>,
    /// Whether to include messages sent by regular users when no sender restriction is configured.
    pub users: bool,
}

impl TgChatFilterConfig {
    pub fn builder() -> TgChatFilterConfigBuilder {
        <TgChatFilterConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgChatFilterConfigBuilder {
    admin: Option<bool>,
    bot: Option<bool>,
    forwarded: Option<bool>,
    pinned: Option<bool>,
    reply: Option<bool>,
    senders: Option<Vec<TgSenderEntry>>,
    topics: Option<Vec<TgTopicEntry>>,
    users: Option<bool>,
}

impl TgChatFilterConfigBuilder {
    pub fn admin(mut self, value: bool) -> Self {
        self.admin = Some(value);
        self
    }

    pub fn bot(mut self, value: bool) -> Self {
        self.bot = Some(value);
        self
    }

    pub fn forwarded(mut self, value: bool) -> Self {
        self.forwarded = Some(value);
        self
    }

    pub fn pinned(mut self, value: bool) -> Self {
        self.pinned = Some(value);
        self
    }

    pub fn reply(mut self, value: bool) -> Self {
        self.reply = Some(value);
        self
    }

    pub fn senders(mut self, value: Vec<TgSenderEntry>) -> Self {
        self.senders = Some(value);
        self
    }

    pub fn topics(mut self, value: Vec<TgTopicEntry>) -> Self {
        self.topics = Some(value);
        self
    }

    pub fn users(mut self, value: bool) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgChatFilterConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`admin`](TgChatFilterConfigBuilder::admin)
    /// - [`bot`](TgChatFilterConfigBuilder::bot)
    /// - [`forwarded`](TgChatFilterConfigBuilder::forwarded)
    /// - [`pinned`](TgChatFilterConfigBuilder::pinned)
    /// - [`reply`](TgChatFilterConfigBuilder::reply)
    /// - [`senders`](TgChatFilterConfigBuilder::senders)
    /// - [`topics`](TgChatFilterConfigBuilder::topics)
    /// - [`users`](TgChatFilterConfigBuilder::users)
    pub fn build(self) -> Result<TgChatFilterConfig, BuildError> {
        Ok(TgChatFilterConfig {
            admin: self
                .admin
                .ok_or_else(|| BuildError::missing_field("admin"))?,
            bot: self.bot.ok_or_else(|| BuildError::missing_field("bot"))?,
            forwarded: self
                .forwarded
                .ok_or_else(|| BuildError::missing_field("forwarded"))?,
            pinned: self
                .pinned
                .ok_or_else(|| BuildError::missing_field("pinned"))?,
            reply: self
                .reply
                .ok_or_else(|| BuildError::missing_field("reply"))?,
            senders: self
                .senders
                .ok_or_else(|| BuildError::missing_field("senders"))?,
            topics: self
                .topics
                .ok_or_else(|| BuildError::missing_field("topics"))?,
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
        })
    }
}
