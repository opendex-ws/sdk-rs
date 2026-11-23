pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateBotRequest {
    /// Full configuration for each chain the bot trades on. At least one is required. A wallet-source bot keeps only its source wallet's chain.
    #[serde(rename = "chainConfigs")]
    pub chain_configs: HashMap<String, BotChainConfigRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<BotLimits>,
    /// What the bot follows: an integration, a caller, a Telegram chat, a list, or a wallet.
    pub source: CreateBotRequestSource,
}

impl CreateBotRequest {
    pub fn builder() -> CreateBotRequestBuilder {
        <CreateBotRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBotRequestBuilder {
    chain_configs: Option<HashMap<String, BotChainConfigRequest>>,
    limits: Option<BotLimits>,
    source: Option<CreateBotRequestSource>,
}

impl CreateBotRequestBuilder {
    pub fn chain_configs(mut self, value: HashMap<String, BotChainConfigRequest>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn limits(mut self, value: BotLimits) -> Self {
        self.limits = Some(value);
        self
    }

    pub fn source(mut self, value: CreateBotRequestSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateBotRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_configs`](CreateBotRequestBuilder::chain_configs)
    /// - [`source`](CreateBotRequestBuilder::source)
    pub fn build(self) -> Result<CreateBotRequest, BuildError> {
        Ok(CreateBotRequest {
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            limits: self.limits,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
