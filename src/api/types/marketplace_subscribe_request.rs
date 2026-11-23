pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketplaceSubscribeRequest {
    #[serde(rename = "chainConfigs")]
    pub chain_configs: HashMap<String, BotChainConfigRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<BotLimits>,
}

impl MarketplaceSubscribeRequest {
    pub fn builder() -> MarketplaceSubscribeRequestBuilder {
        <MarketplaceSubscribeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceSubscribeRequestBuilder {
    chain_configs: Option<HashMap<String, BotChainConfigRequest>>,
    limits: Option<BotLimits>,
}

impl MarketplaceSubscribeRequestBuilder {
    pub fn chain_configs(mut self, value: HashMap<String, BotChainConfigRequest>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn limits(mut self, value: BotLimits) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceSubscribeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_configs`](MarketplaceSubscribeRequestBuilder::chain_configs)
    pub fn build(self) -> Result<MarketplaceSubscribeRequest, BuildError> {
        Ok(MarketplaceSubscribeRequest {
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            limits: self.limits,
        })
    }
}
