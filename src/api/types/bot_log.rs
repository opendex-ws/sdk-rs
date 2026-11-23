pub use crate::prelude::*;

/// A bot event record containing its category, outcome, message, and creation time. Chain, token, and `tradeId` identify related chain activity when applicable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BotLog {
    /// UUID of the bot that generated this log entry.
    #[serde(rename = "botId")]
    pub bot_id: String,
    /// What the entry is about: `CONFIG` for a configuration change, `SOURCE_EVENT` for a matched source event, `EXECUTION` for a trade, `SYSTEM` for a failure.
    pub category: BotLogCategory,
    /// Chain the event happened on. Omitted when it has none, such as a configuration change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<BotLogChain>,
    /// When the entry was recorded.
    #[serde(rename = "createdAt")]
    pub created_at: ReadableTimestamp,
    /// Opaque identifier of the log entry. Treat it as text.
    pub id: String,
    /// Human-readable description of the event. Display it, but branch on `category` and `status` instead.
    pub message: String,
    /// Current custom-integration source identity for custom signal events.
    /// Legacy log families omit this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<BotSourceIdentity>,
    /// Whether the event succeeded or failed.
    pub status: BotLogStatus,
    /// Address of the token the event concerns. Omitted when it concerns none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Trade the entry relates to, when there is one.
    #[serde(rename = "tradeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_id: Option<i64>,
}

impl BotLog {
    pub fn builder() -> BotLogBuilder {
        <BotLogBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotLogBuilder {
    bot_id: Option<String>,
    category: Option<BotLogCategory>,
    chain: Option<BotLogChain>,
    created_at: Option<ReadableTimestamp>,
    id: Option<String>,
    message: Option<String>,
    source: Option<BotSourceIdentity>,
    status: Option<BotLogStatus>,
    token: Option<String>,
    trade_id: Option<i64>,
}

impl BotLogBuilder {
    pub fn bot_id(mut self, value: impl Into<String>) -> Self {
        self.bot_id = Some(value.into());
        self
    }

    pub fn category(mut self, value: BotLogCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn chain(mut self, value: BotLogChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: ReadableTimestamp) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn source(mut self, value: BotSourceIdentity) -> Self {
        self.source = Some(value);
        self
    }

    pub fn status(mut self, value: BotLogStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn trade_id(mut self, value: i64) -> Self {
        self.trade_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotLog`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bot_id`](BotLogBuilder::bot_id)
    /// - [`category`](BotLogBuilder::category)
    /// - [`created_at`](BotLogBuilder::created_at)
    /// - [`id`](BotLogBuilder::id)
    /// - [`message`](BotLogBuilder::message)
    /// - [`status`](BotLogBuilder::status)
    pub fn build(self) -> Result<BotLog, BuildError> {
        Ok(BotLog {
            bot_id: self
                .bot_id
                .ok_or_else(|| BuildError::missing_field("bot_id"))?,
            category: self
                .category
                .ok_or_else(|| BuildError::missing_field("category"))?,
            chain: self.chain,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            source: self.source,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            token: self.token,
            trade_id: self.trade_id,
        })
    }
}
