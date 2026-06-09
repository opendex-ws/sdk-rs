pub use crate::prelude::*;

/// Query parameters for autobuy_get_bot_completed_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutobuyGetBotCompletedTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl AutobuyGetBotCompletedTradesQueryRequest {
    pub fn builder() -> AutobuyGetBotCompletedTradesQueryRequestBuilder {
        <AutobuyGetBotCompletedTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyGetBotCompletedTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl AutobuyGetBotCompletedTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobuyGetBotCompletedTradesQueryRequest`].
    pub fn build(self) -> Result<AutobuyGetBotCompletedTradesQueryRequest, BuildError> {
        Ok(AutobuyGetBotCompletedTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
