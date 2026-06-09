pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TelegramChatFilter {
    #[serde(default)]
    pub admin: bool,
    #[serde(default)]
    pub bot: bool,
    /// The filter identifier. Use this value in `sources.telegramConnections` when creating a user list via `POST /v2/user-list`,
    /// or as `identifier` with `type: TELEGRAM_CONNECTION` when creating an autobuy bot via `POST /v2/autobuy`.
    #[serde(rename = "filterId")]
    #[serde(default)]
    pub filter_id: String,
    #[serde(default)]
    pub forwarded: bool,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub reply: bool,
    #[serde(default)]
    pub senders: Vec<TelegramSender>,
    #[serde(default)]
    pub users: bool,
}

impl TelegramChatFilter {
    pub fn builder() -> TelegramChatFilterBuilder {
        <TelegramChatFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TelegramChatFilterBuilder {
    admin: Option<bool>,
    bot: Option<bool>,
    filter_id: Option<String>,
    forwarded: Option<bool>,
    is_active: Option<bool>,
    pinned: Option<bool>,
    reply: Option<bool>,
    senders: Option<Vec<TelegramSender>>,
    users: Option<bool>,
}

impl TelegramChatFilterBuilder {
    pub fn admin(mut self, value: bool) -> Self {
        self.admin = Some(value);
        self
    }

    pub fn bot(mut self, value: bool) -> Self {
        self.bot = Some(value);
        self
    }

    pub fn filter_id(mut self, value: impl Into<String>) -> Self {
        self.filter_id = Some(value.into());
        self
    }

    pub fn forwarded(mut self, value: bool) -> Self {
        self.forwarded = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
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

    pub fn senders(mut self, value: Vec<TelegramSender>) -> Self {
        self.senders = Some(value);
        self
    }

    pub fn users(mut self, value: bool) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TelegramChatFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`admin`](TelegramChatFilterBuilder::admin)
    /// - [`bot`](TelegramChatFilterBuilder::bot)
    /// - [`filter_id`](TelegramChatFilterBuilder::filter_id)
    /// - [`forwarded`](TelegramChatFilterBuilder::forwarded)
    /// - [`is_active`](TelegramChatFilterBuilder::is_active)
    /// - [`pinned`](TelegramChatFilterBuilder::pinned)
    /// - [`reply`](TelegramChatFilterBuilder::reply)
    /// - [`senders`](TelegramChatFilterBuilder::senders)
    /// - [`users`](TelegramChatFilterBuilder::users)
    pub fn build(self) -> Result<TelegramChatFilter, BuildError> {
        Ok(TelegramChatFilter {
            admin: self
                .admin
                .ok_or_else(|| BuildError::missing_field("admin"))?,
            bot: self.bot.ok_or_else(|| BuildError::missing_field("bot"))?,
            filter_id: self
                .filter_id
                .ok_or_else(|| BuildError::missing_field("filter_id"))?,
            forwarded: self
                .forwarded
                .ok_or_else(|| BuildError::missing_field("forwarded"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            pinned: self
                .pinned
                .ok_or_else(|| BuildError::missing_field("pinned"))?,
            reply: self
                .reply
                .ok_or_else(|| BuildError::missing_field("reply"))?,
            senders: self
                .senders
                .ok_or_else(|| BuildError::missing_field("senders"))?,
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
        })
    }
}
