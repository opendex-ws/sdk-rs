pub use crate::prelude::*;

/// Query parameters for autobuy_get_bot_active_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutobuyGetBotActiveTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl AutobuyGetBotActiveTradesQueryRequest {
    pub fn builder() -> AutobuyGetBotActiveTradesQueryRequestBuilder {
        <AutobuyGetBotActiveTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyGetBotActiveTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl AutobuyGetBotActiveTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobuyGetBotActiveTradesQueryRequest`].
    pub fn build(self) -> Result<AutobuyGetBotActiveTradesQueryRequest, BuildError> {
        Ok(AutobuyGetBotActiveTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
