pub use crate::prelude::*;

/// Query parameters for copytrade_get_all_completed_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CopytradeGetAllCompletedTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CopytradeGetAllCompletedTradesQueryRequest {
    pub fn builder() -> CopytradeGetAllCompletedTradesQueryRequestBuilder {
        <CopytradeGetAllCompletedTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopytradeGetAllCompletedTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CopytradeGetAllCompletedTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CopytradeGetAllCompletedTradesQueryRequest`].
    pub fn build(self) -> Result<CopytradeGetAllCompletedTradesQueryRequest, BuildError> {
        Ok(CopytradeGetAllCompletedTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
