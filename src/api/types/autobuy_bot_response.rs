pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AutobuyBotResponse {
    #[serde(rename = "autoBuyType")]
    pub auto_buy_type: V2TokenCallType,
    #[serde(rename = "chainConfigs")]
    #[serde(default)]
    pub chain_configs: Vec<ChainConfigResponse>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub id: String,
    /// Caller ID — see `/v2/callers/*` endpoints for ID discovery
    #[serde(default)]
    pub identifier: String,
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
    pub position: PositionResponse,
    #[serde(rename = "positionCount")]
    #[serde(default)]
    pub position_count: i64,
    #[serde(rename = "positionValueUsd")]
    #[serde(default)]
    pub position_value_usd: StringEncodedDecimal,
    #[serde(rename = "sourceName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
}

impl AutobuyBotResponse {
    pub fn builder() -> AutobuyBotResponseBuilder {
        <AutobuyBotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyBotResponseBuilder {
    auto_buy_type: Option<V2TokenCallType>,
    chain_configs: Option<Vec<ChainConfigResponse>>,
    created_at: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    identifier: Option<String>,
    is_active: Option<bool>,
    position: Option<PositionResponse>,
    position_count: Option<i64>,
    position_value_usd: Option<StringEncodedDecimal>,
    source_name: Option<String>,
}

impl AutobuyBotResponseBuilder {
    pub fn auto_buy_type(mut self, value: V2TokenCallType) -> Self {
        self.auto_buy_type = Some(value);
        self
    }

    pub fn chain_configs(mut self, value: Vec<ChainConfigResponse>) -> Self {
        self.chain_configs = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    pub fn position(mut self, value: PositionResponse) -> Self {
        self.position = Some(value);
        self
    }

    pub fn position_count(mut self, value: i64) -> Self {
        self.position_count = Some(value);
        self
    }

    pub fn position_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.position_value_usd = Some(value);
        self
    }

    pub fn source_name(mut self, value: impl Into<String>) -> Self {
        self.source_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutobuyBotResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`auto_buy_type`](AutobuyBotResponseBuilder::auto_buy_type)
    /// - [`chain_configs`](AutobuyBotResponseBuilder::chain_configs)
    /// - [`created_at`](AutobuyBotResponseBuilder::created_at)
    /// - [`id`](AutobuyBotResponseBuilder::id)
    /// - [`identifier`](AutobuyBotResponseBuilder::identifier)
    /// - [`is_active`](AutobuyBotResponseBuilder::is_active)
    /// - [`position`](AutobuyBotResponseBuilder::position)
    /// - [`position_count`](AutobuyBotResponseBuilder::position_count)
    /// - [`position_value_usd`](AutobuyBotResponseBuilder::position_value_usd)
    pub fn build(self) -> Result<AutobuyBotResponse, BuildError> {
        Ok(AutobuyBotResponse {
            auto_buy_type: self
                .auto_buy_type
                .ok_or_else(|| BuildError::missing_field("auto_buy_type"))?,
            chain_configs: self
                .chain_configs
                .ok_or_else(|| BuildError::missing_field("chain_configs"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            identifier: self
                .identifier
                .ok_or_else(|| BuildError::missing_field("identifier"))?,
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            position_count: self
                .position_count
                .ok_or_else(|| BuildError::missing_field("position_count"))?,
            position_value_usd: self
                .position_value_usd
                .ok_or_else(|| BuildError::missing_field("position_value_usd"))?,
            source_name: self.source_name,
        })
    }
}
