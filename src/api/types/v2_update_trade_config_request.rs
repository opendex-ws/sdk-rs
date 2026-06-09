pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2UpdateTradeConfigRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<V2TradeConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl V2UpdateTradeConfigRequest {
    pub fn builder() -> V2UpdateTradeConfigRequestBuilder {
        <V2UpdateTradeConfigRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2UpdateTradeConfigRequestBuilder {
    data: Option<V2TradeConfig>,
    default: Option<bool>,
    name: Option<String>,
}

impl V2UpdateTradeConfigRequestBuilder {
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

    /// Consumes the builder and constructs a [`V2UpdateTradeConfigRequest`].
    pub fn build(self) -> Result<V2UpdateTradeConfigRequest, BuildError> {
        Ok(V2UpdateTradeConfigRequest {
            data: self.data,
            default: self.default,
            name: self.name,
        })
    }
}
