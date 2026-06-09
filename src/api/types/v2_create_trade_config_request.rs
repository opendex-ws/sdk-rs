pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2CreateTradeConfigRequest {
    #[serde(default)]
    pub data: V2TradeConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
    #[serde(default)]
    pub name: String,
}

impl V2CreateTradeConfigRequest {
    pub fn builder() -> V2CreateTradeConfigRequestBuilder {
        <V2CreateTradeConfigRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2CreateTradeConfigRequestBuilder {
    data: Option<V2TradeConfig>,
    default: Option<bool>,
    name: Option<String>,
}

impl V2CreateTradeConfigRequestBuilder {
    pub fn data(mut self, value: V2TradeConfig) -> Self {
        self.data = Some(value);
        self
    }

    pub fn default(mut self, value: bool) -> Self {
        self.default = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`V2CreateTradeConfigRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](V2CreateTradeConfigRequestBuilder::data)
    /// - [`name`](V2CreateTradeConfigRequestBuilder::name)
    pub fn build(self) -> Result<V2CreateTradeConfigRequest, BuildError> {
        Ok(V2CreateTradeConfigRequest {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            default: self.default,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
