pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateBotRequest {
    /// Per-chain updates. An existing chain keeps any field you omit; a new chain needs `walletAddress`, `buy`, and `trade`. A wallet-source bot ignores other chains.
    #[serde(rename = "chainConfigs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain_configs: Option<HashMap<String, Option<BotChainConfigDiff>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<BotLimits>,
    /// Restart the lifetime-spend window from now. Only meaningful when a
    /// `lifetimeSpendUsd` limit is or stays configured.
    #[serde(rename = "resetLifetimeSpend")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_lifetime_spend: Option<bool>,
    /// Full replacement of an INTEGRATION bot source. Version 1 does not
    /// permit changing the source of a built-in bot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<UpdateBotRequestSource>,
}

impl UpdateBotRequest {
    pub fn builder() -> UpdateBotRequestBuilder {
        <UpdateBotRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBotRequestBuilder {
    chain_configs: Option<HashMap<String, Option<BotChainConfigDiff>>>,
    limits: Option<BotLimits>,
    reset_lifetime_spend: Option<bool>,
    source: Option<UpdateBotRequestSource>,
}

impl UpdateBotRequestBuilder {
    pub fn chain_configs(mut self, value: HashMap<String, Option<BotChainConfigDiff>>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn limits(mut self, value: BotLimits) -> Self {
        self.limits = Some(value);
        self
    }

    pub fn reset_lifetime_spend(mut self, value: bool) -> Self {
        self.reset_lifetime_spend = Some(value);
        self
    }

    pub fn source(mut self, value: UpdateBotRequestSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateBotRequest`].
    pub fn build(self) -> Result<UpdateBotRequest, BuildError> {
        Ok(UpdateBotRequest {
            chain_configs: self.chain_configs,
            limits: self.limits,
            reset_lifetime_spend: self.reset_lifetime_spend,
            source: self.source,
        })
    }
}

