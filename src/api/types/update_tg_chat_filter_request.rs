pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTgChatFilterRequest {
    /// Whether administrator messages skip the sender and users checks. They still face the bot, reply, and forwarded checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin: Option<bool>,
    /// Whether bot messages pass. This decides them alone, before the sender, users, pinned, and administrator checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    /// Whether forwarded messages pass. Set `false` and they are rejected before every other check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarded: Option<bool>,
    /// Whether pinned messages skip the sender and users checks. They still face the bot, reply, and forwarded checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// Whether reply messages pass. Set `false` and they are rejected before every other check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<bool>,
    /// Replaces the sender restriction. An empty array clears it, so `users` decides instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senders: Option<Vec<TgSenderEntry>>,
    /// Replaces the topic restriction. An empty array clears it. A message with no topic ID always passes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TgTopicEntry>>,
    /// Whether ordinary user messages pass. Used only while no sender list is configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<bool>,
}

impl UpdateTgChatFilterRequest {
    pub fn builder() -> UpdateTgChatFilterRequestBuilder {
        <UpdateTgChatFilterRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTgChatFilterRequestBuilder {
    admin: Option<bool>,
    bot: Option<bool>,
    forwarded: Option<bool>,
    pinned: Option<bool>,
    reply: Option<bool>,
    senders: Option<Vec<TgSenderEntry>>,
    topics: Option<Vec<TgTopicEntry>>,
    users: Option<bool>,
}

impl UpdateTgChatFilterRequestBuilder {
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

    /// Consumes the builder and constructs a [`UpdateTgChatFilterRequest`].
    pub fn build(self) -> Result<UpdateTgChatFilterRequest, BuildError> {
        Ok(UpdateTgChatFilterRequest {
            admin: self.admin,
            bot: self.bot,
            forwarded: self.forwarded,
            pinned: self.pinned,
            reply: self.reply,
            senders: self.senders,
            topics: self.topics,
            users: self.users,
        })
    }
}

