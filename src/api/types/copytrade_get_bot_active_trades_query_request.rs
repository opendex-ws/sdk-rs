pub use crate::prelude::*;

/// Query parameters for copytrade_get_bot_active_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CopytradeGetBotActiveTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CopytradeGetBotActiveTradesQueryRequest {
    pub fn builder() -> CopytradeGetBotActiveTradesQueryRequestBuilder {
        <CopytradeGetBotActiveTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopytradeGetBotActiveTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CopytradeGetBotActiveTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CopytradeGetBotActiveTradesQueryRequest`].
    pub fn build(self) -> Result<CopytradeGetBotActiveTradesQueryRequest, BuildError> {
        Ok(CopytradeGetBotActiveTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
