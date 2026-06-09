pub use crate::prelude::*;

/// Query parameters for copytrade_get_all_active_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CopytradeGetAllActiveTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CopytradeGetAllActiveTradesQueryRequest {
    pub fn builder() -> CopytradeGetAllActiveTradesQueryRequestBuilder {
        <CopytradeGetAllActiveTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopytradeGetAllActiveTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CopytradeGetAllActiveTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CopytradeGetAllActiveTradesQueryRequest`].
    pub fn build(self) -> Result<CopytradeGetAllActiveTradesQueryRequest, BuildError> {
        Ok(CopytradeGetAllActiveTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
