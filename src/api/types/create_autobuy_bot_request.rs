pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateAutobuyBotRequest {
    #[serde(rename = "autoBuyType")]
    pub auto_buy_type: V2TokenCallType,
    #[serde(rename = "chainConfigs")]
    #[serde(default)]
    pub chain_configs: Vec<CreateChainConfig>,
    /// Caller ID from /v2/callers/* endpoints matching the autoBuyType
    #[serde(default)]
    pub identifier: String,
    pub position: V2PositionRequest,
}

impl CreateAutobuyBotRequest {
    pub fn builder() -> CreateAutobuyBotRequestBuilder {
        <CreateAutobuyBotRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAutobuyBotRequestBuilder {
    auto_buy_type: Option<V2TokenCallType>,
    chain_configs: Option<Vec<CreateChainConfig>>,
    identifier: Option<String>,
    position: Option<V2PositionRequest>,
}

impl CreateAutobuyBotRequestBuilder {
    pub fn auto_buy_type(mut self, value: V2TokenCallType) -> Self {
        self.auto_buy_type = Some(value);
        self
    }

    pub fn chain_configs(mut self, value: Vec<CreateChainConfig>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    pub fn position(mut self, value: V2PositionRequest) -> Self {
        self.position = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAutobuyBotRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`auto_buy_type`](CreateAutobuyBotRequestBuilder::auto_buy_type)
    /// - [`chain_configs`](CreateAutobuyBotRequestBuilder::chain_configs)
    /// - [`identifier`](CreateAutobuyBotRequestBuilder::identifier)
    /// - [`position`](CreateAutobuyBotRequestBuilder::position)
    pub fn build(self) -> Result<CreateAutobuyBotRequest, BuildError> {
        Ok(CreateAutobuyBotRequest {
            auto_buy_type: self
                .auto_buy_type
                .ok_or_else(|| BuildError::missing_field("auto_buy_type"))?,
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            identifier: self
                .identifier
                .ok_or_else(|| BuildError::missing_field("identifier"))?,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
        })
    }
}
