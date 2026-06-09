pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2TradeConfigResponse {
    #[serde(rename = "createdAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    #[serde(default)]
    pub data: V2TradeConfig,
    #[serde(default)]
    pub default: bool,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl V2TradeConfigResponse {
    pub fn builder() -> V2TradeConfigResponseBuilder {
        <V2TradeConfigResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2TradeConfigResponseBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    data: Option<V2TradeConfig>,
    default: Option<bool>,
    id: Option<String>,
    name: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl V2TradeConfigResponseBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn data(mut self, value: V2TradeConfig) -> Self {
        self.data = Some(value);
        self
    }

    pub fn default(mut self, value: bool) -> Self {
        self.default = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2TradeConfigResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](V2TradeConfigResponseBuilder::data)
    /// - [`default`](V2TradeConfigResponseBuilder::default)
    /// - [`id`](V2TradeConfigResponseBuilder::id)
    /// - [`name`](V2TradeConfigResponseBuilder::name)
    pub fn build(self) -> Result<V2TradeConfigResponse, BuildError> {
        Ok(V2TradeConfigResponse {
            created_at: self.created_at,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            default: self
                .default
                .ok_or_else(|| BuildError::missing_field("default"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            updated_at: self.updated_at,
        })
    }
}
