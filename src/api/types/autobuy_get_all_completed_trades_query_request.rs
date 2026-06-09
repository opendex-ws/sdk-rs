pub use crate::prelude::*;

/// Query parameters for autobuy_get_all_completed_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutobuyGetAllCompletedTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl AutobuyGetAllCompletedTradesQueryRequest {
    pub fn builder() -> AutobuyGetAllCompletedTradesQueryRequestBuilder {
        <AutobuyGetAllCompletedTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyGetAllCompletedTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl AutobuyGetAllCompletedTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobuyGetAllCompletedTradesQueryRequest`].
    pub fn build(self) -> Result<AutobuyGetAllCompletedTradesQueryRequest, BuildError> {
        Ok(AutobuyGetAllCompletedTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
