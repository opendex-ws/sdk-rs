pub use crate::prelude::*;

/// Query parameters for copytrade_get_bot_completed_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CopytradeGetBotCompletedTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CopytradeGetBotCompletedTradesQueryRequest {
    pub fn builder() -> CopytradeGetBotCompletedTradesQueryRequestBuilder {
        <CopytradeGetBotCompletedTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopytradeGetBotCompletedTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CopytradeGetBotCompletedTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CopytradeGetBotCompletedTradesQueryRequest`].
    pub fn build(self) -> Result<CopytradeGetBotCompletedTradesQueryRequest, BuildError> {
        Ok(CopytradeGetBotCompletedTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
