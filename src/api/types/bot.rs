pub use crate::prelude::*;

/// A bot with its current status, monitored source, per-chain configuration, performance statistics, and creation time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bot {
    /// Bot configuration for each chain it trades on. A wallet-source bot has only its source wallet's chain.
    #[serde(rename = "chainConfigs")]
    pub chain_configs: HashMap<String, BotChainConfig>,
    /// When the bot was created.
    #[serde(rename = "createdAt")]
    pub created_at: ReadableTimestamp,
    /// Unique UUID identifying the bot.
    pub id: String,
    /// Start of the lifetime-spend window. Present only when a lifetime
    /// budget is configured; defaults to the bot's creation time until reset.
    #[serde(rename = "lifetimeSince")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifetime_since: Option<ReadableTimestamp>,
    /// The bot's configured execution limits. Omitted when no limit is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<BotLimits>,
    /// What the bot follows: a caller, a Telegram chat, a list, or a wallet.
    pub source: BotSourceIdentity,
    /// Trading performance of this bot.
    pub stats: BotStats,
    /// Current bot state: `ACTIVE` when running or `PAUSED` when paused.
    pub status: BotStatus,
}

impl Bot {
    pub fn builder() -> BotBuilder {
        <BotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBuilder {
    chain_configs: Option<HashMap<String, BotChainConfig>>,
    created_at: Option<ReadableTimestamp>,
    id: Option<String>,
    lifetime_since: Option<ReadableTimestamp>,
    limits: Option<BotLimits>,
    source: Option<BotSourceIdentity>,
    stats: Option<BotStats>,
    status: Option<BotStatus>,
}

impl BotBuilder {
    pub fn chain_configs(mut self, value: HashMap<String, BotChainConfig>) -> Self {
        self.chain_configs = Some(value);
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

    pub fn lifetime_since(mut self, value: ReadableTimestamp) -> Self {
        self.lifetime_since = Some(value);
        self
    }

    pub fn limits(mut self, value: BotLimits) -> Self {
        self.limits = Some(value);
        self
    }

    pub fn source(mut self, value: BotSourceIdentity) -> Self {
        self.source = Some(value);
        self
    }

    pub fn stats(mut self, value: BotStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn status(mut self, value: BotStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Bot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_configs`](BotBuilder::chain_configs)
    /// - [`created_at`](BotBuilder::created_at)
    /// - [`id`](BotBuilder::id)
    /// - [`source`](BotBuilder::source)
    /// - [`stats`](BotBuilder::stats)
    /// - [`status`](BotBuilder::status)
    pub fn build(self) -> Result<Bot, BuildError> {
        Ok(Bot {
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            lifetime_since: self.lifetime_since,
            limits: self.limits,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
