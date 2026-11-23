pub use crate::prelude::*;

/// Execution configuration shared by source-based bot creation and marketplace
/// subscription. The caller supplies or resolves the source separately.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotCreationConfig {
    #[serde(rename = "chainConfigs")]
    pub chain_configs: HashMap<String, BotChainConfigRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<BotLimits>,
}

impl BotCreationConfig {
    pub fn builder() -> BotCreationConfigBuilder {
        <BotCreationConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotCreationConfigBuilder {
    chain_configs: Option<HashMap<String, BotChainConfigRequest>>,
    limits: Option<BotLimits>,
}

impl BotCreationConfigBuilder {
    pub fn chain_configs(mut self, value: HashMap<String, BotChainConfigRequest>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn limits(mut self, value: BotLimits) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotCreationConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_configs`](BotCreationConfigBuilder::chain_configs)
    pub fn build(self) -> Result<BotCreationConfig, BuildError> {
        Ok(BotCreationConfig {
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            limits: self.limits,
        })
    }
}
